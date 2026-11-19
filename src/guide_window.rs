//! Ajuda > Guia NMR5: own window (not modal, single instance) drawing the blocks of guia.json natively.

use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Context, FontWeight, HighlightStyle, Image, ImageFormat, StyledText, Window, WindowBounds,
    WindowHandle, WindowOptions, div, img, prelude::*, px, rgb, size,
};
use nmr5_rtu_bitbyte_rust::guide::{self, hex_color};
use serde_json::Value;

/// Widest text column (maximized window); narrower windows use their whole width.
const MAX_COLUMN: f32 = 1100.;

pub struct GuideView {
    doc: Value,
    figures: Vec<(&'static str, Arc<Image>)>,
    /// Width of the text column in the last render: figures shrink to it instead of passing the right edge.
    column: f32,
}

/// Ajuda > Guia no navegador: the web copy of the guide (selectable text), written to the temp folder.
pub fn open_in_browser(cx: &mut App) {
    let dir = std::env::temp_dir().join("nmr5-rtu-bitbyte-guia");
    match guide::write_web(&dir) {
        Ok(page) => cx.open_url(&guide::file_url(&page)),
        // Rare (temp folder not writable): the native guide still works, so only the log records it.
        Err(e) => {
            if let Some(log) = nmr5_rtu_bitbyte_rust::log_dir() {
                nmr5_rtu_bitbyte_rust::append_log(&log, &format!("---- guia no navegador: {}: {e}", dir.display()));
            }
        }
    }
}

/// Opens the guide, or brings the open one to the front.
pub fn open(existing: Option<WindowHandle<GuideView>>, cx: &mut App) -> WindowHandle<GuideView> {
    if let Some(handle) = existing
        && handle.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return handle;
    }
    let bounds = Bounds::centered(None, size(px(840.), px(760.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some("Guia NMR5 - NMR5 RTU BitByte".into()),
            ..Default::default()
        }),
        app_id: Some("nmr5-rtu-bitbyte-rust".into()),
        ..Default::default()
    };
    cx.open_window(options, |_, cx| {
        cx.new(|_| GuideView {
            doc: guide::guide(),
            figures: guide::FIGURES
                .iter()
                .map(|(path, bytes)| (*path, Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))))
                .collect(),
            column: MAX_COLUMN,
        })
    })
    .expect("open the guide window")
}

impl GuideView {
    fn color(&self, name: &str) -> u32 {
        hex_color(&self.doc["palette"]["light"][name])
    }

    /// (strong, soft) colors of a palette entry such as "eng" or "err".
    fn pair(&self, name: &str) -> (u32, u32) {
        let entry = &self.doc["palette"]["light"][name];
        (hex_color(&entry["strong"]), hex_color(&entry["soft"]))
    }

    /// Spans (text, bold, code) as one wrapped text.
    fn spans(&self, spans: &Value) -> StyledText {
        let code_bg = self.pair("gray").1;
        let mut text = String::new();
        let mut highlights = Vec::new();
        for span in spans.as_array().into_iter().flatten() {
            let start = text.len();
            text.push_str(span["text"].as_str().unwrap_or(""));
            let mut style = HighlightStyle::default();
            if span["bold"] == true {
                style.font_weight = Some(FontWeight::BOLD);
            }
            if span["code"] == true {
                style.background_color = Some(rgb(code_bg).into());
                style.color = Some(rgb(self.color("text")).into());
            }
            if style != HighlightStyle::default() {
                highlights.push((start..text.len(), style));
            }
        }
        StyledText::new(text).with_highlights(highlights)
    }

    fn block(&self, block: &Value) -> AnyElement {
        let muted = self.color("muted");
        let line = self.color("line");
        let lines = |value: &Value| -> Vec<String> {
            value
                .as_array()
                .into_iter()
                .flatten()
                .map(|l| l.as_str().unwrap_or("").to_string())
                .collect()
        };
        match block["type"].as_str().unwrap_or("") {
            "heading" => div()
                .mt_2()
                .font_weight(FontWeight::BOLD)
                .when(block["level"].as_u64() == Some(2), |d| d.text_size(px(16.)))
                .child(block["text"].as_str().unwrap_or("").to_string())
                .into_any_element(),
            "paragraph" => div().child(self.spans(&block["spans"])).into_any_element(),
            "list" => {
                let ordered = block["ordered"] == true;
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(
                        block["items"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .enumerate()
                            .map(|(i, item)| {
                                let mark = if ordered {
                                    format!("{}.", i + 1)
                                } else {
                                    "\u{2022}".into()
                                };
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(div().w(px(18.)).flex_none().child(mark))
                                    .child(div().flex_1().child(self.spans(item)))
                            }),
                    )
                    .into_any_element()
            }
            "formula" => div()
                .px_3()
                .py_2()
                .bg(rgb(self.color("panel")))
                .border_1()
                .border_color(rgb(line))
                .rounded_sm()
                .font_family("Consolas")
                .children(
                    lines(&block["lines"])
                        .into_iter()
                        .map(|l| div().child(if l.is_empty() { " ".into() } else { l })),
                )
                .into_any_element(),
            "quote" => div()
                .pl_3()
                .border_l_2()
                .border_color(rgb(self.pair("gray").0))
                .flex()
                .flex_col()
                .children(lines(&block["lines"]).into_iter().map(|l| div().italic().child(l)))
                .child(
                    div()
                        .text_color(rgb(muted))
                        .child(block["source"].as_str().unwrap_or("").to_string()),
                )
                .into_any_element(),
            "callout" => {
                let key = self.doc["palette"]["callout_color"][block["kind"].as_str().unwrap_or("")]
                    .as_str()
                    .unwrap_or("gray");
                let (strong, soft) = self.pair(key);
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    // Air before and after the box, on top of the column gap.
                    .my_2()
                    .px_3()
                    .py_2()
                    .bg(rgb(soft))
                    .border_l_4()
                    .border_color(rgb(strong))
                    .rounded_sm()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(strong))
                            .child(block["title"].as_str().unwrap_or("").to_string()),
                    )
                    .children(block["blocks"].as_array().into_iter().flatten().map(|b| self.block(b)))
                    .into_any_element()
            }
            "table" => self.table(block),
            "image" => {
                let figure = self
                    .figures
                    .iter()
                    .find(|(path, _)| Some(*path) == block["png2x"].as_str());
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .children(figure.map(|(_, image)| {
                        let (w, h) = figure_size(
                            block["width"].as_f64().unwrap_or(720.) as f32,
                            block["height"].as_f64().unwrap_or(400.) as f32,
                            self.column,
                        );
                        img(image.clone()).w(px(w)).h(px(h))
                    }))
                    .child(
                        div()
                            .text_color(rgb(muted))
                            .child(block["caption"].as_str().unwrap_or("").to_string()),
                    )
                    .into_any_element()
            }
            _ => div().into_any_element(),
        }
    }

    fn table(&self, block: &Value) -> AnyElement {
        let header = block["header"].as_array().cloned().unwrap_or_default();
        let rows: Vec<Vec<Value>> = block["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| r.as_array().cloned().unwrap_or_default())
            .collect();
        let cell_text = |cell: &Value| -> usize {
            cell["spans"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| s["text"].as_str().unwrap_or("").chars().count())
                .sum()
        };
        // Each column starts at the width of its longest text and shares the extra width of the window; only
        // columns of long text (notes) give width back and wrap when the window is narrow.
        let longest: Vec<usize> = (0..header.len())
            .map(|c| {
                let header_chars = header.get(c).map(cell_text).unwrap_or(0) * 11 / 10 + 1;
                rows.iter()
                    .filter_map(|r| r.get(c))
                    .map(cell_text)
                    .fold(header_chars, usize::max)
            })
            .collect();
        let line = self.color("line");
        let row = |cells: &[Value], head: bool| {
            div()
                .flex()
                .border_b_1()
                .border_color(rgb(line))
                .when(head, |d| d.font_weight(FontWeight::BOLD).bg(rgb(self.pair("gray").1)))
                .children(cells.iter().zip(&longest).map(|(cell, &chars)| {
                    let mark = self.doc["palette"]["mark_color"][cell["mark"].as_str().unwrap_or("")].as_str();
                    div()
                        .flex_basis(px(chars.min(60) as f32 * 8. + 16.))
                        .flex_grow()
                        .map(|d| {
                            if chars <= 28 {
                                d.flex_shrink_0()
                            } else {
                                d.min_w(px(140.))
                            }
                        })
                        .px_2()
                        .py_1()
                        .when_some(mark.map(|m| self.pair(m)), |d, (strong, soft)| {
                            d.bg(rgb(soft))
                                .text_color(rgb(strong))
                                .font_weight(FontWeight::SEMIBOLD)
                        })
                        .child(self.spans(&cell["spans"]))
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .when(block["caption"].is_array(), |d| {
                d.child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.spans(&block["caption"])),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(line))
                    .bg(rgb(self.color("panel")))
                    .child(row(&header, true))
                    .children(rows.iter().map(|r| row(r, false))),
            )
            .into_any_element()
    }
}

/// Figure size that fits the column, keeping its proportions.
fn figure_size(w: f32, h: f32, column: f32) -> (f32, f32) {
    let scale = (column / w).min(1.);
    (w * scale, h * scale)
}

impl Render for GuideView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // px_6 on both sides and the scroll bar.
        self.column = (f32::from(window.viewport_size().width) - 2. * 24. - 16.).clamp(200., MAX_COLUMN);
        let doc = &self.doc;
        let line = self.color("line");
        let mut column = div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .max_w(px(MAX_COLUMN))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .child(doc["title"].as_str().unwrap_or("").to_string()),
                    )
                    // GPUI text cannot be selected: the browser copy can (and prints).
                    .child(
                        crate::segment("guide-browser".into(), "Abrir no navegador", false)
                            .on_click(cx.listener(|_, _, _, cx| open_in_browser(cx))),
                    ),
            )
            .child(
                div()
                    .text_color(rgb(self.color("muted")))
                    .child(doc["subtitle"].as_str().unwrap_or("").to_string()),
            );
        for block in doc["intro"].as_array().into_iter().flatten() {
            column = column.child(self.block(block));
        }
        for section in doc["sections"].as_array().into_iter().flatten() {
            column = column.child(
                div()
                    .mt_4()
                    .pb_1()
                    .border_b_1()
                    .border_color(rgb(line))
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .child(section["title"].as_str().unwrap_or("").to_string()),
            );
            for block in section["blocks"].as_array().into_iter().flatten() {
                column = column.child(self.block(block));
            }
        }
        div()
            .size_full()
            .bg(rgb(self.color("page")))
            .text_color(rgb(self.color("text")))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(
                div()
                    .id("guide-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .flex()
                    .justify_center()
                    // Content height, not the window height: otherwise nothing overflows and nothing scrolls.
                    .items_start()
                    .px_6()
                    .py_5()
                    .child(column.pb_6()),
            )
    }
}
