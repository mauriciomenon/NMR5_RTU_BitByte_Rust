// No console window behind the GUI in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod input;

use gpui::{
    App, Application, Bounds, Context, Entity, FontWeight, SharedString, Stateful, TitlebarOptions, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use input::TextInput;
use nmr5_rtu_bitbyte_rust::analog::{self, Calc, FIELDS, Field, Polarity, Transducer};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const TEXT: u32 = 0x1f2a32;
const MUTED: u32 = 0x5b6773;
const BORDER: u32 = 0xc5ccd5;
const ACCENT: u32 = 0x2563eb;
const ERROR: u32 = 0xb91c1c;

fn window_title() -> String {
    format!("NMR5 RTU BitByte {VERSION} - Rust + GPUI")
}

fn field_label(f: Field) -> &'static str {
    match f {
        Field::Min => "Valor eng. minimo",
        Field::Max => "Valor eng. maximo",
        Field::Bias => "BIAS",
        Field::Scale => "SCALE",
        Field::Eng => "Valor de engenharia",
        Field::Ma => "Corrente (mA)",
        Field::Int16 => "INT16",
        Field::Hex16 => "HEX16",
    }
}

struct MainView {
    calc: Calc,
    fields: Vec<(Field, Entity<TextInput>)>,
}

impl MainView {
    fn new(cx: &mut Context<Self>) -> Self {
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
        MainView { calc, fields }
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
            .child(div().text_color(rgb(MUTED)).child(field_label(f)))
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
                    .child(div().flex().gap_2().items_center().child("Transdutor").children(transducers))
                    .child(div().flex().gap_2().items_center().child("Faixa").children(polarities)),
            )
            .child(section("Escala (UTR -> SCADA)"))
            .child(div().flex().gap_3().children([Field::Min, Field::Max, Field::Bias, Field::Scale].map(|f| self.labeled(f))))
            .child(section("Valor (qualquer campo recalcula os outros)"))
            .child(div().flex().gap_3().children([Field::Eng, Field::Ma, Field::Int16, Field::Hex16].map(|f| self.labeled(f))))
            .child(div().text_color(rgb(status_color)).child(status))
            .child(section("Tabela de 5 pontos"))
            .child(render_table(c))
            .child(
                div()
                    .text_color(rgb(MUTED))
                    .child("SCADA NMR5: eng = BIAS + (SCALE - BIAS) * INT16 / 32767; SCALE = valor no INT16 32767."),
            )
            .child(div().text_color(rgb(MUTED)).child(
                "4-20 mA: BIAS = (5*min - max)/4, SCALE = max.  0-20 mA: BIAS = min, SCALE = max.  Bipolar: -20..+20 mA.",
            ))
    }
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
    const WIDTHS: [f32; 5] = [170., 140., 110., 110., 190.];
    let row = |cells: [String; 5], header: bool| {
        div()
            .flex()
            .border_b_1()
            .border_color(rgb(BORDER))
            .when(header, |d| d.font_weight(FontWeight::BOLD).bg(rgb(0xe8edf3)))
            .children(
                cells
                    .into_iter()
                    .zip(WIDTHS)
                    .map(|(text, w)| div().w(px(w)).px_2().py_1().child(text)),
            )
    };
    let header = [
        "Valor de engenharia",
        "Corrente (mA)",
        "INT16",
        "HEX16",
        "SCADA (INT16 -> eng)",
    ]
    .map(String::from);
    let rows = c.table().unwrap_or_default().into_iter().map(move |r| {
        row(
            [
                analog::fmt_num(r.eng),
                analog::fmt_num(r.ma),
                r.int16.map_or("--".into(), |v| v.to_string()),
                r.int16.map_or("--".into(), analog::hex16),
                r.scada_eng.map_or("--".into(), analog::fmt_num),
            ],
            false,
        )
    });
    div()
        .flex()
        .flex_col()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(0xffffff))
        .child(row(header, true))
        .children(rows)
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0xf2f3f7))
            .text_color(rgb(TEXT))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(self.render_analog(cx))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        input::bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(940.), px(700.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(window_title().into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(MainView::new))
            .expect("open the main window");
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
