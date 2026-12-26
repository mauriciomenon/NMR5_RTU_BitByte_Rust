// No console window behind the GUI in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod chart;
mod guide_window;
mod input;
#[cfg(target_os = "linux")]
mod notice;

use gpui::{
    App, Application, Bounds, ClickEvent, ClipboardItem, Context, ElementId, Entity, FocusHandle, FontStyle,
    FontWeight, HighlightStyle, KeyBinding, Modifiers, ModifiersChangedEvent, MouseButton, MouseDownEvent, Pixels,
    Point, SharedString, Stateful, StyledText, TextRun, TitlebarOptions, Window, WindowBounds, WindowHandle,
    WindowOptions, actions, anchored, deferred, div, prelude::*, px, rgb, size,
};
use input::TextInput;
use nmr5_rtu_bitbyte_rust::analog::{
    self, ANALOG_HEADERS, CURRENT_ROW, Calc, FIELDS, Field, Polarity, Status, Transducer,
};
use nmr5_rtu_bitbyte_rust::{bitbyte, data, layout, search, theme};
use std::collections::{HashMap, HashSet};

/// Colors of the theme on screen (Configurações > Tema).
fn p() -> &'static theme::Palette {
    theme::palette()
}

/// Hover text of every "ENG" (engineering units) label.
const ENG_TIP: &str = "Unidades de Engenharia";

// Keys that are not menu commands: the menus by keyboard (as the Qt menu bar), Enter/Space (also on a cable group
// row), Tab between the fields, Esc; Dismiss closes Sobre and the display warning (Enter and Esc).
actions!(
    nmr5,
    [
        AltAlone,
        OpenMenuBar,
        MenuUp,
        MenuDown,
        MenuLeft,
        MenuRight,
        Activate,
        CloseMenus,
        FocusNext,
        FocusPrev,
        Dismiss
    ]
);

/// A command of a menu entry or of its key: one action (Run) carries every command, so each key is bound once (KEYS).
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

#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = nmr5, no_json)]
struct Run(MenuAction);

// GPUI on Windows draws no native menu bar (set_menus only stores the menus), so the app draws its own.
// (label, action); Exibir's tab entries take their labels from TABS. Each command is in one menu only. Same menus
// as the Python app.
type MenuItem = (&'static str, MenuAction);
const MENUS: [(&str, &[MenuItem]); 5] = [
    (
        "Arquivo",
        &[
            ("Limpar filtros/cálculos", MenuAction::Clear),
            ("Sair", MenuAction::Quit),
        ],
    ),
    (
        "Editar",
        &[
            (data::COPY, MenuAction::Copy),
            (data::COPY_TABLE, MenuAction::CopyTable),
            ("Selecionar tudo", MenuAction::SelectAll),
        ],
    ),
    (
        "Exibir",
        &[
            ("", MenuAction::Tab(0)),
            ("", MenuAction::Tab(1)),
            ("", MenuAction::Tab(2)),
            ("", MenuAction::Tab(3)),
            ("", MenuAction::Tab(4)),
            (chart::NAME, MenuAction::Chart),
        ],
    ),
    ("Configurações", &[("Tema", MenuAction::Themes)]),
    (
        "Ajuda",
        &[
            (guide_window::NAME, MenuAction::Guide),
            ("Guia no navegador", MenuAction::GuideBrowser),
            (about::NAME, MenuAction::About),
        ],
    ),
];
/// The key of each menu command, bound in the main window; the menus show it ("ctrl-shift-c" as "Ctrl+Shift+C").
const KEYS: [(&str, MenuAction); 11] = [
    ("ctrl-q", MenuAction::Quit),
    ("ctrl-c", MenuAction::Copy),
    ("ctrl-shift-c", MenuAction::CopyTable),
    ("ctrl-a", MenuAction::SelectAll),
    ("ctrl-1", MenuAction::Tab(0)),
    ("ctrl-2", MenuAction::Tab(1)),
    ("ctrl-3", MenuAction::Tab(2)),
    ("ctrl-4", MenuAction::Tab(3)),
    ("ctrl-5", MenuAction::Tab(4)),
    ("ctrl-g", MenuAction::Chart),
    ("f1", MenuAction::Guide),
];
const MENU_BAR_HEIGHT: f32 = 29.;
/// Width of an open menu.
const DROPDOWN_W: f32 = 290.;

/// Right column of a menu entry: its key as the menus write it, the arrow of Tema.
fn shortcut(action: MenuAction) -> String {
    if action == MenuAction::Themes {
        return "\u{25b8}".into();
    }
    let key = KEYS.iter().find(|k| k.1 == action).map_or("", |k| k.0);
    let capital = |part: &str| part[..1].to_uppercase() + &part[1..];
    key.split('-')
        .filter(|p| !p.is_empty())
        .map(capital)
        .collect::<Vec<_>>()
        .join("+")
}

fn bind_keys(cx: &mut App) {
    let main = Some("MainView");
    cx.bind_keys(KEYS.map(|(key, action)| KeyBinding::new(key, Run(action), main)));
    cx.bind_keys([
        KeyBinding::new("alt", AltAlone, main),
        KeyBinding::new("f10", OpenMenuBar, main),
        KeyBinding::new("up", MenuUp, main),
        KeyBinding::new("down", MenuDown, main),
        KeyBinding::new("left", MenuLeft, main),
        KeyBinding::new("right", MenuRight, main),
        KeyBinding::new("enter", Activate, main),
        KeyBinding::new("space", Activate, main),
        KeyBinding::new("escape", CloseMenus, main),
        KeyBinding::new("tab", FocusNext, main),
        KeyBinding::new("shift-tab", FocusPrev, main),
        KeyBinding::new("enter", Dismiss, Some("Dialog")),
        KeyBinding::new("escape", Dismiss, Some("Dialog")),
    ]);
}

/// The bar menu open, as the Qt menu bar: by mouse, or by keyboard (Alt or F10 highlights the first title; arrows,
/// Enter, Space and Esc move, open, run and close).
#[derive(Clone, Copy, PartialEq)]
struct Menu {
    /// Menu of the bar.
    index: usize,
    /// Its list is open (false: only the title is highlighted).
    popup: bool,
    /// Configurações > Tema open beside it.
    themes: bool,
    /// Entry the keyboard highlights in the innermost open list (the themes while `themes`).
    cursor: Option<usize>,
}

impl Menu {
    fn new(index: usize) -> Menu {
        Menu {
            index,
            popup: true,
            themes: false,
            cursor: None,
        }
    }

    /// Entries of the innermost open list.
    fn len(&self) -> usize {
        if self.themes {
            theme::THEMES.len()
        } else {
            MENUS[self.index].1.len()
        }
    }

    /// Row of Tema in this menu (Configurações), where the keyboard goes back when the themes close.
    fn themes_row(&self) -> Option<usize> {
        MENUS[self.index].1.iter().position(|e| e.1 == MenuAction::Themes)
    }
}

/// Alt pressed and released alone opens the menu bar, as in Qt and Win32: `alone` after the modifiers went from
/// `before` to `now`. A press that does not start from no modifier, or another modifier before the release (Alt+Shift
/// switches the keyboard layout; AltGr is Ctrl+Alt), cancels it; GPUI sends its "alt" after those too.
fn alt_alone(alone: bool, before: Modifiers, now: Modifiers) -> bool {
    now == Modifiers::alt() && (alone || before == Modifiers::none())
}

/// A tab of the window; each has one table, so the tab also names its table (selection, menus, copy).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tab {
    Analog,
    BitByte,
    Rtu,
    Channels,
    Cables,
}

/// The tabs in screen order (`tab as usize` is the index).
const TABS: [(Tab, &str); 5] = [
    (Tab::Analog, "Pontos Analógicos"),
    (Tab::BitByte, bitbyte::TAB),
    (Tab::Rtu, "Localização das UTRs"),
    (Tab::Channels, "Canais e Protocolos"),
    (Tab::Cables, "Cabos"),
];

impl Tab {
    fn label(self) -> &'static str {
        TABS[self as usize].1
    }

    /// Tables a click on a header sorts, as the Python app.
    fn sortable(self) -> bool {
        matches!(self, Tab::Rtu | Tab::Channels | Tab::Cables)
    }
}

/// A table as on screen and as copied, built in one place (`MainView::table`) so its rows, their cable groups and
/// their addresses always line up.
struct Table {
    headers: Vec<String>,
    /// Cells without the screen marks (open/close, "*").
    rows: data::Rows,
    /// Per row: the cable group it opens (Laranja/Violeta rows).
    groups: Vec<Option<usize>>,
    /// Per row: IP and port of an IEC 104 channel.
    addresses: Vec<Option<(String, String)>>,
}

impl Table {
    fn new(headers: &[&str], rows: data::Rows) -> Table {
        Table {
            headers: headers.iter().map(|h| h.to_string()).collect(),
            groups: vec![None; rows.len()],
            addresses: vec![None; rows.len()],
            rows,
        }
    }

    fn tsv(&self) -> String {
        data::tsv(std::iter::once(self.headers.as_slice()).chain(self.rows.iter().map(Vec::as_slice)))
    }
}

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
    tab: Tab,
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
    /// One per field, in FIELDS order (`field as usize`).
    fields: [Entity<TextInput>; 8],
    /// One per direction of bitbyte::DIRECTIONS.
    converters: [Converter; 2],
    rtu: data::Rows,
    channels: data::Rows,
    cables: data::Rows,
    /// Indexes of the Laranja/Violeta cable rows shown open (9 conductors).
    open_groups: HashSet<usize>,
    /// Column and direction of each sortable table whose header was clicked (data order until then).
    sorts: HashMap<Tab, data::Sort>,
    selection: Option<Selection>,
    /// Search field of the Localização das UTRs tab, and the cells "Ir" (or Enter) marked: (shown row, column).
    search: Entity<TextInput>,
    found: HashSet<(usize, usize)>,
    menu: Option<Menu>,
    /// Focus to give back when a menu opened by Alt or F10 closes.
    menu_focus: Option<FocusHandle>,
    /// Row of the cable table last clicked (Qt's current row): Enter and Space open or close its group.
    current_cable: Option<usize>,
    /// Alt went down alone and nothing else happened yet (see `alt_alone`); the modifiers held now.
    alt_alone: bool,
    modifiers: Modifiers,
    /// Right-click menu: position and (label, text copied).
    context: Option<(Point<Pixels>, Vec<CopyItem>)>,
    chart_window: Option<WindowHandle<chart::ChartView>>,
    about_window: Option<WindowHandle<about::AboutView>>,
    guide_window: Option<WindowHandle<guide_window::GuideView>>,
}

impl MainView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // An Alt pressed before leaving the window (Alt+Tab) is not an Alt alone when the window comes back.
        cx.observe_window_activation(window, |this, window, _| {
            if !window.is_window_active() {
                this.alt_alone = false;
            }
        })
        .detach();
        let converters = [0, 1].map(|i| {
            let input = cx.new(|cx| TextInput::new("", cx));
            cx.subscribe(&input, move |this: &mut MainView, _, _: &input::Submitted, cx| {
                this.convert(i, cx)
            })
            .detach();
            Converter {
                input,
                output: cx.new(|cx| TextInput::read_only("", cx)),
                message: "",
            }
        });
        let calc = Calc::default();
        let fields = FIELDS.map(|f| {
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
            entity
        });
        // "--tab N" opens tab N (0-4): lets a capture script show a tab without clicking.
        let tab = arg("--tab")
            .and_then(|i| i.parse::<usize>().ok())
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
            menu: None,
            menu_focus: None,
            current_cable: None,
            alt_alone: false,
            modifiers: Modifiers::none(),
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
            main.update(cx, |this, _| this.chart_window = handle);
        });
    }

    fn open_guide(&mut self, cx: &mut Context<Self>) {
        self.guide_window = guide_window::open(self.guide_window, cx);
    }

    fn open_about(&mut self, cx: &mut Context<Self>) {
        self.about_window = about::open(self.about_window, cx);
    }

    /// Every text field, editable or not.
    fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        self.fields
            .iter()
            .chain(self.converters.iter().flat_map(|c| [&c.input, &c.output]))
            .chain(std::iter::once(&self.search))
    }

    /// Rows of a table in the order on screen (the data order until a header is clicked).
    fn sorted(&self, tab: Tab, rows: &data::Rows) -> data::Rows {
        data::sorted(rows, self.sorts.get(&tab).copied())
            .into_iter()
            .map(|i| rows[i].clone())
            .collect()
    }

    /// The table of a tab as on screen: in the order of the header clicked, the UTRs with the text of the search
    /// field, the open cable groups with their conductors.
    fn table(&self, tab: Tab, cx: &App) -> Table {
        match tab {
            Tab::Analog => Table::new(&ANALOG_HEADERS, analog::analog_rows(&self.calc)),
            Tab::BitByte => Table::new(
                &bitbyte::RANGE_HEADERS,
                bitbyte::RANGES.iter().map(|r| r.map(String::from).to_vec()).collect(),
            ),
            Tab::Rtu => {
                let rows = self.sorted(tab, &self.rtu);
                let found = search::matching_rows(&rows, &self.search.read(cx).content);
                Table::new(&data::RTU_HEADERS, found.into_iter().map(|i| rows[i].clone()).collect())
            }
            Tab::Channels => {
                let rows = self.sorted(tab, &self.channels);
                let address = |r: &Vec<String>| data::channel_address(r).map(|(ip, port)| (ip.into(), port.into()));
                Table {
                    addresses: rows.iter().map(address).collect(),
                    ..Table::new(
                        &data::CHANNEL_HEADERS[..data::CHANNEL_SHOWN],
                        rows.iter().map(|r| r[..data::CHANNEL_SHOWN].to_vec()).collect(),
                    )
                }
            }
            Tab::Cables => {
                let (groups, rows) = data::cable_shown(&self.cables, self.sorts.get(&tab).copied(), &self.open_groups)
                    .into_iter()
                    .unzip();
                Table {
                    groups,
                    ..Table::new(&data::CABLE_HEADERS, rows)
                }
            }
        }
    }

    /// A click on header `col` of a sortable table: ascending, the same header again flips the direction.
    fn sort_by(&mut self, tab: Tab, col: usize, cx: &mut Context<Self>) {
        if !tab.sortable() {
            return;
        }
        let descending = self.sorts.get(&tab).is_some_and(|s| s.col == col && !s.descending);
        self.sorts.insert(tab, data::Sort { col, descending });
        // Rows move: a selected row index would now point elsewhere; the "Ir" marks are found again on the new order.
        self.selection = None;
        self.current_cable = None;
        if tab == Tab::Rtu && !self.found.is_empty() {
            self.find(cx);
        }
        cx.notify();
    }

    /// "Ir" (or Enter in the search field): every cell of the rows on screen that holds the text gets the theme's
    /// `found` text color, with no background.
    fn find(&mut self, cx: &mut Context<Self>) {
        self.selection = None;
        // shortcut: no scroll to the first mark; the filter already puts the matching rows at the top.
        self.found = search::matching_cells(&self.table(Tab::Rtu, cx).rows, &self.search.read(cx).content);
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
        {
            nmr5_rtu_bitbyte_rust::log(&format!("---- tema: {}: {e}", dir.display()));
        }
        self.close_menus(cx);
        cx.refresh_windows();
    }

    fn focused_input(&self, window: &Window, cx: &App) -> Option<Entity<TextInput>> {
        self.inputs().find(|e| e.read(cx).is_focused(window)).cloned()
    }

    /// A field reached by Tab shows its text selected, as in Qt: typing replaces it.
    fn select_focused(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some(input) = self.focused_input(window, cx) {
            input.update(cx, |i, cx| i.select_all_text(cx));
        }
    }

    /// Text of cell (row, col) of a table as copied, empty outside it.
    fn cell_text(&self, tab: Tab, row: usize, col: usize, cx: &App) -> String {
        let rows = self.table(tab, cx).rows;
        rows.get(row).and_then(|r| r.get(col)).cloned().unwrap_or_default()
    }

    /// Editar > Copiar (Ctrl+C outside a text field): the focused field's selection (or its whole text), else
    /// the selected cell, else the selected table, else the cells "Ir" marked (laid out by row, as the Python app).
    fn copy_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = if let Some(input) = self.focused_input(window, cx) {
            Some(input.read(cx).copy_text())
        } else if let Some(s) = self.selection.filter(|s| s.tab == self.tab) {
            // Only the tab on screen: a selection left on another tab is not shown, so it is not copied.
            Some(match s.row {
                None => self.table(s.tab, cx).tsv(),
                Some(r) => self.cell_text(s.tab, r, s.col, cx),
            })
        } else if self.tab == Tab::Rtu && !self.found.is_empty() {
            Some(data::cells_tsv(&self.table(Tab::Rtu, cx).rows, &self.found))
        } else {
            None
        };
        copy(text.unwrap_or_default(), cx);
    }

    fn copy_table(&mut self, cx: &mut Context<Self>) {
        copy(self.table(self.tab, cx).tsv(), cx);
    }

    /// Editar > Selecionar tudo: the focused field's text, else the table of the tab.
    fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = self.focused_input(window, cx) {
            input.update(cx, |i, cx| i.select_all_text(cx));
        } else {
            // The whole table replaces the "Ir" marks, as a click on a cell does.
            self.found.clear();
            self.selection = Some(Selection {
                tab: self.tab,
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
        if action != MenuAction::Themes {
            self.leave_menus(window, cx);
        }
        match action {
            // Configurações > Tema opens the list beside it; by keyboard, on its first theme.
            MenuAction::Themes => {
                if let Some(m) = &mut self.menu {
                    (m.themes, m.cursor) = (true, m.cursor.map(|_| 0));
                }
                cx.notify();
            }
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

    /// Closes the open menu, its Tema list and the right-click menu.
    fn close_menus(&mut self, cx: &mut Context<Self>) {
        (self.menu, self.context, self.menu_focus) = (None, None, None);
        cx.notify();
    }

    /// Closes the menus and gives the focus back to the field the keyboard took it from (Alt, F10), as Qt does: an
    /// entry then acts on that field (Editar > Copiar copies its text).
    fn leave_menus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.menu_focus.take();
        self.close_menus(cx);
        if let Some(focus) = focus {
            window.focus(&focus);
        }
    }

    /// Alt or F10: the first title of the bar highlighted, as the Qt menu bar; again, the bar is left.
    fn open_menu_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_some() {
            return self.leave_menus(window, cx);
        }
        self.context = None;
        self.menu = Some(Menu {
            popup: false,
            ..Menu::new(0)
        });
        // The arrows and Enter go to the menu, not to a text field.
        self.menu_focus = window.focused(cx);
        window.focus(&self.focus);
        cx.notify();
    }

    /// Up or Down: open the list of the highlighted title, or move along the open list (round).
    fn menu_step(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(m) = &mut self.menu else {
            return cx.propagate();
        };
        let n = m.len();
        m.popup = true;
        m.cursor = Some(match m.cursor {
            None if down => 0,
            None => n - 1,
            Some(c) => (c + if down { 1 } else { n - 1 }) % n,
        });
        cx.notify();
    }

    /// Left or Right: Tema opens or closes its list; otherwise the next menu of the bar, open if this one was.
    fn menu_side(&mut self, right: bool, cx: &mut Context<Self>) {
        let Some(m) = &mut self.menu else {
            return cx.propagate();
        };
        if right && m.popup && !m.themes && m.cursor.is_some() && m.cursor == m.themes_row() {
            (m.themes, m.cursor) = (true, Some(0));
        } else if !right && m.themes {
            (m.themes, m.cursor) = (false, m.themes_row());
        } else {
            let index = (m.index + if right { 1 } else { MENUS.len() - 1 }) % MENUS.len();
            *m = Menu {
                popup: m.popup,
                cursor: m.popup.then_some(0),
                ..Menu::new(index)
            };
        }
        cx.notify();
    }

    /// Esc: one level of menu closes (Tema, the list, the bar), or the right-click menu.
    fn close_level(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &mut self.menu {
            Some(m) if m.themes => {
                (m.themes, m.cursor) = (false, m.themes_row());
            }
            Some(m) if m.popup => (m.popup, m.cursor) = (false, None),
            None if self.context.is_none() => return cx.propagate(),
            _ => return self.leave_menus(window, cx),
        }
        cx.notify();
    }

    /// Enter or Space: run the entry the keyboard highlights (or open the highlighted title); without a menu, open
    /// or close the cable group of the current row, as the Python app.
    fn activate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.menu {
            Some(m) if !m.popup => self.menu_step(true, cx),
            Some(Menu {
                cursor: Some(c),
                themes: true,
                ..
            }) => {
                self.leave_menus(window, cx);
                self.set_theme(c, cx);
            }
            Some(Menu {
                cursor: Some(c), index, ..
            }) => self.run(MENUS[index].1[c].1, window, cx),
            Some(_) => {}
            None => {
                let row = self.current_cable.filter(|_| self.tab == Tab::Cables);
                let group = row.and_then(|r| *self.table(Tab::Cables, cx).groups.get(r)?);
                match group {
                    Some(g) if self.focused_input(window, cx).is_none() => self.toggle_group(g, cx),
                    _ => cx.propagate(),
                }
            }
        }
    }

    /// Opens or closes cable group `group` (a click on its row, or Enter and Space): the rows below it move, so the
    /// selected cell would point elsewhere.
    fn toggle_group(&mut self, group: usize, cx: &mut Context<Self>) {
        if !self.open_groups.remove(&group) {
            self.open_groups.insert(group);
        }
        self.selection = None;
        cx.notify();
    }

    fn open_context(&mut self, position: Point<Pixels>, items: Vec<CopyItem>, cx: &mut Context<Self>) {
        self.menu = None;
        self.context = Some((position, items));
        cx.notify();
    }

    /// Right click on a cell: the cell is selected and the menu copies it, its row or the table.
    fn cell_context(&mut self, tab: Tab, row: usize, col: usize, at: Point<Pixels>, cx: &mut Context<Self>) {
        let table = self.table(tab, cx);
        let Some(cells) = table.rows.get(row) else { return };
        let mut items = vec![
            (data::COPY_VALUE, cells.get(col).cloned().unwrap_or_default()),
            (data::COPY_ROW, data::tsv([cells.as_slice()])),
            (data::COPY_TABLE, table.tsv()),
        ];
        if let Some((ip, port)) = &table.addresses[row] {
            items.push((data::COPY_ADDRESS, format!("{ip}:{port}")));
        }
        self.open_context(at, items, cx);
    }

    fn header_context(&mut self, tab: Tab, at: Point<Pixels>, cx: &mut Context<Self>) {
        let table = self.table(tab, cx);
        let items = vec![
            (data::COPY_HEADER, data::tsv([table.headers.as_slice()])),
            (data::COPY_TABLE, table.tsv()),
        ];
        self.open_context(at, items, cx);
    }
    /// Converter button of direction `i` (bitbyte::DIRECTIONS); Enter in its field does the same.
    fn convert(&mut self, i: usize, cx: &mut Context<Self>) {
        let c = &mut self.converters[i];
        let (number, message) = match bitbyte::DIRECTIONS[i].1(&c.input.read(cx).content) {
            Some(value) => (value.to_string(), ""),
            None => (bitbyte::NO_VALUE.to_string(), bitbyte::INVALID_INPUT),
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
                this.open_context(e.position, vec![(data::COPY_VALUE, text)], cx);
            }),
        )
    }

    fn render_converter_line(&self, i: usize, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let c = &self.converters[i];
        let message = c.message;
        // Label, two fields, Converter (under 100 px), four 12 px gaps and the 12 px margin of the message.
        let message_w = (width - LABEL_W - 2. * RESULT_W - 100. - 5. * 12.).max(120.);
        // Owner 20/11: the message sits right of the result, after a comfortable gap, in a box of fixed height (two
        // lines of note text), so a message coming or going never moves the rest of the tab.
        div()
            .flex()
            .gap_3()
            .items_center()
            .child(
                div()
                    .w(px(LABEL_W))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(bitbyte::DIRECTIONS[i].0),
            )
            .child(self.copyable(&c.input, cx).w(px(RESULT_W)))
            .child(
                button(p(), ("convert", i).into(), bitbyte::CONVERT, true)
                    .on_click(cx.listener(move |this, _, _, cx| this.convert(i, cx))),
            )
            .child(
                self.copyable(&c.output, cx)
                    .w(px(RESULT_W))
                    .font_weight(FontWeight::BOLD),
            )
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

    fn render_bitbyte(&self, width: f32, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [d, div_mod] = bitbyte::RANGE_NOTE;
        // Owner 19/11: the ranges sit halfway between the converter and the reference, which is at the bottom: the two
        // blocks above it take equal parts of the free height.
        let block = || div().flex().flex_col().flex_grow().gap_2();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .max_h(px(MAX_TAB_H))
            .gap_2()
            .child(
                block()
                    .child(section(bitbyte::TITLE))
                    .child(self.render_converter_line(0, width, cx))
                    .child(self.render_converter_line(1, width, cx)),
            )
            .child(
                block()
                    .child(section(bitbyte::RANGE_TITLE))
                    .child(self.table_view(Tab::BitByte, false, width, window, cx))
                    // Owner 20/11: legend in the note size, about 5 tabs between its two parts.
                    .child(legend(math(d, NOTE_PX), 5., div_mod)),
            )
            .child(section(bitbyte::REFERENCE_TITLE))
            .child(note_line(bitbyte::SCOPE_LINE, bitbyte::EXCEPTIONS))
    }

    /// Show the computed texts; the field being typed already holds its own text.
    fn sync_fields(&mut self, cx: &mut Context<Self>) {
        for (f, entity) in FIELDS.iter().zip(self.fields.clone()) {
            let want = self.calc.text(*f).to_string();
            if entity.read(cx).content.as_ref() != want {
                entity.update(cx, |input, cx| input.set_text(&want, cx));
            }
        }
        // The rows of the calculator table changed ("Atual" came, went or moved): a selected row index would now point
        // to another point.
        if self.selection.is_some_and(|s| s.tab == Tab::Analog && s.row.is_some()) {
            self.selection = None;
        }
        cx.notify();
    }

    fn labeled(&self, f: Field, width: f32, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w(px(width))
            .child(
                eng_tip(div().id(f.label()), f.label())
                    .text_color(rgb(p().muted))
                    .whitespace_nowrap()
                    .child(f.label()),
            )
            .child(self.copyable(&self.fields[f as usize], cx))
    }

    /// An option button of the calculator, filled while chosen; a click applies `set` and shows the result.
    fn option(
        &self,
        label: &'static str,
        chosen: bool,
        set: impl Fn(&mut Calc) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        button(p(), ElementId::Name(format!("o-{label}").into()), label, chosen).on_click(cx.listener(
            move |this, _, _, cx| {
                set(&mut this.calc);
                this.sync_fields(cx);
            },
        ))
    }

    fn render_analog(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = &self.calc;
        let transducers = [Transducer::Ma0To20, Transducer::Ma4To20]
            .map(|t| self.option(t.label(), c.transducer == t, move |calc| calc.set_transducer(t), cx));
        let polarities = [Polarity::Unipolar, Polarity::Bipolar]
            .map(|p| self.option(p.label(), c.polarity == p, move |calc| calc.set_polarity(p), cx));
        let status_color = if c.status == Status::InScale { p().ok } else { p().bad };
        let status = c.status.text();
        // All equally wide: FIELD_W, or the longest label where the system font is wider (Linux, FreeBSD).
        let field_w = FIELDS
            .iter()
            .map(|f| text_width(window, f.label(), FONT_PX).ceil())
            .fold(FIELD_W, f32::max);
        let fields = |list: [Field; 4], cx: &mut Context<Self>| {
            div()
                .flex()
                .gap_3()
                .children(list.map(|f| self.labeled(f, field_w, cx)))
        };
        // Owner 19/11: narrower fields, and a small chart beside them that follows the calculation.
        let left = 4. * field_w + 3. * 12.;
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
                        button(p(), "open-chart".into(), "Gráfico", false)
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
                                .child(chart::body(&self.calc, chart_w, SMALL_CHART_H, None, window))
                                .children(chart::caption_line(&self.calc, chart_w, window)),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(section("Tabela"))
                    .child(self.table_view(Tab::Analog, false, width, window, cx))
                    .child(legend(ANALOG_NOTE[0], 2., ANALOG_NOTE[1])),
            )
    }

    /// The table of `tab`, `width` px wide, whose cells can be selected (click) and copied (right click, Editar
    /// menu). Scrolling tables fill the height left; the others take their rows' height.
    fn table_view(&self, tab: Tab, scroll: bool, width: f32, window: &Window, cx: &mut Context<Self>) -> gpui::Div {
        let Table {
            headers,
            rows,
            groups,
            addresses,
        } = self.table(tab, cx);
        let colors = p();
        let id = tab.label();
        // Hover text of the IEC 104 channel rows.
        let tips: Vec<Option<String>> = addresses
            .iter()
            .map(|a| a.as_ref().map(|(ip, port)| data::channel_tip((ip, port))))
            .collect();
        // Open/close mark on the pair number of a Laranja/Violeta group (owner: "expandir em cima do numero").
        let shown: data::Rows = rows
            .iter()
            .zip(&groups)
            .zip(&tips)
            .map(|((row, group), tip)| {
                let mut row = row.clone();
                if let Some(i) = group {
                    let mark = if self.open_groups.contains(i) {
                        data::CABLE_GROUP_OPEN
                    } else {
                        data::CABLE_GROUP_CLOSED
                    };
                    row[data::CABLE_PAIR] = format!("{mark} {}", row[data::CABLE_PAIR]);
                }
                // "*" on the IEC 104 UTRs, explained by the note under the table (screen only, not copied).
                if tip.is_some() {
                    row[0].push(data::NOTE_MARK);
                }
                row
            })
            .collect();
        let header_refs: Vec<&str> = headers.iter().map(String::as_str).collect();
        // Widths of the texts as shown (with the marks).
        let mut widths = layout::column_widths(&header_refs, shown.iter());
        // Owner 19/11: the calculator table follows the converter's ranges table (label left, values centered); the
        // UTR, channel and cable tables are centered throughout.
        match tab {
            Tab::Analog => widths.iter_mut().skip(1).for_each(|w| w.1 = data::Align::Center),
            Tab::Rtu | Tab::Channels | Tab::Cables => widths.iter_mut().for_each(|w| w.1 = data::Align::Center),
            Tab::BitByte => {}
        }
        // Inside the table border (1 px each side).
        let fitted = layout::fit_widths(&widths.iter().map(|w| w.0).collect::<Vec<_>>(), width - 2.);
        widths.iter_mut().zip(fitted).for_each(|(w, f)| w.0 = f);
        // The "=" of every equation at one place: the left sides right aligned in the width of the widest.
        let equation_left = (tab == Tab::BitByte).then(|| {
            rows.iter()
                .filter_map(|r| r[bitbyte::EQUATION].split_once(" = "))
                .map(|(left, _)| text_width(window, left, RANGES_PX))
                .fold(0., f32::max)
        });
        // Owner 20/11: in a color column the squares line up vertically; square and name form one block as wide as the
        // longest name of the column, left aligned inside and centered in the cell.
        let color_block = |c: usize| {
            (tab == Tab::Cables && data::CABLE_COLOR_COLUMNS.contains(&c)).then(|| {
                let names = rows
                    .iter()
                    .map(|r| &r[c])
                    .filter(|name| data::color_swatch(name).is_some());
                SWATCH + 8. + names.map(|name| text_width(window, name, FONT_PX)).fold(0., f32::max)
            })
        };
        let all = self.selection.is_some_and(|s| s.tab == tab && s.row.is_none());
        let row_count = shown.len();
        let body = shown.into_iter().enumerate().map(|(n, cells)| {
            let picked = self
                .selection
                .and_then(|s| (s.tab == tab && s.row == Some(n)).then_some(s.col));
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
                    let content = match (equation_left.filter(|_| c == bitbyte::EQUATION), color_block(c)) {
                        (Some(w), _) => Content::Equation(w),
                        (_, Some(w)) => Content::Color(w),
                        _ => Content::Plain,
                    };
                    let found = tab == Tab::Rtu && self.found.contains(&(n, c));
                    cell(text, *col, content)
                        // Owner 20/11: the calculator row ("Atual"), label and values, in bold.
                        .when(tab == Tab::Analog && cells[0].starts_with(CURRENT_ROW), |d| {
                            d.font_weight(FontWeight::BOLD)
                        })
                        .when(found, |d| d.text_color(rgb(colors.found)))
                        .when(picked == Some(c), |d| {
                            d.bg(rgb(colors.selected)).text_color(rgb(colors.selected_text))
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                                this.select_cell(tab, n, c, window, cx);
                                // A double click copies the cell, as the Python app.
                                if e.click_count >= 2 {
                                    copy(this.cell_text(tab, n, c, cx), cx);
                                }
                            }),
                        )
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                                this.select_cell(tab, n, c, window, cx);
                                this.cell_context(tab, n, c, e.position, cx);
                            }),
                        )
                }));
            match (groups[n], &tips[n]) {
                (Some(i), _) => {
                    let open = self.open_groups.contains(&i);
                    row.tooltip(tip(data::CABLE_GROUP_TIPS[usize::from(open)]))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                            // A double click (it also copies the cell) toggles once, not open and closed again.
                            if e.click_count() == 1 {
                                this.toggle_group(i, cx);
                            }
                        }))
                }
                (None, Some(text)) => row.tooltip(tip(text.clone())),
                (None, None) => row,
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
                let label = match self.sorts.get(&tab) {
                    Some(s) if s.col == i => format!("{text} {}", if s.descending { "\u{25be}" } else { "\u{25b4}" }),
                    _ => text.clone(),
                };
                let c = cell(&label, *col, Content::Plain).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| this.sort_by(tab, i, cx)),
                );
                eng_tip(c.id(("eng-head", i)), text).into_any_element()
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| this.header_context(tab, e.position, cx)),
            );
        let table = div()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(colors.line))
            .bg(rgb(colors.table))
            .when(tab == Tab::BitByte, |d| d.text_size(px(RANGES_PX)))
            .child(header);
        if scroll {
            table.flex_1().min_h_0().child(
                div()
                    .id(("scroll", tab as usize))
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

    fn select_cell(&mut self, tab: Tab, row: usize, col: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.found.clear();
        self.selection = Some(Selection {
            tab,
            row: Some(row),
            col,
        });
        if tab == Tab::Cables {
            self.current_cable = Some(row);
        }
        // Out of any text field, so Ctrl+C copies the cell.
        window.focus(&self.focus);
        cx.notify();
    }

    fn render_plain(
        &self,
        tab: Tab,
        title: Option<&'static str>,
        notes: &[&'static str],
        width: f32,
        window: &Window,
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
            .when(tab == Tab::Rtu, |d| d.child(self.search_row(cx)))
            .child(self.table_view(tab, true, width, window, cx))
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
                button(p(), "search-go".into(), "Ir", false)
                    .w(px(42.))
                    .flex()
                    .justify_center()
                    .on_click(cx.listener(|this, _, _, cx| this.find(cx))),
            )
    }
}
/// Width of a calculator field; height of the small chart beside the Escala and Valor fields (about their height).
const FIELD_W: f32 = 140.;
/// Converter line: width of its label and of each of its two fields.
const LABEL_W: f32 = 150.;
const RESULT_W: f32 = 170.;
const SMALL_CHART_H: f32 = 210.;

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
            .font_family(FONT)
            .text_size(px(FONT_PX))
            .child(self.0.clone())
    }
}

/// Font of every window and the text size the layout is measured in.
pub const FONT: &str = "Segoe UI";
pub const FONT_PX: f32 = 14.;

/// Root of a secondary window (Sobre, Gráfico, display warning): 20 px around, the dialog color and the app font.
pub fn dialog_root() -> gpui::Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .p_5()
        .bg(rgb(p().dialog))
        .text_color(rgb(p().text))
        .font_family(FONT)
        .text_size(px(FONT_PX))
}

/// One legend line under a table, in the note size: `left`, `tabs` tabs of space, `right`.
fn legend(left: impl IntoElement, tabs: f32, right: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .text_size(px(NOTE_PX))
        .child(left)
        .child(div().w(px(tabs * TAB_W)))
        .child(right)
}

/// "Unidades de Engenharia" over every label or header holding "ENG".
fn eng_tip<E: StatefulInteractiveElement>(element: E, text: &str) -> E {
    if text.contains("ENG") {
        element.tooltip(tip(ENG_TIP))
    } else {
        element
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

/// A button in `colors` (the theme on screen, `p()`; the guide keeps the light ones): filled with the primary color
/// when `primary` (Converter, a chosen option, OK).
pub fn button(colors: &theme::Palette, id: ElementId, label: &'static str, primary: bool) -> Stateful<gpui::Div> {
    let hover = colors.hover;
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_sm()
        .border_1()
        .border_color(rgb(if primary { colors.primary } else { colors.button_border }))
        .bg(rgb(if primary { colors.primary } else { colors.button }))
        .text_color(rgb(if primary { colors.on_primary } else { colors.text }))
        .when(!primary, |d| d.hover(move |s| s.bg(rgb(hover))))
        .cursor_pointer()
        .child(label)
}

/// `text` in the link color of the theme, opening `url` in the browser.
pub fn link(text: &'static str, url: &'static str) -> Stateful<gpui::Div> {
    div()
        .id(url)
        .text_color(rgb(p().accent))
        .underline()
        .cursor_pointer()
        .child(text)
        .on_click(move |_, _, cx| cx.open_url(url))
}

/// `text` to the clipboard; an empty field or cell leaves there what was copied before.
fn copy(text: String, cx: &App) {
    if !text.is_empty() {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }
}

/// Width of `text` in the app font at `size` px, measured as GPUI draws it.
fn text_width(window: &Window, text: &str, size: f32) -> f32 {
    font_width(window, text, size, gpui::font(FONT))
}

/// The same in another `font` (the app one in bold).
fn font_width(window: &Window, text: &str, size: f32, font: gpui::Font) -> f32 {
    let run = TextRun {
        len: text.len(),
        font,
        color: rgb(0).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.to_string().into(), px(size), &[run], None);
    f32::from(line.width)
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = p();
        let (hover, selected) = (colors.hover, colors.selected);
        // Each menu of the bar 80 px wide, or what a longer name needs with 12 px on each side (as the Python app).
        let titles: Vec<f32> = MENUS
            .iter()
            .map(|m| (text_width(window, m.0, FONT_PX) + 24.).max(80.))
            .collect();
        let menu_left = |i: usize| 8. + titles[..i].iter().sum::<f32>();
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
                    .w(px(titles[i]))
                    .px_3()
                    .py_1()
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .when(self.menu.is_some_and(|m| m.index == i), |d| d.bg(rgb(selected)))
                    .hover(move |s| s.bg(rgb(hover)))
                    .child(*title)
                    // A press on the bar leaves the focus in the field (GPUI would give it to the window, as to any
                    // focusable parent): the menu gives it back, and Editar > Copiar copies that field.
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let open = !this.menu.is_some_and(|m| m.index == i && m.popup);
                        let back = this.menu_focus.take().or_else(|| window.focused(cx));
                        this.close_menus(cx);
                        if open {
                            // The open menu takes the keys (arrows, Enter, Space), as a Qt menu; the field gets the
                            // focus back when it closes.
                            (this.menu, this.menu_focus) = (Some(Menu::new(i)), back);
                            window.focus(&this.focus);
                        } else if let Some(focus) = back {
                            window.focus(&focus);
                        }
                    }))
            }));
        let panel = || {
            div()
                .py_1()
                .bg(rgb(colors.menu))
                .border_1()
                .border_color(rgb(colors.line))
                .shadow_md()
                .occlude()
        };
        // One row of a menu (bar menus, Tema, right click): padding, hand pointer and the hover color, which also
        // marks the row the keyboard is on.
        let menu_row = |id: ElementId, keyboard: bool| {
            div()
                .id(id)
                .px_3()
                .py_1()
                .cursor_pointer()
                .when(keyboard, |d| d.bg(rgb(hover)))
                .hover(move |s| s.bg(rgb(hover)))
        };
        // A line above the entry (owner 26/11): before "Gráfico da escala" and "Copiar IP e porta", as the Python app.
        let separated = |row: Stateful<gpui::Div>| row.border_t_1().border_color(rgb(colors.line));
        let dropdown = self.menu.filter(|m| m.popup).map(|m| {
            panel()
                .absolute()
                .top(px(MENU_BAR_HEIGHT))
                .left(px(menu_left(m.index)))
                .w(px(DROPDOWN_W))
                .children(MENUS[m.index].1.iter().enumerate().map(|(r, &(label, action))| {
                    let label = match action {
                        MenuAction::Tab(t) => TABS[t].1,
                        _ => label,
                    };
                    menu_row(label.into(), !m.themes && m.cursor == Some(r))
                        .when(action == MenuAction::Chart, separated)
                        .flex()
                        .when(action == MenuAction::Themes && m.themes, |d| d.bg(rgb(selected)))
                        .child(div().flex_1().child(label))
                        .child(div().text_color(rgb(colors.muted)).child(shortcut(action)))
                        // Configurações > Tema opens under the mouse, as a menu of the Python app.
                        .when(action == MenuAction::Themes, |d| {
                            d.on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                if let Some(m) = this.menu.as_mut().filter(|_| *hovered) {
                                    (m.themes, m.cursor) = (true, None);
                                    cx.notify();
                                }
                            }))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| this.run(action, window, cx)))
                }))
        });
        // The themes, beside Configurações > Tema; the one on screen checked.
        let themes = self.menu.filter(|m| m.popup && m.themes).map(|m| {
            panel()
                .absolute()
                .top(px(MENU_BAR_HEIGHT))
                .left(px(menu_left(m.index) + DROPDOWN_W - 4.))
                .w(px(160.))
                .children(theme::THEMES.iter().enumerate().map(|(t, (key, name, _))| {
                    menu_row((*key).into(), m.cursor == Some(t))
                        .flex()
                        .child(
                            div()
                                .w(px(20.))
                                .child(if t == theme::current() { "\u{2713}" } else { "" }),
                        )
                        .child(*name)
                        .on_click(cx.listener(move |this, _, _, cx| this.set_theme(t, cx)))
                }))
        });
        // At the mouse, moved inside the window near its right and bottom edges.
        let context = self.context.as_ref().map(|(at, items)| {
            deferred(
                anchored()
                    .position(*at)
                    .snap_to_window_with_margin(px(4.))
                    .child(
                        panel()
                            .w(px(200.))
                            .children(items.iter().enumerate().map(|(n, (label, text))| {
                                let text = text.clone();
                                menu_row(("context", n).into(), false)
                                    .when(*label == data::COPY_ADDRESS, separated)
                                    .child(*label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        copy(text.clone(), cx);
                                        this.close_menus(cx);
                                    }))
                            })),
                    ),
            )
        });
        // Any click outside an open menu list closes it (and does nothing else); a title highlighted alone (Alt, F10)
        // goes with any click, which still acts (the root's capture listener).
        let backdrop = (self.menu.is_some_and(|m| m.popup) || self.context.is_some()).then(|| {
            let close = |this: &mut MainView, _: &MouseDownEvent, window: &mut Window, cx: &mut Context<MainView>| {
                this.leave_menus(window, cx);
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
                Tab::Analog => d.child(tab_scroll("analog-scroll", self.render_analog(window, cx)).into_any_element()),
                Tab::BitByte => {
                    d.child(tab_scroll("bitbyte-scroll", self.render_bitbyte(width, window, cx)).into_any_element())
                }
                Tab::Rtu => d.child(
                    self.render_plain(Tab::Rtu, None, &[], width, window, cx)
                        .into_any_element(),
                ),
                Tab::Channels => d.child(
                    self.render_plain(Tab::Channels, None, &data::CHANNEL_NOTES, width, window, cx)
                        .into_any_element(),
                ),
                Tab::Cables => d.child(
                    self.render_plain(Tab::Cables, Some(data::CABLE_TITLE), &[], width, window, cx)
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
            .on_action(cx.listener(|this, Run(action): &Run, window, cx| this.run(*action, window, cx)))
            .on_action(cx.listener(|this, _: &OpenMenuBar, window, cx| this.open_menu_bar(window, cx)))
            // GPUI sends "alt" on the release of any Alt held alone at the end; only a real Alt alone opens the bar.
            .on_action(cx.listener(|this, _: &AltAlone, window, cx| {
                this.modifiers = Modifiers::none();
                if std::mem::take(&mut this.alt_alone) {
                    this.open_menu_bar(window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_modifiers_changed(cx.listener(|this, e: &ModifiersChangedEvent, _, _| {
                this.alt_alone = alt_alone(this.alt_alone, this.modifiers, e.modifiers);
                this.modifiers = e.modifiers;
            }))
            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                this.alt_alone = false;
                if this.menu.is_some_and(|m| !m.popup) {
                    this.leave_menus(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MenuUp, _, cx| this.menu_step(false, cx)))
            .on_action(cx.listener(|this, _: &MenuDown, _, cx| this.menu_step(true, cx)))
            .on_action(cx.listener(|this, _: &MenuLeft, _, cx| this.menu_side(false, cx)))
            .on_action(cx.listener(|this, _: &MenuRight, _, cx| this.menu_side(true, cx)))
            .on_action(cx.listener(|this, _: &Activate, window, cx| this.activate(window, cx)))
            .on_action(cx.listener(|this, _: &CloseMenus, window, cx| this.close_level(window, cx)))
            .on_action(cx.listener(|this, _: &FocusNext, window, cx| {
                window.focus_next();
                this.select_focused(window, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusPrev, window, cx| {
                window.focus_prev();
                this.select_focused(window, cx);
            }))
            .bg(rgb(colors.bg))
            .text_color(rgb(colors.text))
            .font_family(FONT)
            .text_size(px(FONT_PX))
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
/// The content of a tab without a scrolling table: it scrolls when the window is lower than it (a small screen).
fn tab_scroll(id: &'static str, content: impl IntoElement) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(content)
}

/// Width of the content of a tab: the window less the 16 px padding on each side, up to MAX_W.
fn content_width(window: &Window) -> f32 {
    f32::from(window.viewport_size().width).min(MAX_W) - 2. * 16.
}

/// What a table cell draws besides its text.
#[derive(Clone, Copy, PartialEq)]
enum Content {
    Plain,
    /// An equation of the ranges table (see `equation`), its left side right aligned in the given width.
    Equation(f32),
    /// A cable color name after a small square of that color, in a block of the given width (same in the whole
    /// column, so the squares line up).
    Color(f32),
}

/// Side of the color square of the cable table.
const SWATCH: f32 = 10.;

fn cell(text: &str, (w, align): layout::Col, content: Content) -> gpui::Div {
    // Values never wrap; the widths come from fit_widths.
    let cell = div().w(px(w)).flex_none().px_3().py_1().whitespace_nowrap();
    let cell = match (content, data::color_swatch(text)) {
        (Content::Equation(left), _) => cell.child(equation(text, left)),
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

/// A rule typeset as an equation: every "=" in the column at the same place (the left sides right aligned in
/// `left_w`, the widest of them) and the variable d in italics, as in a math text.
fn equation(rule: &str, left_w: f32) -> gpui::Div {
    let Some((left, right)) = rule.split_once(" = ") else {
        return div().child(rule.to_string());
    };
    div()
        .flex()
        .child(div().w(px(left_w)).flex_none().text_right().child(left.to_string()))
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

/// Value after `name` on the command line (capture scripts: "--tab 4", "--theme dracula", "--eng 50"), or None.
fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

/// Whether `name` is on the command line (capture scripts: "--chart", "--about").
fn flag(name: &str) -> bool {
    std::env::args().any(|a| a == name)
}

/// Bounds of a new window of `w` x `h`: centered on the main screen and inside it (layout::window_rect).
fn window_bounds(w: f32, h: f32, cx: &App) -> WindowBounds {
    let Some(screen) = cx.primary_display().map(|d| d.bounds()) else {
        // Wayland names no main screen; the compositor places the window.
        return WindowBounds::centered(size(px(w), px(h)), cx);
    };
    let screen = [screen.origin.x, screen.origin.y, screen.size.width, screen.size.height].map(f32::from);
    let [x, y, w, h] = layout::window_rect(screen, w, h);
    WindowBounds::Windowed(Bounds::new(gpui::point(px(x), px(y)), size(px(w), px(h))))
}

/// Options of a window other than the main one: centered, `w` x `h`, titled "<name> - NMR5 RTU BitByte";
/// `fixed`: neither resized nor minimized; `app_id`: grouped with the main window, as each one was.
pub fn window_options(name: &str, w: f32, h: f32, fixed: bool, app_id: bool, cx: &mut App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(window_bounds(w, h, cx)),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(nmr5_rtu_bitbyte_rust::sub_window_title(name).into()),
            ..Default::default()
        }),
        is_resizable: !fixed,
        is_minimizable: !fixed,
        app_id: app_id.then(|| nmr5_rtu_bitbyte_rust::APP_ID.into()),
        ..Default::default()
    }
}

/// The window `existing`, brought to the front, while it is still open.
pub fn reuse<V: 'static>(existing: Option<WindowHandle<V>>, cx: &mut App) -> Option<WindowHandle<V>> {
    existing.filter(|handle| handle.update(cx, |_, window, _| window.activate_window()).is_ok())
}

/// A secondary window that does not open is not critical (owner rule: the app closes only on a critical event): it
/// goes to the log and the app goes on.
pub fn opened<V, E: std::fmt::Display>(name: &str, result: Result<WindowHandle<V>, E>) -> Option<WindowHandle<V>> {
    result
        .map_err(|e| nmr5_rtu_bitbyte_rust::log(&format!("---- janela {name}: {e}")))
        .ok()
}

/// Panics also go to the log file (time, thread, message, location, backtrace); then the default hook runs.
fn install_panic_log() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // shortcut: Unix seconds (UTC) instead of a calendar date, std has no date formatting.
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        nmr5_rtu_bitbyte_rust::log(&format!(
            "---- unix {time}, versao {}, thread {}\n{info}\n{}",
            nmr5_rtu_bitbyte_rust::APP_VERSION,
            std::thread::current().name().unwrap_or("?"),
            std::backtrace::Backtrace::force_capture()
        ));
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
            let demo = flag("--display-warning").then(|| display::decide(hidden_display, false, &os_release));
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
                nmr5_rtu_bitbyte_rust::log(&format!("---- aviso\n{}", w.text()));
            }
            warning
        }
        Choice::Fail(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}

/// FreeBSD keeps the fontconfig file under /usr/local/etc and the font search of GPUI (fontdb) reads only /etc/fonts:
/// without this no font is found and the app closes when it opens.
#[cfg(target_os = "freebsd")]
fn set_font_config() {
    const FILE: &str = "/usr/local/etc/fonts/fonts.conf";
    const VAR: &str = "FONTCONFIG_FILE";
    if std::env::var_os(VAR).is_none() && std::path::Path::new(FILE).exists() {
        // SAFETY: first thing in main, before gpui or any other thread starts.
        unsafe { std::env::set_var(VAR, FILE) };
    }
}

fn main() {
    #[cfg(target_os = "freebsd")]
    set_font_config();
    install_panic_log();
    // The theme of the last run; "--theme KEY" (capture scripts) shows another one for this run only.
    theme::set(theme::settings_dir().map_or(theme::DEFAULT, |dir| theme::load(&dir)));
    if let Some(index) = arg("--theme").and_then(|key| theme::index_of(&key)) {
        theme::set(index);
    }
    #[cfg(target_os = "linux")]
    let display_warning = choose_display();
    Application::new().run(move |cx: &mut App| {
        input::bind_keys(cx);
        bind_keys(cx);
        let options = WindowOptions {
            window_bounds: Some(window_bounds(1060., 760., cx)),
            titlebar: Some(TitlebarOptions {
                title: Some(nmr5_rtu_bitbyte_rust::window_title().into()),
                ..Default::default()
            }),
            // Linux: matches the .desktop file of the .deb (menu icon and window grouping).
            app_id: Some(nmr5_rtu_bitbyte_rust::APP_ID.into()),
            ..Default::default()
        };
        let main = cx
            .open_window(options, |window, cx| {
                let view = cx.new(|cx| MainView::new(window, cx));
                // Keys (Ctrl+C, Ctrl+1...) work from the start, before any click.
                window.focus(&view.read(cx).focus.clone());
                view
            })
            .expect("open the main window");
        // Capture scripts, no clicking: "--chart" / "--guide" / "--about" open Exibir > Grafico / Ajuda > Guia NMR5 /
        // Ajuda > Sobre; "--menu N" opens menu N (0-4) of the bar.
        main.update(cx, |view, _, cx| {
            // "--bitbyt N" / "--pntno N" fill the BITBYTE → PNTNO / PNTNO → BITBYTE field and convert (no typing).
            for (i, name) in ["--bitbyt", "--pntno"].into_iter().enumerate() {
                if let Some(text) = arg(name) {
                    view.converters[i]
                        .input
                        .update(cx, |input, cx| input.set_text(&text, cx));
                    view.convert(i, cx);
                }
            }
            // "--eng X" types X in Valor de engenharia (the current value off the 5 points, for captures).
            if let Some(text) = arg("--eng") {
                view.calc.edit(Field::Eng, &text);
                view.sync_fields(cx);
            }
            // "--search TEXT" types TEXT in the search of Localização das UTRs and presses Ir.
            if let Some(text) = arg("--search") {
                view.search.update(cx, |input, cx| input.set_text(&text, cx));
                view.find(cx);
            }
            // "--sort 6" / "--sort 6,6": header 6 of the tab's table clicked once / twice (ascending / descending).
            if let Some(cols) = arg("--sort") {
                let tab = view.tab;
                let count = view.table(tab, cx).headers.len();
                for col in cols.split(',').filter_map(|c| c.parse().ok()).filter(|&c| c < count) {
                    view.sort_by(tab, col, cx);
                }
            }
            // "--menu 3 --themes": Configurações with Tema open.
            view.menu = arg("--menu")
                .and_then(|m| m.parse().ok())
                .filter(|&m| m < MENUS.len())
                .map(|m| Menu {
                    themes: flag("--themes"),
                    ..Menu::new(m)
                });
            if flag("--chart") {
                view.open_chart(cx);
            }
            if flag("--guide") {
                view.open_guide(cx);
            }
            if flag("--about") {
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
    use super::alt_alone;
    use gpui::Modifiers;

    /// Whether Alt counts as alone when the modifiers go through `states` and then back to none.
    fn opens(states: &[Modifiers]) -> bool {
        let (mut alone, mut before) = (false, Modifiers::none());
        for &now in states {
            (alone, before) = (alt_alone(alone, before, now), now);
        }
        alone
    }

    #[test]
    fn only_an_alt_pressed_and_released_alone_opens_the_menu_bar() {
        let alt = Modifiers::alt();
        let shift = Modifiers::shift();
        let ctrl = Modifiers::control();
        let alt_shift = Modifiers { shift: true, ..alt };
        let alt_ctrl = Modifiers { control: true, ..alt };
        assert!(opens(&[alt]));
        // Alt+Shift (keyboard layout), either key released first, or Shift pressed first.
        assert!(!opens(&[alt, alt_shift, alt]));
        assert!(!opens(&[alt, alt_shift, shift]));
        assert!(!opens(&[shift, alt_shift, alt]));
        // AltGr is Ctrl+Alt; Ctrl+Alt released in any order.
        assert!(!opens(&[ctrl, alt_ctrl, alt]));
        assert!(!opens(&[alt, alt_ctrl, alt]));
        // A second Alt alone after one that did not count.
        assert!(opens(&[alt, alt_shift, alt, Modifiers::none(), alt]));
    }
}
