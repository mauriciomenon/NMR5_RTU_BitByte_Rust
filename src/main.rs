// No console window behind the GUI in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod chart;
mod guide_window;
mod input;
#[cfg(target_os = "linux")]
mod notice;

use gpui::{
    App, Application, Bounds, ClickEvent, ClipboardItem, Context, Entity, FocusHandle, FontStyle, FontWeight,
    HighlightStyle, KeyBinding, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Stateful, StyledText,
    TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use input::TextInput;
use nmr5_rtu_bitbyte_rust::analog::{self, Calc, FIELDS, Field, Polarity, Transducer};
use nmr5_rtu_bitbyte_rust::{bitbyte, data, search, theme};
use std::collections::{HashMap, HashSet};

/// Colors of the theme on screen (Configurações > Tema).
fn p() -> &'static theme::Palette {
    theme::palette()
}

/// Hover text of every "ENG" (engineering units) label.
const ENG_TIP: &str = "Unidades de Engenharia";

actions!(
    nmr5,
    [
        CopySelection,
        CopyTable,
        SelectAll,
        Quit,
        ShowTab1,
        ShowTab2,
        ShowTab3,
        ShowTab4,
        ShowTab5,
        OpenChart,
        OpenGuide,
        CloseMenus
    ]
);

#[derive(Clone, Copy, PartialEq)]
enum MenuAction {
    Quit,
    Copy,
    CopyTable,
    SelectAll,
    Tab(usize),
    Chart,
    Guide,
    GuideBrowser,
    About,
    Clear,
    /// Configurações > Tema: opens the list of themes beside the menu.
    Themes,
}

// GPUI on Windows draws no native menu bar (set_menus only stores the menus), so the app draws its own.
// (label, shortcut, action); Exibir's tab entries take their labels from TABS. Each command is in one menu only.
// Same menus as the Python app.
type MenuItem = (&'static str, &'static str, MenuAction);
const MENUS: [(&str, &[MenuItem]); 5] = [
    (
        "Arquivo",
        &[
            ("Limpar filtros/cálculos", "", MenuAction::Clear),
            ("Sair", "Ctrl+Q", MenuAction::Quit),
        ],
    ),
    (
        "Editar",
        &[
            ("Copiar", "Ctrl+C", MenuAction::Copy),
            ("Copiar tabela", "Ctrl+Shift+C", MenuAction::CopyTable),
            ("Selecionar tudo", "Ctrl+A", MenuAction::SelectAll),
        ],
    ),
    (
        "Exibir",
        &[
            ("", "Ctrl+1", MenuAction::Tab(0)),
            ("", "Ctrl+2", MenuAction::Tab(1)),
            ("", "Ctrl+3", MenuAction::Tab(2)),
            ("", "Ctrl+4", MenuAction::Tab(3)),
            ("", "Ctrl+5", MenuAction::Tab(4)),
            ("Gráfico da escala", "Ctrl+G", MenuAction::Chart),
        ],
    ),
    ("Configurações", &[("Tema", "\u{25b8}", MenuAction::Themes)]),
    (
        "Ajuda",
        &[
            ("Guia NMR5", "F1", MenuAction::Guide),
            ("Guia no navegador", "", MenuAction::GuideBrowser),
            ("Sobre", "", MenuAction::About),
        ],
    ),
];
/// Width of each menu of the bar: 80 px, or what a longer name needs with 12 px on each side (as the Python app;
/// GPUI draws "Configurações" about 5 px wider than Qt).
const MENU_WIDTHS: [f32; 5] = [80., 80., 80., 116., 80.];
const MENU_BAR_HEIGHT: f32 = 29.;
/// Width of an open menu, and left edge of menu `i`.
const DROPDOWN_W: f32 = 290.;

fn menu_left(i: usize) -> f32 {
    8. + MENU_WIDTHS[..i].iter().sum::<f32>()
}

fn bind_keys(cx: &mut App) {
    let ctx = Some("MainView");
    cx.bind_keys([
        KeyBinding::new("ctrl-c", CopySelection, ctx),
        KeyBinding::new("ctrl-shift-c", CopyTable, ctx),
        KeyBinding::new("ctrl-a", SelectAll, ctx),
        KeyBinding::new("ctrl-q", Quit, ctx),
        KeyBinding::new("ctrl-1", ShowTab1, ctx),
        KeyBinding::new("ctrl-2", ShowTab2, ctx),
        KeyBinding::new("ctrl-3", ShowTab3, ctx),
        KeyBinding::new("ctrl-4", ShowTab4, ctx),
        KeyBinding::new("ctrl-5", ShowTab5, ctx),
        KeyBinding::new("ctrl-g", OpenChart, ctx),
        KeyBinding::new("f1", OpenGuide, ctx),
        KeyBinding::new("escape", CloseMenus, ctx),
    ]);
}

fn field_label(f: Field) -> &'static str {
    match f {
        Field::Min => "Valor de ENG mínimo",
        Field::Max => "Valor de ENG máximo",
        Field::Bias => "BIAS",
        Field::Scale => "SCALE",
        Field::Eng => "Valor de ENG",
        Field::Ma => "Corrente (mA)",
        Field::Int16 => "INT16",
        Field::Hex16 => "HEX16",
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Analog,
    BitByte,
    Rtu,
    Channels,
    Cables,
}

const TABS: [(Tab, &str); 5] = [
    (Tab::Analog, "Pontos Analógicos"),
    (Tab::BitByte, bitbyte::TAB),
    (Tab::Rtu, "Localização das UTRs"),
    (Tab::Channels, "Canais e Protocolos"),
    (Tab::Cables, "Cabos"),
];

// Table ids: selection, context menu and Editar > Copiar tabela find the data by them.
const T_ANALOG: &str = "t-analog";
const T_RANGES: &str = "t-ranges";
const T_RTU: &str = "t-rtu";
const T_CHANNELS: &str = "t-channels";
const T_CABLES: &str = "t-cables";
/// Tables a click on a header sorts, as the Python app.
const SORTABLE: [&str; 3] = [T_RTU, T_CHANNELS, T_CABLES];

fn tab_table(tab: Tab) -> &'static str {
    match tab {
        Tab::Analog => T_ANALOG,
        Tab::BitByte => T_RANGES,
        Tab::Rtu => T_RTU,
        Tab::Channels => T_CHANNELS,
        Tab::Cables => T_CABLES,
    }
}

const ANALOG_HEADERS: [&str; 6] = ["Ponto", "Valor de ENG", "Corrente (mA)", "INT16", "HEX16", "SCADA"];
/// Legend under the calculator table, two entries two tabs apart.
const ANALOG_NOTE: [&str; 2] = [
    "Legenda: Valor de ENG \u{2192} Valor de Engenharia",
    "SCADA: SCADA (INT16 → ENG)",
];
/// One tab of a legend line.
const TAB_W: f32 = 32.;
/// Owner 20/11: every text under a table, legend, note and status message in the size of the
/// Referência lines of Pontos Digitais; the Pontos Digitais table itself one size below the app's 14 px.
const NOTE_PX: f32 = 12.;
const RANGES_PX: f32 = 13.;
/// Widest content of a tab (owner 19/11: a maximized window keeps the layout, the rest stays empty); the Pontos
/// Digitais tab, which spreads its blocks over the height, also stops growing at MAX_TAB_H.
const MAX_W: f32 = 1240.;
const MAX_TAB_H: f32 = 680.;

/// (label, text copied) of a right-click menu entry.
type CopyItem = (&'static str, String);

/// Selected cell (row None: the whole table, after Selecionar tudo).
#[derive(Clone, Copy, PartialEq)]
struct Selection {
    table: &'static str,
    row: Option<usize>,
    col: usize,
}

/// One direction of the converter: typed number, read-only result and the message of the last conversion.
struct Converter {
    input: Entity<TextInput>,
    output: Entity<TextInput>,
    /// Error of the last conversion ("Entrada inválida."), empty when it gave a number.
    message: &'static str,
}

struct MainView {
    focus: FocusHandle,
    tab: Tab,
    calc: Calc,
    fields: Vec<(Field, Entity<TextInput>)>,
    /// [BITBYTE → PNTNO, PNTNO → BITBYTE].
    converters: [Converter; 2],
    rtu: data::Rows,
    channels: data::Rows,
    cables: data::Rows,
    /// Indexes of the Laranja/Violeta cable rows shown open (9 conductors).
    open_groups: HashSet<usize>,
    /// Column and direction of each sortable table whose header was clicked (data order until then).
    sorts: HashMap<&'static str, data::Sort>,
    selection: Option<Selection>,
    /// Search field of the Localização das UTRs tab, and the cells "Ir" (or Enter) marked: (shown row, column).
    search: Entity<TextInput>,
    found: HashSet<(usize, usize)>,
    open_menu: Option<usize>,
    /// Configurações > Tema open beside its menu.
    themes_open: bool,
    /// Right-click menu: position and (label, text copied).
    context: Option<(Point<Pixels>, Vec<CopyItem>)>,
    chart_window: Option<WindowHandle<chart::ChartView>>,
    about_window: Option<WindowHandle<about::AboutView>>,
    guide_window: Option<WindowHandle<guide_window::GuideView>>,
}

impl MainView {
    fn new(cx: &mut Context<Self>) -> Self {
        let converters = [true, false].map(|to_pntno| {
            let input = cx.new(|cx| TextInput::new("", cx));
            cx.subscribe(&input, move |this: &mut MainView, _, _: &input::Submitted, cx| {
                this.convert(to_pntno, cx)
            })
            .detach();
            Converter {
                input,
                output: cx.new(|cx| TextInput::read_only("", cx)),
                message: "",
            }
        });
        let calc = Calc::default();
        let fields = FIELDS
            .iter()
            .map(|&f| {
                // BIAS and SCALE are the result of the scale (what goes to the database): result box.
                let entity = cx.new(|cx| {
                    let mut input = TextInput::new(calc.text(f), cx);
                    input.strong = matches!(f, Field::Bias | Field::Scale);
                    input
                });
                cx.subscribe(&entity, move |this: &mut MainView, input, _: &input::Changed, cx| {
                    let text = input.read(cx).content.to_string();
                    this.calc.edit(f, &text);
                    this.sync_fields(cx);
                })
                .detach();
                (f, entity)
            })
            .collect();
        // "--tab N" opens tab N (0-4): lets a capture script show a tab without clicking.
        let args: Vec<String> = std::env::args().collect();
        let tab = args
            .iter()
            .position(|a| a == "--tab")
            .and_then(|i| args.get(i + 1)?.parse::<usize>().ok())
            .and_then(|i| TABS.get(i))
            .map_or(Tab::Analog, |t| t.0);
        let search = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.placeholder = "Buscar na tabela".into();
            input.clearable = true;
            input
        });
        // Typing filters the rows; Enter marks the matching cells, as "Ir".
        cx.subscribe(&search, |this: &mut MainView, _, _: &input::Changed, cx| {
            this.found.clear();
            this.selection = None;
            cx.notify();
        })
        .detach();
        cx.subscribe(&search, |this: &mut MainView, _, _: &input::Submitted, cx| {
            this.find(cx)
        })
        .detach();
        MainView {
            focus: cx.focus_handle(),
            tab,
            calc,
            fields,
            converters,
            rtu: data::rtu_rows(),
            channels: data::channel_rows(),
            cables: data::cable_rows(),
            open_groups: HashSet::new(),
            sorts: HashMap::new(),
            selection: None,
            search,
            found: HashSet::new(),
            open_menu: None,
            themes_open: false,
            context: None,
            chart_window: None,
            about_window: None,
            guide_window: None,
        }
    }

    fn open_chart(&mut self, cx: &mut Context<Self>) {
        let main = cx.entity();
        let existing = self.chart_window;
        // The chart reads MainView when it renders, so it opens after this update of MainView ends.
        cx.defer(move |cx| {
            let handle = chart::open(main.clone(), existing, cx);
            main.update(cx, |this, _| this.chart_window = Some(handle));
        });
    }

    fn open_guide(&mut self, cx: &mut Context<Self>) {
        self.guide_window = Some(guide_window::open(self.guide_window, cx));
    }

    fn open_about(&mut self, cx: &mut Context<Self>) {
        self.about_window = Some(about::open(self.about_window, cx));
    }

    /// Every text field, editable or not.
    fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        self.fields
            .iter()
            .map(|(_, e)| e)
            .chain(self.converters.iter().flat_map(|c| [&c.input, &c.output]))
            .chain(std::iter::once(&self.search))
    }

    /// Rows of a table in the order on screen (the data order until a header is clicked).
    fn sorted(&self, id: &str, rows: &data::Rows) -> data::Rows {
        data::sorted(rows, self.sorts.get(id).copied())
            .into_iter()
            .map(|i| rows[i].clone())
            .collect()
    }

    /// UTR rows on screen: the ones with the text of the search field, in the order of the table.
    fn rtu_shown(&self, cx: &App) -> data::Rows {
        let query = self.search.read(cx).content.to_string();
        let rows = self.sorted(T_RTU, &self.rtu);
        search::matching_rows(&rows, &query)
            .into_iter()
            .map(|i| rows[i].clone())
            .collect()
    }

    /// A click on header `col` of a sortable table: ascending, the same header again flips the direction.
    fn sort_by(&mut self, id: &'static str, col: usize, cx: &mut Context<Self>) {
        if !SORTABLE.contains(&id) {
            return;
        }
        let descending = self.sorts.get(id).is_some_and(|s| s.col == col && !s.descending);
        self.sorts.insert(id, data::Sort { col, descending });
        // Rows move: a selected row index would now point elsewhere; the "Ir" marks are found again on the new order.
        self.selection = None;
        if id == T_RTU && !self.found.is_empty() {
            self.find(cx);
        }
        cx.notify();
    }

    /// "Ir" (or Enter in the search field): every cell of the rows on screen that holds the text gets the theme's
    /// `found` text color, with no background.
    fn find(&mut self, cx: &mut Context<Self>) {
        let needle = search::fold(self.search.read(cx).content.trim());
        self.selection = None;
        self.found = if needle.is_empty() {
            HashSet::new()
        } else {
            // shortcut: no scroll to the first mark; the filter already puts the matching rows at the top.
            self.rtu_shown(cx)
                .iter()
                .enumerate()
                .flat_map(|(r, row)| {
                    (0..row.len())
                        .map(move |c| (r, c))
                        .filter(|&(_, c)| search::fold(&row[c]).contains(&needle))
                })
                .collect()
        };
        cx.notify();
    }

    /// Arquivo > Limpar filtros/cálculos: converter, calculator, search and selections back to the start.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for c in &mut self.converters {
            c.message = "";
            c.input.update(cx, |i, cx| i.set_text("", cx));
            c.output.update(cx, |i, cx| i.set_text("", cx));
        }
        self.calc = Calc::default();
        self.sync_fields(cx);
        self.search.update(cx, |i, cx| i.set_text("", cx));
        self.found.clear();
        self.selection = None;
        window.focus(&self.focus);
        cx.notify();
    }

    /// Configurações > Tema (and the theme square): show theme `index` in every window and keep it for the next run.
    fn set_theme(&mut self, index: usize, cx: &mut Context<Self>) {
        theme::set(index);
        if let Some(dir) = theme::settings_dir()
            && let Err(e) = theme::save(&dir, index)
            && let Some(log) = nmr5_rtu_bitbyte_rust::log_dir()
        {
            nmr5_rtu_bitbyte_rust::append_log(&log, &format!("---- tema: {}: {e}", dir.display()));
        }
        self.open_menu = None;
        self.themes_open = false;
        cx.refresh_windows();
    }

    fn focused_input(&self, window: &Window, cx: &App) -> Option<Entity<TextInput>> {
        self.inputs().find(|e| e.read(cx).is_focused(window)).cloned()
    }

    /// Cable rows as shown: group rows (with their index) and, under an open group, its 9 conductors.
    fn cable_shown(&self) -> Vec<(Option<usize>, Vec<String>)> {
        data::cable_shown(&self.cables, self.sorts.get(T_CABLES).copied(), &self.open_groups)
    }

    /// (headers, rows) of a table as copied: the values on screen, without the open/close marks.
    fn table_data(&self, id: &str, cx: &App) -> (Vec<String>, data::Rows) {
        let strings = |h: &[&str]| h.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        match id {
            T_ANALOG => (strings(&ANALOG_HEADERS), analog_rows(&self.calc)),
            T_RANGES => (
                strings(&bitbyte::RANGE_HEADERS),
                bitbyte::RANGES.iter().map(|r| strings(r)).collect(),
            ),
            T_RTU => (strings(&data::RTU_HEADERS), self.rtu_shown(cx)),
            T_CHANNELS => (
                strings(&data::CHANNEL_HEADERS[..data::CHANNEL_SHOWN]),
                self.sorted(T_CHANNELS, &self.channels)
                    .iter()
                    .map(|r| r[..data::CHANNEL_SHOWN].to_vec())
                    .collect(),
            ),
            _ => (
                strings(&data::CABLE_HEADERS),
                self.cable_shown().into_iter().map(|(_, r)| r).collect(),
            ),
        }
    }

    fn table_tsv(&self, id: &str, cx: &App) -> String {
        let (headers, rows) = self.table_data(id, cx);
        data::tsv(std::iter::once(headers.as_slice()).chain(rows.iter().map(Vec::as_slice)))
    }

    /// Text of cell (row, col) of a table as copied, empty outside it.
    fn cell_text(&self, id: &str, row: usize, col: usize, cx: &App) -> String {
        let (_, rows) = self.table_data(id, cx);
        rows.get(row).and_then(|r| r.get(col)).cloned().unwrap_or_default()
    }

    /// Editar > Copiar (Ctrl+C outside a text field): the focused field's selection (or its whole text), else
    /// the selected cell, else the selected table, else the cells "Ir" marked (laid out by row, as the Python app).
    fn copy_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = if let Some(input) = self.focused_input(window, cx) {
            Some(input.read(cx).copy_text())
        } else if let Some(s) = self.selection.filter(|s| s.table == tab_table(self.tab)) {
            // Only the tab on screen: a selection left on another tab is not shown, so it is not copied.
            Some(match s.row {
                None => self.table_tsv(s.table, cx),
                Some(r) => self.cell_text(s.table, r, s.col, cx),
            })
        } else if self.tab == Tab::Rtu && !self.found.is_empty() {
            let rows = self.rtu_shown(cx);
            let mut marks: Vec<_> = self.found.iter().copied().collect();
            marks.sort_unstable();
            let mut lines: Vec<Vec<String>> = Vec::new();
            let mut last = None;
            for (r, c) in marks {
                if last != Some(r) {
                    lines.push(Vec::new());
                    last = Some(r);
                }
                lines.last_mut().expect("a line per row").push(rows[r][c].clone());
            }
            Some(data::tsv(lines.iter().map(Vec::as_slice)))
        } else {
            None
        };
        if let Some(text) = text {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn copy_table(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.table_tsv(tab_table(self.tab), cx)));
    }

    /// Editar > Selecionar tudo: the focused field's text, else the table of the tab.
    fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = self.focused_input(window, cx) {
            input.update(cx, |i, cx| i.select_all_text(cx));
        } else {
            // The whole table replaces the "Ir" marks, as a click on a cell does.
            self.found.clear();
            self.selection = Some(Selection {
                table: tab_table(self.tab),
                row: None,
                col: 0,
            });
            cx.notify();
        }
    }

    /// A field of the old tab may hold the focus; once it is off screen, keys would reach nothing (Ctrl+3 then F1).
    fn show_tab(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = TABS[i].0;
        window.focus(&self.focus);
        cx.notify();
    }

    fn run(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        if action == MenuAction::Themes {
            self.themes_open = true;
            cx.notify();
            return;
        }
        self.open_menu = None;
        self.themes_open = false;
        self.context = None;
        cx.notify();
        match action {
            MenuAction::Themes => {}
            MenuAction::Clear => self.clear(window, cx),
            MenuAction::Quit => cx.quit(),
            MenuAction::Copy => self.copy_selection(window, cx),
            MenuAction::CopyTable => self.copy_table(cx),
            MenuAction::SelectAll => self.select_all(window, cx),
            MenuAction::Tab(i) => self.show_tab(i, window, cx),
            MenuAction::Chart => self.open_chart(cx),
            MenuAction::Guide => self.open_guide(cx),
            MenuAction::GuideBrowser => guide_window::open_in_browser(cx),
            MenuAction::About => self.open_about(cx),
        }
    }

    fn open_context(&mut self, position: Point<Pixels>, items: Vec<CopyItem>, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context = Some((position, items));
        cx.notify();
    }

    /// Right click on a cell: the cell is selected and the menu copies it, its row or the table.
    fn cell_context(&mut self, id: &'static str, row: usize, col: usize, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (_, rows) = self.table_data(id, cx);
        let Some(cells) = rows.get(row) else { return };
        let mut items = vec![
            ("Copiar valor", cells.get(col).cloned().unwrap_or_default()),
            ("Copiar linha", data::tsv([cells.as_slice()])),
            ("Copiar tabela", self.table_tsv(id, cx)),
        ];
        if id == T_CHANNELS
            && let Some(r) = self.sorted(T_CHANNELS, &self.channels).get(row)
            && !r[8].is_empty()
        {
            items.push(("Copiar IP e porta", format!("{}:{}", r[8], r[9])));
        }
        self.open_context(at, items, cx);
    }

    fn header_context(&mut self, id: &'static str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (headers, _) = self.table_data(id, cx);
        let items = vec![
            ("Copiar cabeçalho", data::tsv([headers.as_slice()])),
            ("Copiar tabela", self.table_tsv(id, cx)),
        ];
        self.open_context(at, items, cx);
    }

    /// Typed BITBYTE gives its PNTNO (to_pntno), or the inverse; Enter in the field does the same.
    fn convert(&mut self, to_pntno: bool, cx: &mut Context<Self>) {
        let c = &mut self.converters[usize::from(!to_pntno)];
        let text = c.input.read(cx).content.to_string();
        let value = if to_pntno {
            bitbyte::bitbyte_from_ptno(&text)
        } else {
            bitbyte::ptno_from_bitbyte(&text)
        };
        let (number, message) = if value < 0 {
            (bitbyte::NO_NUMBER.to_string(), bitbyte::INVALID_INPUT)
        } else {
            (value.to_string(), "")
        };
        c.output.update(cx, |o, cx| o.set_text(&number, cx));
        c.message = message;
        cx.notify();
    }

    /// Text field with "Copiar valor" on right click (selection, or all of it).
    fn copyable(&self, input: &Entity<TextInput>, cx: &mut Context<Self>) -> gpui::Div {
        let entity = input.clone();
        div().child(input.clone()).on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                let text = entity.read(cx).copy_text();
                this.open_context(e.position, vec![("Copiar valor", text)], cx);
            }),
        )
    }

    fn render_converter_line(&self, to_pntno: bool, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let c = &self.converters[usize::from(!to_pntno)];
        let (label, id) = if to_pntno {
            (bitbyte::TO_PNTNO, "convert-to-pntno")
        } else {
            (bitbyte::TO_BITBYT, "convert-to-bitbyte")
        };
        let message = c.message;
        // Label 150, two fields 170, Converter about 100, four 12 px gaps and the 12 px margin of the message.
        let message_w = (width - 150. - 2. * 170. - 100. - 5. * 12.).max(120.);
        // Owner 20/11: the message sits right of the result, after a comfortable gap, in a box of fixed height (two
        // lines of note text), so a message coming or going never moves the rest of the tab.
        div()
            .flex()
            .gap_3()
            .items_center()
            .child(div().w(px(150.)).font_weight(FontWeight::SEMIBOLD).child(label))
            .child(self.copyable(&c.input, cx).w(px(170.)))
            .child(
                segment(id.into(), bitbyte::CONVERT, true)
                    .on_click(cx.listener(move |this, _, _, cx| this.convert(to_pntno, cx))),
            )
            .child(self.copyable(&c.output, cx).w(px(170.)).font_weight(FontWeight::BOLD))
            .child(
                div()
                    .ml_3()
                    .flex_1()
                    .min_w_0()
                    .h(px(30.))
                    .flex()
                    .items_center()
                    // A definite width (what the fields leave of the tab), so the text wraps instead of widening
                    // the row; a flexible width is not passed to the text measure here.
                    .child(
                        div()
                            .w(px(message_w))
                            .text_size(px(NOTE_PX))
                            .line_height(px(15.))
                            .text_color(rgb(p().error))
                            .child(message),
                    ),
            )
    }

    fn render_bitbyte(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let [d, div_mod] = bitbyte::RANGE_NOTE;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .max_h(px(MAX_TAB_H))
            .gap_2()
            .child(section(bitbyte::TITLE))
            .child(self.render_converter_line(true, width, cx))
            .child(self.render_converter_line(false, width, cx))
            // Owner 19/11: the ranges sit halfway between the converter and the reference, which is at the bottom.
            .child(div().flex_1())
            .child(section(bitbyte::RANGE_TITLE))
            .child(self.table_view(T_RANGES, false, width, cx))
            // Owner 20/11: legend in the note size, about 5 tabs between its two parts.
            .child(
                div()
                    .flex()
                    .text_size(px(NOTE_PX))
                    .child(math(d, NOTE_PX))
                    .child(div().w(px(5. * TAB_W)))
                    .child(div_mod),
            )
            .child(div().flex_1())
            .child(section(bitbyte::REFERENCE_TITLE))
            .child(note_line(bitbyte::SCOPE_LINE, bitbyte::EXCEPTIONS))
    }

    /// Show the computed texts; the field being typed already holds its own text.
    fn sync_fields(&mut self, cx: &mut Context<Self>) {
        for (f, entity) in self.fields.clone() {
            let want = self.calc.text(f).to_string();
            if entity.read(cx).content.as_ref() != want {
                entity.update(cx, |input, cx| input.set_text(&want, cx));
            }
        }
        cx.notify();
    }

    fn input(&self, f: Field) -> Entity<TextInput> {
        self.fields
            .iter()
            .find(|(g, _)| *g == f)
            .map(|(_, e)| e.clone())
            .expect("every field has an input")
    }

    fn labeled(&self, f: Field, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w(px(FIELD_W))
            .child(
                div()
                    .id(field_label(f))
                    .text_color(rgb(p().muted))
                    .when(field_label(f).contains("ENG"), |d| d.tooltip(tip(ENG_TIP)))
                    .child(field_label(f)),
            )
            .child(self.copyable(&self.input(f), cx))
    }

    fn render_analog(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = &self.calc;
        let transducers = [Transducer::Ma0To20, Transducer::Ma4To20].map(|t| {
            segment(
                SharedString::from(format!("t-{}", t.label())),
                t.label(),
                c.transducer == t,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.calc.set_transducer(t);
                this.sync_fields(cx);
            }))
        });
        let polarities = [Polarity::Unipolar, Polarity::Bipolar].map(|p| {
            segment(
                SharedString::from(format!("p-{}", p.label())),
                p.label(),
                c.polarity == p,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.calc.set_polarity(p);
                this.sync_fields(cx);
            }))
        });
        let status_color = if c.status.is_empty() { p().ok } else { p().bad };
        let status = if c.status.is_empty() {
            "Dentro da escala".to_string()
        } else {
            c.status.clone()
        };
        let fields =
            |list: [Field; 4], cx: &mut Context<Self>| div().flex().gap_3().children(list.map(|f| self.labeled(f, cx)));
        // Owner 19/11: narrower fields, and a small chart beside them that follows the calculation.
        let left = 4. * FIELD_W + 3. * 12.;
        let width = content_width(window);
        let chart_w = (width - left - 24.).min(chart::W);
        // One block per section, with room between blocks; Escala and Valor closer to each other (16 px) than to the
        // blocks around them (24 px).
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .gap_6()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child("Transdutor")
                            .children(transducers),
                    )
                    .child(div().flex().gap_2().items_center().child("Faixa").children(polarities))
                    // Right edge of the row, aligned with the table below; opens the chart in its own window.
                    .child(div().flex_1())
                    .child(
                        segment("open-chart".into(), "Gráfico", false)
                            .on_click(cx.listener(|this, _, _, cx| this.open_chart(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_6()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .w(px(left))
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(section("Escala (UTR → SCADA)"))
                                    .child(fields([Field::Min, Field::Max, Field::Bias, Field::Scale], cx)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(section("Valor"))
                                    .child(fields([Field::Eng, Field::Ma, Field::Int16, Field::Hex16], cx))
                                    .child(div().text_color(rgb(status_color)).child(status)),
                            ),
                    )
                    .when(chart_w >= 240., |d| {
                        // Owner 20/11: "BIAS: b   SCALE: s   (x, y)" right under the chart, centered on the plot.
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .child(chart::body(&self.calc, chart_w, SMALL_CHART_H, None))
                                .children(chart::caption_line(&self.calc, chart_w)),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(section("Tabela"))
                    .child(self.table_view(T_ANALOG, false, width, cx))
                    .child(
                        div()
                            .flex()
                            .text_size(px(NOTE_PX))
                            .child(ANALOG_NOTE[0])
                            .child(div().w(px(2. * TAB_W)))
                            .child(ANALOG_NOTE[1]),
                    ),
            )
    }

    /// A table `width` px wide whose cells can be selected (click) and copied (right click, Editar menu). Scrolling
    /// tables fill the height left; the others take their rows' height.
    fn table_view(&self, id: &'static str, scroll: bool, width: f32, cx: &mut Context<Self>) -> gpui::Div {
        let (headers, rows) = self.table_data(id, cx);
        let colors = p();
        let groups: Vec<Option<usize>> = if id == T_CABLES {
            self.cable_shown().into_iter().map(|(g, _)| g).collect()
        } else {
            vec![None; rows.len()]
        };
        // Hover text of the IEC 104 channel rows, in the order on screen.
        let tips: Vec<Option<String>> = if id == T_CHANNELS {
            self.sorted(T_CHANNELS, &self.channels)
                .iter()
                .map(|r| data::channel_tip(r))
                .collect()
        } else {
            vec![None; rows.len()]
        };
        // Open/close mark on the pair number of a Laranja/Violeta group (owner: "expandir em cima do numero").
        let shown: data::Rows = rows
            .iter()
            .zip(&groups)
            .enumerate()
            .map(|(n, (row, group))| {
                let mut row = row.clone();
                if let Some(i) = group {
                    let mark = if self.open_groups.contains(i) {
                        "\u{25be}"
                    } else {
                        "\u{25b8}"
                    };
                    row[2] = format!("{mark} {}", row[2]);
                }
                // "*" on the IEC 104 UTRs, explained by the note under the table (screen only, not copied).
                if tips[n].is_some() {
                    row[0].push('*');
                }
                row
            })
            .collect();
        let header_refs: Vec<&str> = headers.iter().map(String::as_str).collect();
        // Alignment from the values without marks (Par stays a centered range column), width with the mark.
        let mut widths = column_widths(&header_refs, rows.iter());
        if groups.iter().any(Option::is_some) {
            widths[2].0 += 16.;
        }
        // Owner 19/11: the calculator table follows the converter's ranges table (label left, values centered); the
        // UTR, channel and cable tables are centered throughout.
        match id {
            T_ANALOG => widths.iter_mut().skip(1).for_each(|w| w.1 = data::Align::Center),
            T_RTU | T_CHANNELS | T_CABLES => widths.iter_mut().for_each(|w| w.1 = data::Align::Center),
            _ => {}
        }
        // Inside the table border (1 px each side).
        let fitted = fit_widths(&widths.iter().map(|w| w.0).collect::<Vec<_>>(), width - 2.);
        widths.iter_mut().zip(fitted).for_each(|(w, f)| w.0 = f);
        let formula = headers.iter().position(|h| h == "Equação");
        // Owner 20/11: in a color column the squares line up vertically; square and name form one block as wide as the
        // longest name of the column, left aligned inside and centered in the cell.
        let color_block = |c: usize| {
            (id == T_CABLES && data::CABLE_COLOR_COLUMNS.contains(&c)).then(|| {
                let chars = rows
                    .iter()
                    .filter(|r| data::color_swatch(&r[c]).is_some())
                    .map(|r| r[c].chars().count())
                    .max()
                    .unwrap_or(0);
                // shortcut: 7.5 px per character of 14 px Segoe UI; a wrong guess moves the block, never the squares.
                SWATCH + 8. + chars as f32 * 7.5
            })
        };
        let all = self.selection.is_some_and(|s| s.table == id && s.row.is_none());
        let row_count = shown.len();
        let body = shown.into_iter().enumerate().map(|(n, cells)| {
            let picked = self
                .selection
                .and_then(|s| (s.table == id && s.row == Some(n)).then_some(s.col));
            // Every other row in the theme's second row color (the Rust theme has one color), as the Python app. The
            // line between two rows is the top border of the lower one: a row's own background never covers it (a
            // bottom border at a fractional position was painted over by the next row's background).
            let row = div()
                .id((id, n))
                .flex()
                .flex_none()
                .border_color(rgb(colors.line))
                .when(n > 0, |d| d.border_t_1())
                .when(n + 1 == row_count, |d| d.border_b_1())
                .when(n % 2 == 1 && colors.table_alt != colors.table, |d| {
                    d.bg(rgb(colors.table_alt))
                })
                .when(all, |d| {
                    d.bg(rgb(colors.selected)).text_color(rgb(colors.selected_text))
                })
                .children(cells.iter().zip(&widths).enumerate().map(|(c, (text, col))| {
                    let content = match color_block(c) {
                        _ if Some(c) == formula => Content::Equation,
                        Some(w) => Content::Color(w),
                        None => Content::Plain,
                    };
                    let found = id == T_RTU && self.found.contains(&(n, c));
                    cell(text, *col, content)
                        // Owner 20/11: the calculator row ("Atual"), label and values, in bold.
                        .when(id == T_ANALOG && cells[0].starts_with("Atual"), |d| {
                            d.font_weight(FontWeight::BOLD)
                        })
                        .when(found, |d| d.text_color(rgb(colors.found)))
                        .when(picked == Some(c), |d| {
                            d.bg(rgb(colors.selected)).text_color(rgb(colors.selected_text))
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                                this.select_cell(id, n, c, window, cx);
                                // A double click copies the cell, as the Python app.
                                if e.click_count >= 2 {
                                    let text = this.cell_text(id, n, c, cx);
                                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                                }
                            }),
                        )
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                                this.select_cell(id, n, c, window, cx);
                                this.cell_context(id, n, c, e.position, cx);
                            }),
                        )
                }));
            match groups[n] {
                Some(i) => {
                    let open = self.open_groups.contains(&i);
                    row.tooltip(tip(if open {
                        "Fechar o grupo"
                    } else {
                        "Abrir os 9 condutores do grupo"
                    }))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                        // A double click (it also copies the cell) toggles once, not open and closed again.
                        if e.click_count() > 1 {
                            return;
                        }
                        if !this.open_groups.remove(&i) {
                            this.open_groups.insert(i);
                        }
                        // Rows below move: a selected row index would now point elsewhere.
                        this.selection = None;
                        cx.notify();
                    }))
                }
                None => match &tips[n] {
                    Some(text) => row.tooltip(tip(text.clone())),
                    None => row,
                },
            }
        });
        let header = div()
            .flex()
            .flex_none()
            .border_b_1()
            .border_color(rgb(colors.line))
            .font_weight(FontWeight::BOLD)
            .bg(rgb(colors.header))
            .text_color(rgb(colors.header_text))
            .children(headers.iter().zip(&widths).enumerate().map(|(i, (text, col))| {
                // The sorted column shows its direction beside the title (the width comes from the title alone).
                let label = match self.sorts.get(id) {
                    Some(s) if s.col == i => format!("{text} {}", if s.descending { "\u{25be}" } else { "\u{25b4}" }),
                    _ => text.clone(),
                };
                let c = cell(&label, *col, Content::Plain).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| this.sort_by(id, i, cx)),
                );
                if text.contains("ENG") {
                    c.id(("eng-head", i)).tooltip(tip(ENG_TIP)).into_any_element()
                } else {
                    c.into_any_element()
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| this.header_context(id, e.position, cx)),
            );
        let table = div()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(colors.line))
            .bg(rgb(colors.table))
            .when(id == T_RANGES, |d| d.text_size(px(RANGES_PX)))
            .child(header);
        if scroll {
            table.flex_1().min_h_0().child(
                div()
                    .id(SharedString::from(format!("{id}-scroll")))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(body),
            )
        } else {
            table.children(body)
        }
    }

    fn select_cell(&mut self, id: &'static str, row: usize, col: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.found.clear();
        self.selection = Some(Selection {
            table: id,
            row: Some(row),
            col,
        });
        // Out of any text field, so Ctrl+C copies the cell.
        window.focus(&self.focus);
        cx.notify();
    }

    fn render_plain(
        &self,
        id: &'static str,
        title: Option<&'static str>,
        notes: &[&'static str],
        width: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Without notes, one empty note line keeps the table off the bottom edge of the window (owner 20/11).
        let (left, right) = match notes {
            [] => ("\u{a0}", ""),
            [one] => (*one, ""),
            [left, right, ..] => (*left, *right),
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .children(title.map(section))
            .when(id == T_RTU, |d| d.child(self.search_row(cx)))
            .child(self.table_view(id, true, width, cx))
            .child(note_line(left, right).text_color(rgb(p().muted)))
    }

    /// Search of the Localização das UTRs tab, as the Python app: the field, "Filtro ativo" while it filters (its
    /// room kept when hidden, so nothing moves) and "Ir", 8 px apart, above the table.
    fn search_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let active = !self.search.read(cx).content.trim().is_empty();
        div()
            .flex()
            .gap_2()
            .items_center()
            .child(self.copyable(&self.search, cx).flex_1())
            .child(
                div()
                    .text_size(px(NOTE_PX))
                    .when(!active, |d| d.text_color(gpui::transparent_black()))
                    .child("Filtro ativo"),
            )
            .child(
                segment("search-go".into(), "Ir", false)
                    .w(px(42.))
                    .flex()
                    .justify_center()
                    .on_click(cx.listener(|this, _, _, cx| this.find(cx))),
            )
    }
}

/// Width of a calculator field; height of the small chart beside the Escala and Valor fields (about their height).
const FIELD_W: f32 = 140.;
const SMALL_CHART_H: f32 = 210.;

/// The 5 points (0% to 100% of the range) and the value of the calculator ("Atual"), in INT16 order. A current value
/// on one of the points marks that row instead of repeating it.
fn analog_rows(c: &Calc) -> data::Rows {
    let points = c.table().unwrap_or_default();
    let mut rows: Vec<(Option<i64>, Vec<String>)> = points
        .iter()
        .enumerate()
        .map(|(k, r)| {
            (
                r.int16,
                vec![
                    format!("{}%", k * 25),
                    analog::fmt4(r.eng),
                    analog::fmt4(r.ma),
                    r.int16.map_or("--".into(), |v| v.to_string()),
                    r.int16.map_or("--".into(), analog::hex16),
                    r.scada_eng.map_or("--".into(), analog::fmt4),
                ],
            )
        })
        .collect();
    let current = analog::parse_int16(c.text(Field::Int16))
        .ok()
        .filter(|_| c.status.is_empty());
    if let (Some(raw), Ok((_, _, bias, scale))) = (current, c.range()) {
        match rows.iter_mut().find(|(int16, _)| *int16 == Some(raw)) {
            Some((_, row)) => row[0] = format!("Atual ({})", row[0]),
            None => {
                let at = rows
                    .iter()
                    .take_while(|(int16, _)| int16.is_some_and(|v| v < raw))
                    .count();
                let text = |f: Field| c.text(f).to_string();
                // The typed or computed value, cut to 4 decimals like the rest of the table.
                let value = |f: Field| analog::parse_finite_float(c.text(f), "").map_or(text(f), analog::fmt4);
                rows.insert(
                    at,
                    (
                        Some(raw),
                        vec![
                            "Atual".into(),
                            value(Field::Eng),
                            value(Field::Ma),
                            // From the count, not the typed text ("1999", "0XFFFF", "+100").
                            raw.to_string(),
                            analog::hex16(raw),
                            analog::fmt4(analog::eng_from_int16(bias, scale, raw)),
                        ],
                    ),
                );
            }
        }
    }
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Hover text of a button, row or label (GPUI shows it after a short delay).
struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(560.))
            .px_2()
            .py_1()
            .bg(rgb(p().menu))
            .border_1()
            .border_color(rgb(p().line))
            .rounded_sm()
            .shadow_md()
            .text_color(rgb(p().text))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(self.0.clone())
    }
}

fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView {
    let text = text.into();
    move |_, cx| {
        let text = text.clone();
        cx.new(|_| Tip(text)).into()
    }
}

/// One note line under a block (owner 20/11): `left` at the left edge, `right` on the same line ending at the right
/// edge (it wraps inside its own space only if the window is too narrow).
fn note_line(left: &'static str, right: &'static str) -> gpui::Div {
    div()
        .flex()
        .gap_x(px(16.))
        .text_size(px(NOTE_PX))
        .child(div().flex_none().child(left))
        .child(div().flex_1().min_w_0().text_right().child(right))
}

fn section(title: &'static str) -> gpui::Div {
    div()
        .mt_1()
        .font_weight(FontWeight::BOLD)
        .border_b_1()
        .border_color(rgb(p().line))
        .child(title)
}

/// Button in the colors of the theme on screen: filled with the primary color when chosen (`active`).
fn segment(id: SharedString, label: &'static str, active: bool) -> Stateful<gpui::Div> {
    segment_with(p(), id, label, active)
}

/// Button in the colors of `colors` (the guide window keeps the light ones in every theme).
fn segment_with(colors: &theme::Palette, id: SharedString, label: &'static str, active: bool) -> Stateful<gpui::Div> {
    let hover = colors.hover;
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_sm()
        .border_1()
        .border_color(rgb(if active { colors.primary } else { colors.button_border }))
        .bg(rgb(if active { colors.primary } else { colors.button }))
        .text_color(rgb(if active { colors.on_primary } else { colors.text }))
        .when(!active, |d| d.hover(move |s| s.bg(rgb(hover))))
        .cursor_pointer()
        .child(label)
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = p();
        let (hover, selected) = (colors.hover, colors.selected);
        // GPUI on Windows draws no native menu bar, so the menu is drawn here.
        let menu_bar = div()
            .flex()
            .px_2()
            .h(px(MENU_BAR_HEIGHT))
            .items_center()
            .bg(rgb(colors.menu))
            .border_b_1()
            .border_color(rgb(colors.line))
            .children(MENUS.iter().enumerate().map(|(i, (title, _))| {
                div()
                    .id(*title)
                    .w(px(MENU_WIDTHS[i]))
                    .px_3()
                    .py_1()
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .when(self.open_menu == Some(i), |d| d.bg(rgb(selected)))
                    .hover(move |s| s.bg(rgb(hover)))
                    .child(*title)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_menu = if this.open_menu == Some(i) { None } else { Some(i) };
                        this.themes_open = false;
                        this.context = None;
                        cx.notify();
                    }))
            }));
        let panel = || {
            div()
                .absolute()
                .py_1()
                .bg(rgb(colors.menu))
                .border_1()
                .border_color(rgb(colors.line))
                .shadow_md()
                .occlude()
        };
        let dropdown = self.open_menu.map(|i| {
            panel()
                .top(px(MENU_BAR_HEIGHT))
                .left(px(menu_left(i)))
                .w(px(DROPDOWN_W))
                .children(MENUS[i].1.iter().map(|&(label, keys, action)| {
                    let label = match action {
                        MenuAction::Tab(t) => TABS[t].1,
                        _ => label,
                    };
                    div()
                        .id(label)
                        .flex()
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .when(action == MenuAction::Themes && self.themes_open, |d| {
                            d.bg(rgb(selected))
                        })
                        .hover(move |s| s.bg(rgb(hover)))
                        .child(div().flex_1().child(label))
                        .child(div().text_color(rgb(colors.muted)).child(keys))
                        // Configurações > Tema opens under the mouse, as a menu of the Python app.
                        .when(action == MenuAction::Themes, |d| {
                            d.on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                if *hovered {
                                    this.themes_open = true;
                                    cx.notify();
                                }
                            }))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| this.run(action, window, cx)))
                }))
        });
        // The themes, beside Configurações > Tema; the one on screen checked.
        let themes = (self.themes_open && self.open_menu.is_some()).then(|| {
            let i = self.open_menu.unwrap_or(0);
            panel()
                .top(px(MENU_BAR_HEIGHT))
                .left(px(menu_left(i) + DROPDOWN_W - 4.))
                .w(px(160.))
                .children(theme::THEMES.iter().enumerate().map(|(t, (key, name, _))| {
                    div()
                        .id(*key)
                        .flex()
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(hover)))
                        .child(
                            div()
                                .w(px(20.))
                                .child(if t == theme::current() { "\u{2713}" } else { "" }),
                        )
                        .child(*name)
                        .on_click(cx.listener(move |this, _, _, cx| this.set_theme(t, cx)))
                }))
        });
        let viewport = window.viewport_size();
        let context = self.context.as_ref().map(|(at, items)| {
            // Kept inside the window near the right and bottom edges.
            let w = 200.;
            let h = items.len() as f32 * 28. + 10.;
            let left = f32::from(at.x).min(f32::from(viewport.width) - w - 4.).max(0.);
            let top = f32::from(at.y).min(f32::from(viewport.height) - h - 4.).max(0.);
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(w))
                .py_1()
                .bg(rgb(colors.menu))
                .border_1()
                .border_color(rgb(colors.line))
                .shadow_md()
                .occlude()
                .children(items.iter().enumerate().map(|(n, (label, text))| {
                    let text = text.clone();
                    div()
                        .id(("context", n))
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(hover)))
                        .child(*label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                            this.context = None;
                            cx.notify();
                        }))
                }))
        });
        // Any click outside an open menu closes it (and does nothing else).
        let backdrop = (self.open_menu.is_some() || self.context.is_some()).then(|| {
            let close = |this: &mut MainView, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<MainView>| {
                this.open_menu = None;
                this.themes_open = false;
                this.context = None;
                cx.notify();
            };
            div()
                .absolute()
                .top(px(MENU_BAR_HEIGHT))
                .left_0()
                .size_full()
                .occlude()
                .on_mouse_down(MouseButton::Left, cx.listener(close))
                .on_mouse_down(MouseButton::Right, cx.listener(close))
        });
        let width = content_width(window);
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .max_w(px(MAX_W))
            .gap_3()
            .p_4()
            // mb_3: room between the tabs and the first content of every tab (owner 19/11).
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_1()
                    .mb_3()
                    .border_b_1()
                    .border_color(rgb(colors.line))
                    .children(TABS.iter().enumerate().map(|(i, &(tab, label))| {
                        let active = self.tab == tab;
                        div()
                            .id(label)
                            .px_3()
                            .py_1()
                            .cursor_pointer()
                            .border_b_2()
                            .border_color(rgb(if active { colors.primary } else { colors.bg }))
                            .when(active, |d| d.font_weight(FontWeight::BOLD))
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| this.show_tab(i, window, cx)))
                    }))
                    // The theme square at the right of the tabs, as the Python app: a click shows the next theme.
                    .child(div().flex_1())
                    .child({
                        let accent_hover = colors.accent_hover;
                        div()
                            .id("theme-square")
                            .size(px(14.))
                            .mb(px(6.))
                            .mr_1()
                            .rounded(px(2.))
                            .bg(rgb(colors.accent))
                            .hover(move |s| s.bg(rgb(accent_hover)))
                            .cursor_pointer()
                            .tooltip(tip("tema"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_theme((theme::current() + 1) % theme::THEMES.len(), cx)
                            }))
                    }),
            )
            .map(|d| match self.tab {
                Tab::Analog => d.child(self.render_analog(window, cx).into_any_element()),
                Tab::BitByte => d.child(self.render_bitbyte(width, cx).into_any_element()),
                Tab::Rtu => d.child(self.render_plain(T_RTU, None, &[], width, cx).into_any_element()),
                Tab::Channels => d.child(
                    self.render_plain(T_CHANNELS, None, &data::CHANNEL_NOTES, width, cx)
                        .into_any_element(),
                ),
                Tab::Cables => d.child(
                    self.render_plain(T_CABLES, Some(data::CABLE_TITLE), &[], width, cx)
                        .into_any_element(),
                ),
            });
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .key_context("MainView")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &CopySelection, window, cx| this.copy_selection(window, cx)))
            .on_action(cx.listener(|this, _: &CopyTable, _, cx| this.copy_table(cx)))
            .on_action(cx.listener(|this, _: &SelectAll, window, cx| this.select_all(window, cx)))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &ShowTab1, window, cx| this.show_tab(0, window, cx)))
            .on_action(cx.listener(|this, _: &ShowTab2, window, cx| this.show_tab(1, window, cx)))
            .on_action(cx.listener(|this, _: &ShowTab3, window, cx| this.show_tab(2, window, cx)))
            .on_action(cx.listener(|this, _: &ShowTab4, window, cx| this.show_tab(3, window, cx)))
            .on_action(cx.listener(|this, _: &ShowTab5, window, cx| this.show_tab(4, window, cx)))
            .on_action(cx.listener(|this, _: &OpenChart, _, cx| this.open_chart(cx)))
            .on_action(cx.listener(|this, _: &OpenGuide, _, cx| this.open_guide(cx)))
            .on_action(cx.listener(|this, _: &CloseMenus, _, cx| {
                this.open_menu = None;
                this.themes_open = false;
                this.context = None;
                cx.notify();
            }))
            .bg(rgb(colors.bg))
            .text_color(rgb(colors.text))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(menu_bar)
            // Centered when the window is wider than MAX_W.
            .child(div().flex().flex_1().min_h_0().justify_center().child(content))
            // Last children, so they paint over the content.
            .children(backdrop)
            .children(dropdown)
            .children(themes)
            .children(context)
    }
}

/// Width and alignment of a table column.
type Col = (f32, data::Align);

/// Column widths that fit the longest text (no cut field, e.g. IP), and the alignment of each column's cells.
fn column_widths<'a>(headers: &[&str], rows: impl Iterator<Item = &'a Vec<String>>) -> Vec<Col> {
    // Headers are bold: about 10% wider than the same count of regular characters.
    let mut chars: Vec<usize> = headers.iter().map(|h| h.chars().count() * 11 / 10 + 1).collect();
    let mut kinds = vec![data::CellKind::Empty; headers.len()];
    for row in rows {
        for ((c, k), cell) in chars.iter_mut().zip(kinds.iter_mut()).zip(row) {
            *c = (*c).max(cell.chars().count());
            *k = (*k).max(data::cell_kind(cell));
        }
    }
    chars
        .into_iter()
        .zip(kinds)
        .map(|(c, k)| (c as f32 * 8. + 28., k.align()))
        .collect()
}

/// Widths of the columns of a table `total` px wide. Owner 19/11: columns are spaced by their centers, so they are
/// equal; a column whose text needs more than its share keeps what it needs and the others split the rest equally.
/// In a window too narrow for every text, each column gives back in proportion.
fn fit_widths(need: &[f32], total: f32) -> Vec<f32> {
    let sum: f32 = need.iter().sum();
    if sum >= total {
        return need.iter().map(|n| n * total / sum).collect();
    }
    let mut share = total / need.len() as f32;
    // Each pass fixes the columns wider than the share; n passes reach the end.
    for _ in 0..need.len() {
        let (wide, rest) = need
            .iter()
            .fold((0., 0), |(w, r), &n| if n > share { (w + n, r) } else { (w, r + 1) });
        share = (total - wide) / rest as f32;
    }
    need.iter().map(|&n| n.max(share)).collect()
}

/// Width of the content of a tab: the window less the 16 px padding on each side, up to MAX_W.
fn content_width(window: &Window) -> f32 {
    f32::from(window.viewport_size().width).min(MAX_W) - 2. * 16.
}

/// What a table cell draws besides its text.
#[derive(Clone, Copy, PartialEq)]
enum Content {
    Plain,
    /// An equation of the ranges table (see `equation`).
    Equation,
    /// A cable color name after a small square of that color, in a block of the given width (same in the whole
    /// column, so the squares line up).
    Color(f32),
}

/// Side of the color square of the cable table.
const SWATCH: f32 = 10.;

fn cell(text: &str, (w, align): Col, content: Content) -> gpui::Div {
    // Values never wrap; the widths come from fit_widths.
    let cell = div().w(px(w)).flex_none().px_3().py_1().whitespace_nowrap();
    let cell = match (content, data::color_swatch(text)) {
        (Content::Equation, _) => cell.child(equation(text)),
        (Content::Color(block), Some(color)) => cell.child(
            div().flex().justify_center().child(
                div()
                    .w(px(block))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(SWATCH))
                            .flex_none()
                            .rounded(px(2.))
                            .border_1()
                            .border_color(rgb(p().line))
                            .bg(rgb(color)),
                    )
                    .child(text.to_string()),
            ),
        ),
        _ if text.contains("S_F") => {
            // S_F is only in the Pontos Digitais table.
            cell.child(math(text, RANGES_PX).when(align == data::Align::Center, |d| d.justify_center()))
        }
        _ => cell.child(text.to_string()),
    };
    // The header follows its column (REGRA_VISUAL.md).
    match align {
        data::Align::Left => cell,
        data::Align::Center => cell.text_center(),
    }
}

/// Text with the math of the ranges table: S_F (TeX notation) written S with a subscript F, and the variable d in
/// italics, in text of `size` px. Inline, so it can sit in a line of text or in a header cell.
fn math(text: &str, size: f32) -> gpui::Div {
    let mut line = div().flex().whitespace_nowrap();
    for (i, part) in text.split("S_F").enumerate() {
        if i > 0 {
            // shortcut: subscript as a smaller F 0.4 em lower, fine for one letter; a real typesetter would place it.
            line = line
                .child("S")
                .child(div().text_size(px(size * 0.72)).pt(px(size * 0.4)).child("F"));
        }
        if !part.is_empty() {
            line = line.child(italic_d(part));
        }
    }
    line
}

/// A rule typeset as an equation: every "=" in the column at the same place (the left sides are right aligned in a
/// fixed width) and the variable d in italics, as in a math text.
fn equation(rule: &str) -> gpui::Div {
    let Some((left, right)) = rule.split_once(" = ") else {
        return div().child(rule.to_string());
    };
    div()
        .flex()
        // shortcut: "PNTNO" in 14 px Segoe UI is about 48 px; a longer left side would need a measured width.
        .child(div().w(px(50.)).flex_none().text_right().child(left.to_string()))
        .child(div().px_1().child("="))
        .child(italic_d(right))
}

/// The text with every standalone d (the variable, not the d of "mod") in italics.
fn italic_d(text: &str) -> StyledText {
    let italic = HighlightStyle {
        font_style: Some(FontStyle::Italic),
        ..Default::default()
    };
    let d: Vec<_> = text
        .char_indices()
        .filter(|&(i, c)| c == 'd' && !is_word(text, i, 1))
        .map(|(i, _)| (i..i + 1, italic))
        .collect();
    StyledText::new(text.to_string()).with_highlights(d)
}

/// True when the `len` bytes at `i` of `text` touch a letter on either side (part of a word, as in "mod").
fn is_word(text: &str, i: usize, len: usize) -> bool {
    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    letter(text[..i].chars().next_back()) || letter(text[i + len..].chars().next())
}

/// Panics also go to the log file (time, thread, message, location, backtrace); then the default hook runs.
fn install_panic_log() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(dir) = nmr5_rtu_bitbyte_rust::log_dir() {
            // shortcut: Unix seconds (UTC) instead of a calendar date, std has no date formatting.
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let report = format!(
                "---- unix {time}, versao {}, thread {}\n{info}\n{}",
                nmr5_rtu_bitbyte_rust::APP_VERSION,
                std::thread::current().name().unwrap_or("?"),
                std::backtrace::Backtrace::force_capture()
            );
            nmr5_rtu_bitbyte_rust::append_log(&dir, &report);
        }
        previous(info);
    }));
}

/// Linux: X11 first, Wayland as fallback (warning returned), neither: message on stderr and exit 2.
#[cfg(target_os = "linux")]
fn choose_display() -> Option<nmr5_rtu_bitbyte_rust::display::Warning> {
    use nmr5_rtu_bitbyte_rust::display::{self, Backend, Choice};
    // ":N" / ":N.S" is the local socket /tmp/.X11-unix/XN (or its abstract twin); other forms are not probed.
    let x_server = |d: &str| {
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::{SocketAddr, UnixStream};
        let Some(n) = d.strip_prefix(':') else { return true };
        let path = format!("/tmp/.X11-unix/X{}", n.split('.').next().unwrap_or(""));
        UnixStream::connect(&path).is_ok()
            || SocketAddr::from_abstract_name(path.as_bytes()).is_ok_and(|a| UnixStream::connect_addr(&a).is_ok())
    };
    let x_ok = std::env::var("DISPLAY").is_ok_and(|d| !d.is_empty() && x_server(&d));
    let os_release = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    match display::decide(|k| std::env::var(k).ok(), x_ok, &os_release) {
        Choice::Use(Backend::X11, _) => {
            // "--display-warning" shows, over X11, the warning of a start without DISPLAY (capture scripts: gpui
            // 0.2.2 needs xdg_wm_base 2+, which the WSLg compositor lacks, so the real fallback cannot open there).
            let hidden_display = |k: &str| std::env::var(k).ok().filter(|_| k != "DISPLAY");
            let demo = std::env::args()
                .any(|a| a == "--display-warning")
                .then(|| display::decide(hidden_display, false, &os_release));
            // SAFETY: first thing in main, before gpui or any other thread starts.
            unsafe { std::env::remove_var("WAYLAND_DISPLAY") };
            match demo {
                Some(Choice::Use(_, warning)) => warning,
                _ => None,
            }
        }
        Choice::Use(Backend::Wayland, warning) => {
            if let Some(w) = &warning {
                eprintln!("{}", w.text());
                if let Some(dir) = nmr5_rtu_bitbyte_rust::log_dir() {
                    nmr5_rtu_bitbyte_rust::append_log(&dir, &format!("---- aviso\n{}", w.text()));
                }
            }
            warning
        }
        Choice::Fail(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}

fn main() {
    install_panic_log();
    // The theme of the last run; "--theme KEY" (capture scripts) shows another one for this run only.
    theme::set(theme::settings_dir().map_or(theme::DEFAULT, |dir| theme::load(&dir)));
    let args: Vec<String> = std::env::args().collect();
    if let Some(index) = args
        .iter()
        .position(|a| a == "--theme")
        .and_then(|i| theme::index_of(args.get(i + 1)?))
    {
        theme::set(index);
    }
    #[cfg(target_os = "linux")]
    let display_warning = choose_display();
    Application::new().run(move |cx: &mut App| {
        input::bind_keys(cx);
        bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(1060.), px(760.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(nmr5_rtu_bitbyte_rust::window_title().into()),
                ..Default::default()
            }),
            // Linux: matches the .desktop file of the .deb (menu icon and window grouping).
            app_id: Some("nmr5-rtu-bitbyte-rust".into()),
            ..Default::default()
        };
        let main = cx
            .open_window(options, |window, cx| {
                let view = cx.new(MainView::new);
                // Keys (Ctrl+C, Ctrl+1...) work from the start, before any click.
                window.focus(&view.read(cx).focus.clone());
                view
            })
            .expect("open the main window");
        // Capture scripts, no clicking: "--chart" / "--guide" / "--about" open Exibir > Grafico / Ajuda > Guia NMR5 /
        // Ajuda > Sobre; "--menu N" opens menu N (0-4) of the bar.
        let args: Vec<String> = std::env::args().collect();
        let value = |name: &str| {
            args.iter()
                .position(|a| a == name)
                .and_then(|i| args.get(i + 1).cloned())
        };
        main.update(cx, |view, _, cx| {
            // "--bitbyt N" / "--pntno N" fill the BITBYTE → PNTNO / PNTNO → BITBYTE field and convert (no typing).
            for (name, to_pntno) in [("--bitbyt", true), ("--pntno", false)] {
                if let Some(text) = value(name) {
                    let c = &view.converters[usize::from(!to_pntno)];
                    c.input.update(cx, |input, cx| input.set_text(&text, cx));
                    view.convert(to_pntno, cx);
                }
            }
            // "--eng X" types X in Valor de engenharia (the current value off the 5 points, for captures).
            if let Some(text) = value("--eng") {
                view.calc.edit(Field::Eng, &text);
                view.sync_fields(cx);
            }
            // "--search TEXT" types TEXT in the search of Localização das UTRs and presses Ir.
            if let Some(text) = value("--search") {
                view.search.update(cx, |input, cx| input.set_text(&text, cx));
                view.find(cx);
            }
            // "--sort 6" / "--sort 6,6": header 6 of the tab's table clicked once / twice (ascending / descending).
            if let Some(cols) = value("--sort") {
                let id = tab_table(view.tab);
                let count = view.table_data(id, cx).0.len();
                for col in cols.split(',').filter_map(|c| c.parse().ok()).filter(|&c| c < count) {
                    view.sort_by(id, col, cx);
                }
            }
            view.open_menu = value("--menu")
                .and_then(|m| m.parse().ok())
                .filter(|&m| m < MENUS.len());
            // "--menu 3 --themes": Configurações with Tema open.
            view.themes_open = args.iter().any(|a| a == "--themes");
            if args.iter().any(|a| a == "--chart") {
                view.open_chart(cx);
            }
            if args.iter().any(|a| a == "--guide") {
                view.open_guide(cx);
            }
            if args.iter().any(|a| a == "--about") {
                view.open_about(cx);
            }
        })
        .expect("main window is open");
        // Shown on every start while X11 is missing (REGRA_X11.md).
        #[cfg(target_os = "linux")]
        if let Some(warning) = display_warning {
            notice::open(warning, cx);
        }
        // Closing the main window ends the app, even with the chart or Sobre still open.
        cx.on_window_closed(|cx| {
            if cx.windows().iter().all(|w| w.downcast::<MainView>().is_none()) {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::fit_widths;

    #[test]
    fn columns_are_equal_unless_a_text_needs_more() {
        assert_eq!(fit_widths(&[50., 80., 60.], 600.), [200., 200., 200.]);
        // The 356 px equation keeps its width; the others share the rest equally.
        assert_eq!(
            fit_widths(&[150., 60., 110., 90., 356.], 1000.),
            [161., 161., 161., 161., 356.]
        );
        // 170 > 161: a second pass fixes it too.
        assert_eq!(
            fit_widths(&[170., 60., 110., 90., 356.], 1000.),
            [170., 158., 158., 158., 356.]
        );
        // Two columns wider than the first share (250): the rest split what they leave.
        assert_eq!(fit_widths(&[300., 400., 50., 50.], 1000.), [300., 400., 150., 150.]);
        // Too narrow for every text: in proportion.
        assert_eq!(fit_widths(&[100., 300.], 200.), [50., 150.]);
    }
}
