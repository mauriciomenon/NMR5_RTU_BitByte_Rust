//! Scale chart, like "Grafico 1" of the spreadsheet: SCADA engineering value against INT16 (and mA), with the
//! 5 table points and the current value. It follows the calculator live, small beside the calculator fields and
//! large in its own window (Grafico button, Exibir > Grafico), where the red point can be dragged along the line.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, ContentMask, Context, Entity, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder,
    Pixels, Window, WindowBounds, WindowHandle, WindowOptions, canvas, div, fill, point, prelude::*, px, rgb, size,
};
use nmr5_rtu_bitbyte_rust::analog::{self, Calc, Field, Polarity};

use crate::{MainView, p};

/// Plot size in the chart window.
pub const W: f32 = 760.;
pub const H: f32 = 400.;
const LEFT: f32 = 90.;
const RIGHT: f32 = 30.;
const TOP: f32 = 34.;
const BOTTOM: f32 = 60.;
/// Least distance between two axis labels (14 px text): closer ones are left out, the ends always stay.
const Y_LABEL_GAP: f32 = 16.;
const X_LABEL_GAP: f32 = 48.;
/// The red point is caught by a press within this many pixels of it (a visual tool: no surgical precision).
const GRAB: f32 = 14.;

#[derive(Clone, Copy)]
struct Plot {
    w: f32,
    h: f32,
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
}

impl Plot {
    fn x(&self, raw: f64) -> f32 {
        LEFT + ((raw - self.xmin) / (self.xmax - self.xmin)) as f32 * (self.w - LEFT - RIGHT)
    }
    fn y(&self, eng: f64) -> f32 {
        TOP + ((self.ymax - eng) / (self.ymax - self.ymin)) as f32 * (self.h - TOP - BOTTOM)
    }
    /// INT16 under the horizontal position `x` of the plot.
    fn raw(&self, x: f32) -> f64 {
        self.xmin + ((x - LEFT) / (self.w - LEFT - RIGHT)) as f64 * (self.xmax - self.xmin)
    }
}

/// What a chart of the calculator draws; None when the scale is invalid.
struct Geometry {
    plot: Plot,
    /// INT16 range of the transducer (0..32767 unipolar, -32768..32767 bipolar).
    range: (f64, f64),
    line: [(f64, f64); 2],
    /// (INT16, SCADA eng, mA) of the 5 table points.
    points: Vec<(f64, f64, f64)>,
    /// (INT16, SCADA eng) of the calculator value.
    current: Option<(f64, f64)>,
}

fn geometry(calc: &Calc, w: f32, h: f32) -> Option<Geometry> {
    let (Ok((_, _, bias, scale)), Some(rows)) = (calc.range(), calc.table()) else {
        return None;
    };
    let range = match calc.polarity {
        Polarity::Unipolar => (0.0, analog::RAW_MAX as f64),
        Polarity::Bipolar => (analog::RAW_MIN as f64, analog::RAW_MAX as f64),
    };
    let current = analog::parse_int16(calc.text(Field::Int16))
        .ok()
        .map(|raw| (raw as f64, analog::eng_from_int16(bias, scale, raw)));
    // A negative INT16 while unipolar (out of scale) widens the axis, so the point stays inside the plot.
    let (xmin, xmax) = (current.map_or(range.0, |c| c.0.min(range.0)), range.1);
    let line = [xmin, xmax].map(|x| (x, analog::eng_from_int16(bias, scale, x as i64)));
    let points: Vec<(f64, f64, f64)> = rows
        .iter()
        .filter_map(|r| Some((r.int16? as f64, r.scada_eng?, r.ma)))
        .collect();
    let ys = line
        .iter()
        .map(|p| p.1)
        .chain(points.iter().map(|p| p.1))
        .chain(current.map(|c| c.1));
    let (lo, hi) = ys.fold((f64::MAX, f64::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let pad = (hi - lo).abs().max(1e-9) * 0.06;
    let plot = Plot {
        w,
        h,
        xmin,
        xmax,
        ymin: lo - pad,
        ymax: hi + pad,
    };
    Some(Geometry {
        plot,
        range,
        line,
        points,
        current,
    })
}

/// Line under the small chart: "BIAS: b   SCALE: s   (INT16, Valor de ENG)" of the calculator, three spaces apart, in
/// the number format of the calculator fields; without the point when its INT16 is invalid. None when the scale is
/// invalid (the chart says so).
pub fn caption(calc: &Calc) -> Option<String> {
    let (_, _, bias, scale) = calc.range().ok()?;
    let mut text = format!("BIAS: {}   SCALE: {}", analog::fmt_num(bias), analog::fmt_num(scale));
    // The pair is the calculator's own INT16 and Valor de ENG (owner 20/11: 0, not the SCADA -0.00152593).
    let eng = analog::parse_finite_float(calc.text(Field::Eng), "");
    if let (Ok(raw), Ok(eng)) = (analog::parse_int16(calc.text(Field::Int16)), eng) {
        text += &format!("   ({raw}, {})", analog::fmt_num(eng));
    }
    Some(text)
}

/// The caption right under a chart `w` px wide, bold, centered on the plot (not on the axis labels).
pub fn caption_line(calc: &Calc, w: f32) -> Option<gpui::Div> {
    caption(calc).map(|text| {
        div()
            .w(px(w))
            // Owner 20/11: close to the mA row; the 11 px axis rows leave about 25 px of BOTTOM empty.
            .mt(px(-18.))
            .pl(px(LEFT))
            .pr(px(RIGHT))
            .text_center()
            .text_size(px(crate::NOTE_PX))
            .font_weight(FontWeight::BOLD)
            .child(text)
    })
}

/// Which labels at positions `pos` (pixels along one axis) stay: none closer than `gap` to another. The last one
/// always stays, the first too unless it is the only one near the last; intermediate ones go first.
fn spaced(pos: &[f32], gap: f32) -> Vec<bool> {
    let mut order: Vec<usize> = (0..pos.len()).collect();
    order.sort_by(|&a, &b| pos[a].total_cmp(&pos[b]));
    let mut keep = vec![false; pos.len()];
    let Some(&last) = order.last() else {
        return keep;
    };
    let mut prev: Option<f32> = None;
    for &i in &order {
        let clear = prev.is_none_or(|p| pos[i] - p >= gap) && (i == last || pos[last] - pos[i] >= gap);
        if clear || i == last {
            keep[i] = true;
            prev = Some(pos[i]);
        }
    }
    keep
}

pub struct ChartView {
    main: Entity<MainView>,
    /// What the window draws: the calculator of the main window, copied on each change.
    calc: Calc,
    /// Window bounds of the plot area, written when it paints (the drag needs them).
    area: Rc<Cell<Option<Bounds<Pixels>>>>,
    dragging: bool,
}

const TITLE: &str = "Pontos Analógicos: BIAS, SCALE e Valores de Engenharia";
/// Space between the groups of a line ("Faixa", min/máx, BIAS/SCALE), one tab.
const GROUP_GAP: f32 = 32.;

/// Opens the chart window, or brings the open one to the front.
pub fn open(
    main: Entity<MainView>,
    existing: Option<WindowHandle<ChartView>>,
    cx: &mut App,
) -> WindowHandle<ChartView> {
    if let Some(handle) = existing
        && handle.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return handle;
    }
    let bounds = Bounds::centered(None, size(px(W + 40.), px(H + 190.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(nmr5_rtu_bitbyte_rust::sub_window_title("Gráfico da escala").into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    cx.open_window(options, |_, cx| {
        cx.new(|cx| {
            cx.observe(&main, |this: &mut ChartView, main, cx| {
                this.calc = main.read(cx).calc.clone();
                cx.notify();
            })
            .detach();
            let calc = main.read(cx).calc.clone();
            ChartView {
                main,
                calc,
                area: Rc::default(),
                dragging: false,
            }
        })
    })
    .expect("open the chart window")
}

impl ChartView {
    /// A press near the red point starts a drag.
    fn press(&mut self, e: &MouseDownEvent) {
        let (Some(area), Some(g)) = (self.area.get(), geometry(&self.calc, W, H)) else {
            return;
        };
        if let Some((x, y)) = g.current {
            let dx = f32::from(e.position.x - area.origin.x) - g.plot.x(x);
            let dy = f32::from(e.position.y - area.origin.y) - g.plot.y(y);
            self.dragging = dx.abs() <= GRAB && dy.abs() <= GRAB;
        }
    }

    /// While dragging, the INT16 under the mouse (count by count, inside the transducer range) goes to the
    /// calculator, as if typed: text fields, table and both charts follow.
    fn drag(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.dragging {
            return;
        }
        if e.pressed_button != Some(MouseButton::Left) {
            self.dragging = false;
            return;
        }
        let (Some(area), Some(g)) = (self.area.get(), geometry(&self.calc, W, H)) else {
            return;
        };
        let raw = g
            .plot
            .raw(f32::from(e.position.x - area.origin.x))
            .round()
            .clamp(g.range.0, g.range.1) as i64;
        if g.current.is_some_and(|c| c.0 as i64 == raw) {
            return;
        }
        self.main.update(cx, |main, cx| {
            main.calc.edit(Field::Int16, &raw.to_string());
            main.sync_fields(cx);
        });
        self.calc = self.main.read(cx).calc.clone();
        cx.notify();
    }
}

fn label(x: f32, y: f32, w: f32, text: String) -> gpui::Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .text_center()
        .child(text)
}

/// "label value": label in bold; a calculated value (`calculated`) in the error color of the theme and bold.
fn pair(label: &str, value: String, calculated: bool) -> gpui::Div {
    div()
        .flex()
        .gap_1()
        .child(div().font_weight(FontWeight::BOLD).child(label.to_string()))
        .child(
            div()
                .when(calculated, |d| {
                    d.text_color(rgb(p().error)).font_weight(FontWeight::BOLD)
                })
                .child(value),
        )
}

/// One centered line of groups (owner 20/11), one tab apart; the items of a group a few spaces apart.
fn groups(list: Vec<Vec<gpui::Div>>) -> gpui::Div {
    div()
        .flex()
        .justify_center()
        .items_center()
        .gap(px(GROUP_GAP))
        .children(list.into_iter().map(|items| div().flex().gap_3().children(items)))
}

impl Render for ChartView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(p().dialog))
            .text_color(rgb(p().text))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, _| this.press(e)),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| this.drag(e, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.dragging = false))
            .child(
                div()
                    .text_center()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .child(TITLE),
            )
            .child(body(&self.calc, W, H, Some(self.area.clone())))
    }
}

/// Plot of w x h pixels. With `area` (the chart window), also the range and calculated value lines below the plot,
/// and the plot bounds written to `area` for the drag; without it (beside the calculator fields), the plot only.
pub fn body(calc: &Calc, w: f32, h: f32, area: Option<Rc<Cell<Option<Bounds<Pixels>>>>>) -> gpui::Div {
    let root = div().flex().flex_col().gap_2();
    let (Ok((min, max, bias, scale)), Some(rows), Some(g)) = (calc.range(), calc.table(), geometry(calc, w, h)) else {
        return root.child("Escala inválida.");
    };
    let Geometry {
        plot,
        line,
        points,
        current,
        ..
    } = g;
    let full = area.is_some();

    let painted_points = points.clone();
    let c = *p();
    let chart = canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            if let Some(cell) = &area {
                cell.set(Some(bounds));
            }
            // Nothing is drawn outside the plot area (over the fields beside the small chart).
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
                // Three line patterns (owner 19/11): solid and light for the plot frame and the table points,
                // dashed for zero, fine red dots for the current value.
                let stroke =
                    |width: f32, dash: &[f32], from: (f32, f32), to: (f32, f32), color: u32, w: &mut Window| {
                        let mut b = PathBuilder::stroke(px(width));
                        if !dash.is_empty() {
                            b = b.dash_array(&dash.iter().map(|&d| px(d)).collect::<Vec<_>>());
                        }
                        b.move_to(at(from.0, from.1));
                        b.line_to(at(to.0, to.1));
                        if let Ok(path) = b.build() {
                            w.paint_path(path, rgb(color));
                        }
                    };
                const SOLID: &[f32] = &[];
                let (x0, x1, y0, y1) = (LEFT, plot.w - RIGHT, TOP, plot.h - BOTTOM);
                for &(x, y, _) in &painted_points {
                    stroke(1., SOLID, (plot.x(x), y0), (plot.x(x), y1), c.grid, window);
                    stroke(1., SOLID, (x0, plot.y(y)), (x1, plot.y(y)), c.grid, window);
                }
                stroke(1., SOLID, (x0, y0), (x1, y0), c.line, window);
                stroke(1., SOLID, (x1, y0), (x1, y1), c.line, window);
                if plot.ymin < 0.0 && plot.ymax > 0.0 {
                    stroke(1., &[4., 3.], (x0, plot.y(0.0)), (x1, plot.y(0.0)), c.muted, window);
                }
                if plot.xmin < 0.0 {
                    stroke(1., &[4., 3.], (plot.x(0.0), y0), (plot.x(0.0), y1), c.muted, window);
                }
                // From each axis to the current value, so both readings show.
                if let Some((x, y)) = current {
                    stroke(
                        1.,
                        &[1.5, 2.5],
                        (plot.x(x), y1),
                        (plot.x(x), plot.y(y)),
                        c.error,
                        window,
                    );
                    stroke(
                        1.,
                        &[1.5, 2.5],
                        (x0, plot.y(y)),
                        (plot.x(x), plot.y(y)),
                        c.error,
                        window,
                    );
                }
                stroke(1.5, SOLID, (x0, y1), (x1, y1), c.text, window);
                stroke(1.5, SOLID, (x0, y0), (x0, y1), c.text, window);
                let [(ax, ay), (bx, by)] = line;
                stroke(
                    2.5,
                    SOLID,
                    (plot.x(ax), plot.y(ay)),
                    (plot.x(bx), plot.y(by)),
                    c.primary,
                    window,
                );
                let square = |x: f32, y: f32, half: f32, color: u32, w: &mut Window| {
                    w.paint_quad(fill(
                        Bounds::new(at(x - half, y - half), size(px(2. * half), px(2. * half))),
                        rgb(color),
                    ));
                };
                for &(x, y, _) in &painted_points {
                    square(plot.x(x), plot.y(y), 4.5, c.point, window);
                }
                // Last, so on a table point the current value covers it (larger, in front).
                if let Some((x, y)) = current {
                    square(plot.x(x), plot.y(y), 6., c.error, window);
                }
            });
        },
    )
    .size_full();

    // Labels: start of the line (INT16 0 = BIAS when unipolar) and the 5 points with their table eng values; labels
    // too close to another are left out (owner 20/11: no overlapping numbers on the axes).
    let xmin = plot.xmin;
    let start_ma = calc.scaling().map_or(0.0, |s| s.ma_from_int16(xmin as i64));
    let start = (xmin, line[0].1, start_ma, line[0].1);
    // Bipolar: the first table point is already at -32768, so no extra start label over it.
    let start = (rows.iter().all(|r| r.int16 != Some(xmin as i64))).then_some(start);
    let labeled: Vec<(f64, f64, f64, f64)> = start
        .into_iter()
        .chain(
            rows.iter()
                .filter_map(|r| Some((r.int16? as f64, r.scada_eng?, r.ma, r.eng))),
        )
        .collect();
    // Owner 20/11: smaller axis numbers in the small chart.
    let axis_px: f32 = if full { 14. } else { 11. };
    let char_w = axis_px * 0.6;
    let row_gap = axis_px + 4.;
    let keep_x = spaced(
        &labeled.iter().map(|l| plot.x(l.0)).collect::<Vec<_>>(),
        X_LABEL_GAP * axis_px / 14.,
    );
    let keep_y = spaced(
        &labeled.iter().map(|l| plot.y(l.1)).collect::<Vec<_>>(),
        Y_LABEL_GAP * axis_px / 14.,
    );
    // "INT16" and "mA" end just left of the first tick label (half its estimated width and a 12 px gap), so they
    // never reach far into the fields beside the small chart nor overlap a long first number (-32768).
    let first_w = labeled
        .first()
        .map_or(0, |l| (format!("{}", l.0 as i64).len()).max(analog::fmt4(l.2).len())) as f32
        * char_w;
    let names_right = (LEFT - first_w / 2. - 12.).max(0.);
    // Vertical axis title (owner 20/11: "Valor no SCADA"); INT16 and mA rows left of the first tick label.
    let mut plot_area = div()
        .relative()
        .w(px(w))
        .h(px(h))
        .flex_none()
        .child(chart)
        .child(
            div()
                .absolute()
                .left(px(LEFT))
                .top(px(6.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Valor no SCADA"),
        )
        .child(
            label(0., h - BOTTOM + 6., names_right, "INT16".into())
                .text_right()
                .text_size(px(axis_px)),
        )
        .child(
            label(0., h - BOTTOM + 6. + row_gap, names_right, "mA".into())
                .text_right()
                .text_size(px(axis_px))
                .text_color(rgb(c.muted)),
        );
    for (i, &(x, y, ma, eng)) in labeled.iter().enumerate() {
        if keep_x[i] {
            plot_area = plot_area
                .child(
                    label(plot.x(x) - 50., h - BOTTOM + 6., 100., format!("{}", x as i64))
                        .text_size(px(axis_px))
                        .text_color(rgb(c.text)),
                )
                .child(
                    label(plot.x(x) - 50., h - BOTTOM + 6. + row_gap, 100., analog::fmt4(ma))
                        .text_size(px(axis_px))
                        .text_color(rgb(c.muted)),
                );
        }
        if keep_y[i] {
            plot_area = plot_area.child(
                label(0., plot.y(y) - axis_px * 0.65, LEFT - 8., analog::fmt4(eng))
                    .text_right()
                    .text_size(px(axis_px)),
            );
        }
    }
    if !full {
        return root.child(plot_area);
    }
    // Owner 20/11: three groups (range, min/máx, BIAS/SCALE), one tab apart, first line under the plot; the same
    // layout for the calculated value.
    let summary = groups(vec![
        vec![pair(
            "Faixa:",
            format!("{} {}", calc.transducer.label(), calc.polarity.label()),
            false,
        )],
        vec![
            pair("mín:", analog::fmt4(min), false),
            pair("máx:", analog::fmt4(max), false),
        ],
        vec![
            pair("BIAS:", analog::fmt4(bias), false),
            pair("SCALE:", analog::fmt4(scale), false),
        ],
    ]);
    let now = match current {
        Some((x, y)) => groups(vec![
            vec![
                div().font_weight(FontWeight::BOLD).child("Valor Calculado:"),
                pair("INT16:", (x as i64).to_string(), true),
            ],
            vec![pair("HEX16:", analog::hex16(x as i64), true)],
            vec![pair("SCADA:", analog::fmt4(y), true)],
        ]),
        None => div().text_center().child("INT16 inválido."),
    };
    root.child(plot_area).child(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .border_t_1()
            .border_color(rgb(c.line))
            .pt_2()
            .child(summary)
            .child(now),
    )
}

#[cfg(test)]
mod tests {
    use super::{caption, spaced};
    use nmr5_rtu_bitbyte_rust::analog::{Calc, Field};

    #[test]
    fn caption_of_the_small_chart() {
        // Default calculator: 4-20 mA, 0..100, ENG 0 (INT16 6553).
        let mut calc = Calc::default();
        assert_eq!(caption(&calc).as_deref(), Some("BIAS: -25   SCALE: 100   (6553, 0)"));
        calc.edit(Field::Int16, "abc");
        assert_eq!(caption(&calc).as_deref(), Some("BIAS: -25   SCALE: 100"));
    }

    #[test]
    fn axis_labels_never_overlap_and_keep_the_ends() {
        assert_eq!(spaced(&[0., 10., 30., 100.], 16.), [true, false, true, true]);
        // Unsorted input, last two too close: the intermediate one goes, the end stays.
        assert_eq!(spaced(&[100., 0., 90., 50.], 16.), [true, true, false, true]);
        assert_eq!(spaced(&[5.], 16.), [true]);
        assert!(spaced(&[], 16.).is_empty());
    }
}
