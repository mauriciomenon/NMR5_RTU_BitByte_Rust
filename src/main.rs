// No console window behind the GUI in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod chart;
mod guide_window;
mod input;
#[cfg(target_os = "linux")]
mod notice;

use gpui::{
    App, Application, Bounds, Context, Entity, FontWeight, SharedString, Stateful, TitlebarOptions, Window,
    WindowBounds, WindowHandle, WindowOptions, div, prelude::*, px, rgb, size,
};
use input::TextInput;
use nmr5_rtu_bitbyte_rust::analog::{self, Calc, FIELDS, Field, Polarity, Transducer};
use nmr5_rtu_bitbyte_rust::{bitbyte, data};
use std::collections::HashSet;

const TEXT: u32 = 0x1f2a32;
const MUTED: u32 = 0x5b6773;
const BORDER: u32 = 0xc5ccd5;
const ACCENT: u32 = 0x2563eb;
const ERROR: u32 = 0xb91c1c;
const WARN: u32 = 0x92400e;
/// Hover text of every "ENG" (engineering units) label.
const ENG_TIP: &str = "Unidades de Engenharia";
const BACKGROUND: u32 = 0xf2f3f7;

#[derive(Clone, Copy)]
enum MenuAction {
    Chart,
    Guide,
    About,
}

// GPUI on Windows draws no native menu bar (set_menus only stores the menus), so the app draws its own.
const MENUS: [(&str, &[(&str, MenuAction)]); 2] = [
    ("Exibir", &[("Grafico da escala", MenuAction::Chart)]),
    (
        "Ajuda",
        &[("Guia NMR5", MenuAction::Guide), ("Sobre", MenuAction::About)],
    ),
];
const MENU_WIDTH: f32 = 72.;

fn field_label(f: Field) -> &'static str {
    match f {
        Field::Min => "Valor ENG minimo",
        Field::Max => "Valor ENG maximo",
        Field::Bias => "BIAS",
        Field::Scale => "SCALE",
        Field::Eng => "Valor de engenharia",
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
    (Tab::Analog, "Calculadora analogica"),
    (Tab::BitByte, bitbyte::TAB),
    (Tab::Rtu, "Localizacao das UTRs"),
    (Tab::Channels, "Canais e protocolos"),
    (Tab::Cables, "Cabos"),
];

struct MainView {
    tab: Tab,
    calc: Calc,
    fields: Vec<(Field, Entity<TextInput>)>,
    point_input: Entity<TextInput>,
    /// (label, number, title, message) of the last BITBYT/PNTNO conversion.
    point_result: (String, String, &'static str, &'static str),
    rtu: data::Rows,
    channels: data::Rows,
    cables: data::Rows,
    /// Indexes of the Laranja/Violeta cable rows shown open (9 conductors).
    open_groups: HashSet<usize>,
    open_menu: Option<usize>,
    chart_window: Option<WindowHandle<chart::ChartView>>,
    about_window: Option<WindowHandle<about::AboutView>>,
    guide_window: Option<WindowHandle<guide_window::GuideView>>,
}

impl MainView {
    fn new(cx: &mut Context<Self>) -> Self {
        let point_input = cx.new(|cx| TextInput::new("", cx));
        cx.subscribe(&point_input, |this: &mut MainView, _, _: &input::Submitted, cx| {
            this.convert_point(true, cx)
        })
        .detach();
        let calc = Calc::default();
        let fields = FIELDS
            .iter()
            .map(|&f| {
                let entity = cx.new(|cx| TextInput::new(calc.text(f), cx));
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
        MainView {
            tab,
            calc,
            fields,
            point_input,
            point_result: empty_point_result(),
            rtu: data::rtu_rows(),
            channels: data::channel_rows(),
            cables: data::cable_rows(),
            open_groups: HashSet::new(),
            open_menu: None,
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

    fn render_cables(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut shown: Vec<(Option<usize>, Vec<String>)> = Vec::new();
        for (i, row) in self.cables.iter().enumerate() {
            if data::is_cable_group(row) {
                shown.push((Some(i), row.clone()));
                if self.open_groups.contains(&i) {
                    shown.extend(data::cable_group_rows(&self.cables, row).into_iter().map(|r| (None, r)));
                }
            } else {
                shown.push((None, row.clone()));
            }
        }
        let widths = column_widths(&data::CABLE_HEADERS, shown.iter().map(|(_, r)| r));
        let rows = shown.into_iter().enumerate().map(|(n, (group, cells))| match group {
            Some(i) => {
                let open = self.open_groups.contains(&i);
                let mark = if open { "- " } else { "+ " };
                let mut cells = cells;
                cells[0] = format!("{mark}{}", cells[0]);
                table_row(&cells, &widths, false)
                    .id(("cable", n))
                    .tooltip(tip(if open {
                        "Fechar o grupo"
                    } else {
                        "Abrir os 9 condutores do grupo"
                    }))
                    .font_weight(FontWeight::BOLD)
                    .bg(rgb(0xeef2f8))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.open_groups.remove(&i) {
                            this.open_groups.insert(i);
                        }
                        cx.notify();
                    }))
            }
            None => table_row(&cells, &widths, false).id(("cable", n)),
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(section(data::CABLE_TITLE))
            .child(scroll_table("cables", &data::CABLE_HEADERS, &widths, rows))
    }

    /// Button 1 (and Enter): typed number is a BITBYT, shows its PNTNO. Button 2: the inverse.
    fn convert_point(&mut self, to_pntno: bool, cx: &mut Context<Self>) {
        let text = self.point_input.read(cx).content.to_string();
        let (value, message, title) = if to_pntno {
            bitbyte::bitbyte_from_ptno_result(&text)
        } else {
            bitbyte::ptno_from_bitbyte_result(&text)
        };
        let number = if value < 0 {
            bitbyte::NO_NUMBER.into()
        } else {
            value.to_string()
        };
        self.point_result = (bitbyte::result_label(&text, to_pntno, value), number, title, message);
        cx.notify();
    }

    fn clear_point(&mut self, cx: &mut Context<Self>) {
        self.point_input.update(cx, |input, cx| input.set_text("", cx));
        self.point_result = empty_point_result();
        cx.notify();
    }

    fn render_bitbyte(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, number, title, message) = &self.point_result;
        let convert = |id: &'static str, label: &'static str, tooltip: &'static str, to_pntno: bool| {
            segment(id.into(), label, true)
                .tooltip(tip(tooltip))
                .on_click(cx.listener(move |this, _, _, cx| this.convert_point(to_pntno, cx)))
        };
        let muted = |text: &'static str| div().text_color(rgb(MUTED)).child(text);
        let rows: Vec<Vec<String>> = bitbyte::RANGES.iter().map(|r| r.map(String::from).to_vec()).collect();
        let widths = column_widths(&bitbyte::RANGE_HEADERS, rows.iter());
        let header = bitbyte::RANGE_HEADERS.map(String::from);
        let help = div()
            .id("scope-help")
            .size(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(rgb(MUTED))
            .font_weight(FontWeight::BOLD)
            .child("?")
            .tooltip(tip(bitbyte::SCOPE_TIP));
        let message_color = match *title {
            "Erro" => ERROR,
            "Aviso" => WARN,
            _ => MUTED,
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section(bitbyte::TITLE))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .text_color(rgb(MUTED))
                    .child(bitbyte::SCOPE_LINE)
                    .child(help),
            )
            .child(muted(bitbyte::FIELD_LABEL).mt_1())
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(div().w(px(300.)).child(self.point_input.clone()))
                    .child(convert("to-pntno", bitbyte::TO_PNTNO, bitbyte::TO_PNTNO_TIP, true))
                    .child(convert("to-bitbyt", bitbyte::TO_BITBYT, bitbyte::TO_BITBYT_TIP, false))
                    .child(
                        segment("clear-point".into(), bitbyte::CLEAR, false)
                            .on_click(cx.listener(|this, _, _, cx| this.clear_point(cx))),
                    ),
            )
            .child(div().mt_1().text_color(rgb(MUTED)).child(label.clone()))
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child(number.clone()),
            )
            .when(!message.is_empty(), |d| {
                d.child(
                    div()
                        .text_color(rgb(message_color))
                        .child(format!("{title}: {message}")),
                )
            })
            .child(section(bitbyte::RANGE_TITLE))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(0xffffff))
                    .child(table_row(&header, &widths, true))
                    .children(rows.iter().map(|row| table_row(row, &widths, false))),
            )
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

    fn labeled(&self, f: Field) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w(px(190.))
            .child(
                div()
                    .id(field_label(f))
                    .text_color(rgb(MUTED))
                    .when(field_label(f).contains("ENG"), |d| d.tooltip(tip(ENG_TIP)))
                    .child(field_label(f)),
            )
            .child(self.input(f))
    }

    fn render_analog(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
        let status_color = if c.status.is_empty() { MUTED } else { ERROR };
        let status = if c.status.is_empty() {
            "Valores dentro da escala".to_string()
        } else {
            c.status.clone()
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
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
                    // Right edge of the row, aligned with the table below.
                    .child(div().flex_1())
                    .child(
                        segment("open-chart".into(), "Grafico", false)
                            .on_click(cx.listener(|this, _, _, cx| this.open_chart(cx))),
                    ),
            )
            .child(section("Escala (UTR → SCADA)"))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .children([Field::Min, Field::Max, Field::Bias, Field::Scale].map(|f| self.labeled(f))),
            )
            .child(section("Valor"))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .children([Field::Eng, Field::Ma, Field::Int16, Field::Hex16].map(|f| self.labeled(f))),
            )
            .child(div().text_color(rgb(status_color)).child(status))
            .child(section("Tabela de 5 pontos"))
            .child(render_table(c))
    }
}

fn empty_point_result() -> (String, String, &'static str, &'static str) {
    (bitbyte::RESULT.into(), bitbyte::NO_NUMBER.into(), "", "")
}

/// Hover text of a button or of the "?" (GPUI shows it after a short delay).
struct Tip(&'static str);

impl Render for Tip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(560.))
            .px_2()
            .py_1()
            .bg(rgb(0xffffff))
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_sm()
            .shadow_md()
            .text_color(rgb(TEXT))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(self.0)
    }
}

fn tip(text: &'static str) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView {
    move |_, cx| cx.new(|_| Tip(text)).into()
}

fn section(title: &'static str) -> impl IntoElement {
    div()
        .mt_1()
        .font_weight(FontWeight::BOLD)
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(title)
}

fn segment(id: SharedString, label: &'static str, active: bool) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_sm()
        .border_1()
        .border_color(rgb(if active { ACCENT } else { BORDER }))
        .bg(rgb(if active { ACCENT } else { 0xffffff }))
        .text_color(rgb(if active { 0xffffff } else { TEXT }))
        .cursor_pointer()
        .child(label)
}

fn render_table(c: &Calc) -> impl IntoElement {
    const HEADERS: [&str; 5] = [
        "Valor de engenharia",
        "Corrente (mA)",
        "INT16",
        "HEX16",
        "SCADA (INT16 → ENG)",
    ];
    let rows: Vec<Vec<String>> = c
        .table()
        .unwrap_or_default()
        .into_iter()
        .map(|r| {
            vec![
                analog::fmt_num(r.eng),
                analog::fmt_num(r.ma),
                r.int16.map_or("--".into(), |v| v.to_string()),
                r.int16.map_or("--".into(), analog::hex16),
                r.scada_eng.map_or("--".into(), analog::fmt_num),
            ]
        })
        .collect();
    let widths = column_widths(&HEADERS, rows.iter());
    div()
        .flex()
        .flex_col()
        .flex_1()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(0xffffff))
        .child(table_row(&HEADERS.map(String::from), &widths, true))
        .children(rows.iter().map(|r| table_row(r, &widths, false)))
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // GPUI on Windows draws no native menu bar, so the menu is drawn here.
        let menu_bar = div()
            .flex()
            .px_2()
            .bg(rgb(0xffffff))
            .border_b_1()
            .border_color(rgb(BORDER))
            .children(MENUS.iter().enumerate().map(|(i, (title, _))| {
                div()
                    .id(*title)
                    .w(px(MENU_WIDTH))
                    .px_3()
                    .py_1()
                    .cursor_pointer()
                    .when(self.open_menu == Some(i), |d| d.bg(rgb(0xdbe4f0)))
                    .hover(|s| s.bg(rgb(0xe8edf3)))
                    .child(*title)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_menu = if this.open_menu == Some(i) { None } else { Some(i) };
                        cx.notify();
                    }))
            }));
        let dropdown = self.open_menu.map(|i| {
            div()
                .absolute()
                .top(px(29.))
                .left(px(8. + i as f32 * MENU_WIDTH))
                .w(px(190.))
                .py_1()
                .bg(rgb(0xffffff))
                .border_1()
                .border_color(rgb(BORDER))
                .shadow_md()
                .children(MENUS[i].1.iter().map(|&(label, action)| {
                    div()
                        .id(label)
                        .px_3()
                        .py_1()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(0xe8edf3)))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_menu = None;
                            cx.notify();
                            match action {
                                MenuAction::Chart => this.open_chart(cx),
                                MenuAction::Guide => this.open_guide(cx),
                                MenuAction::About => this.open_about(cx),
                            }
                        }))
                }))
        });
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_3()
            .p_4()
            .child(
                div()
                    .flex()
                    .gap_1()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .children(TABS.map(|(tab, label)| {
                        let active = self.tab == tab;
                        div()
                            .id(label)
                            .px_3()
                            .py_1()
                            .cursor_pointer()
                            .border_b_2()
                            .border_color(rgb(if active { ACCENT } else { 0xf2f3f7 }))
                            .when(active, |d| d.font_weight(FontWeight::BOLD))
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.tab = tab;
                                cx.notify();
                            }))
                    })),
            )
            .map(|d| match self.tab {
                Tab::Analog => d.child(self.render_analog(cx).into_any_element()),
                Tab::BitByte => d.child(self.render_bitbyte(cx).into_any_element()),
                Tab::Rtu => d.child(plain_table("rtu", &data::RTU_HEADERS, &self.rtu, data::RTU_NOTE)),
                Tab::Channels => d.child(plain_table(
                    "channels",
                    &data::CHANNEL_HEADERS,
                    &self.channels,
                    data::CHANNEL_NOTE,
                )),
                Tab::Cables => d.child(self.render_cables(cx).into_any_element()),
            });
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(menu_bar)
            .child(content)
            // Last child, so it paints over the content.
            .children(dropdown)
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
        .map(|(c, k)| (c as f32 * 8. + 20., k.align()))
        .collect()
}

fn table_row(cells: &[String], widths: &[Col], header: bool) -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .border_b_1()
        .border_color(rgb(BORDER))
        .when(header, |d| d.font_weight(FontWeight::BOLD).bg(rgb(0xe8edf3)))
        .children(cells.iter().zip(widths).enumerate().map(|(i, (text, (w, align)))| {
            // Starts at the (generous) content width and shares the extra width of the window; in a narrow window
            // the columns give back that slack instead of pushing the last one out. Values never wrap.
            let cell = div()
                .flex_basis(px(*w))
                .flex_grow()
                .min_w_0()
                .px_2()
                .py_1()
                .whitespace_nowrap();
            // The header follows its column (REGRA_VISUAL.md).
            let cell = match align {
                data::Align::Left => cell,
                data::Align::Center => cell.text_center(),
                data::Align::Right => cell.text_right(),
            };
            if header && text.contains("ENG") {
                cell.id(("eng-head", i))
                    .tooltip(tip(ENG_TIP))
                    .child(text.clone())
                    .into_any_element()
            } else {
                cell.child(text.clone()).into_any_element()
            }
        }))
}

fn scroll_table(
    id: &'static str,
    headers: &[&str],
    widths: &[Col],
    rows: impl Iterator<Item = impl IntoElement>,
) -> impl IntoElement {
    let header: Vec<String> = headers.iter().map(|h| h.to_string()).collect();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(0xffffff))
        .child(table_row(&header, widths, true))
        .child(
            div()
                .id(id)
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows),
        )
}

fn plain_table(id: &'static str, headers: &[&str], rows: &data::Rows, note: &'static str) -> gpui::AnyElement {
    let widths = column_widths(headers, rows.iter());
    let body = rows.iter().map(|r| table_row(r, &widths, false));
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(scroll_table(id, headers, &widths, body))
        .child(div().text_color(rgb(MUTED)).child(note))
        .into_any_element()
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
    #[cfg(target_os = "linux")]
    let display_warning = choose_display();
    Application::new().run(move |cx: &mut App| {
        input::bind_keys(cx);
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
            .open_window(options, |_, cx| cx.new(MainView::new))
            .expect("open the main window");
        // "--chart" / "--guide" / "--about" open Exibir > Grafico / Ajuda > Guia NMR5 / Ajuda > Sobre at start (capture scripts, no clicking).
        let args: Vec<String> = std::env::args().collect();
        // "--bitbyt N" / "--pntno N" fill the converter field and press button 1 / 2 (capture scripts, no typing).
        let point = args
            .iter()
            .position(|a| a == "--bitbyt" || a == "--pntno")
            .and_then(|i| Some((args[i] == "--bitbyt", args.get(i + 1)?.clone())));
        main.update(cx, |view, _, cx| {
            if let Some((to_pntno, text)) = point {
                view.point_input.update(cx, |input, cx| input.set_text(&text, cx));
                view.convert_point(to_pntno, cx);
            }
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
