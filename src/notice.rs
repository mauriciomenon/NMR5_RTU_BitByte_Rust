//! Warning at start (Linux, Wayland used as fallback): short text, "Copiar" puts it on the clipboard, OK closes.

use gpui::{
    App, Bounds, ClipboardItem, Context, FontWeight, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use nmr5_rtu_bitbyte_rust::display::WARNING_TITLE;

use crate::{ACCENT, BORDER, TEXT, WARN};

pub struct NoticeView(SharedString);

pub fn open(text: String, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(600.), px(250.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(format!("{WARNING_TITLE} - NMR5 RTU BitByte").into()),
            ..Default::default()
        }),
        is_resizable: false,
        is_minimizable: false,
        app_id: Some("nmr5-rtu-bitbyte-rust".into()),
        ..Default::default()
    };
    cx.open_window(options, |_, cx| cx.new(|_| NoticeView(text.into())))
        .expect("open the display warning window");
}

fn button(id: &'static str, label: &'static str, primary: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_5()
        .py_1()
        .rounded_sm()
        .border_1()
        .border_color(rgb(if primary { ACCENT } else { BORDER }))
        .bg(rgb(if primary { ACCENT } else { 0xffffff }))
        .text_color(rgb(if primary { 0xffffff } else { TEXT }))
        .cursor_pointer()
        .child(label)
}

impl Render for NoticeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.0.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .bg(rgb(0xffffff))
            .text_color(rgb(TEXT))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(WARN))
                    .child(WARNING_TITLE),
            )
            .child(div().flex_1().child(self.0.clone()))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        button("notice-copy", "Copiar", false).on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()))
                        }),
                    )
                    .child(button("notice-ok", "OK", true).on_click(|_, window, _| window.remove_window())),
            )
    }
}
