//! Warning at start (Linux, Wayland used as fallback): 3 short lines, the install command in a selectable field with
//! "Copiar", a clickable "Ajuda" (opens the browser) and OK.

use gpui::{
    App, Bounds, ClipboardItem, Context, Entity, FontWeight, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};
use nmr5_rtu_bitbyte_rust::display::{HELP_URL, WARNING_FIRST, WARNING_TITLE, Warning};

use crate::input::TextInput;
use crate::{ACCENT, BORDER, MUTED, TEXT, WARN};

pub struct NoticeView {
    warning: Warning,
    command: Option<Entity<TextInput>>,
}

pub fn open(warning: Warning, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(620.), px(200.)), cx);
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
    cx.open_window(options, |_, cx| {
        cx.new(|cx| NoticeView {
            command: warning
                .install
                .as_ref()
                .map(|(_, command)| cx.new(|cx| TextInput::new(command, cx))),
            warning,
        })
    })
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
        let install = self.warning.install.as_ref().zip(self.command.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_5()
            .bg(rgb(0xffffff))
            .text_color(rgb(TEXT))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(WARN))
                    .child(WARNING_FIRST),
            )
            .child(format!("Falta: {}", self.warning.missing))
            .children(install.map(|((name, command), input)| {
                let command = command.to_string();
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_color(rgb(MUTED)).child(format!("{name}:")))
                    .child(div().flex_1().child(input))
                    .child(
                        button("notice-copy", "Copiar", false).on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(command.clone()))
                        }),
                    )
            }))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("notice-help")
                            .text_color(rgb(ACCENT))
                            .underline()
                            .cursor_pointer()
                            .child("Ajuda")
                            .on_click(|_, _, cx| cx.open_url(HELP_URL)),
                    )
                    .child(button("notice-ok", "OK", true).on_click(|_, window, _| window.remove_window())),
            )
    }
}
