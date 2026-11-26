//! Warning at start (Linux, Wayland used as fallback): 3 short lines, the install command in a selectable field with
//! "Copiar", a clickable "Ajuda" (opens the browser) and OK; Enter or Esc closes it.

use gpui::{App, ClipboardItem, Context, Entity, FocusHandle, FontWeight, Window, div, prelude::*, rgb};
use nmr5_rtu_bitbyte_rust::display::{HELP_URL, WARNING_FIRST, WARNING_TITLE, Warning};

use crate::input::TextInput;
use crate::p;

pub struct NoticeView {
    warning: Warning,
    command: Option<Entity<TextInput>>,
    focus: FocusHandle,
}

pub fn open(warning: Warning, cx: &mut App) {
    let options = crate::window_options(WARNING_TITLE, 620., 200., true, true, cx);
    let opened = cx.open_window(options, |window, cx| {
        let view = cx.new(|cx| NoticeView {
            // Selectable and copyable, not editable (Copiar copies what the field shows); a plain border, as the
            // read-only field of the Python app, not the thicker one of a result.
            command: warning.install.as_ref().map(|(_, command)| {
                cx.new(|cx| {
                    let mut input = TextInput::read_only(command, cx);
                    input.strong = false;
                    input
                })
            }),
            warning,
            focus: cx.focus_handle(),
        });
        window.focus(&view.read(cx).focus);
        view
    });
    // The warning is already on stderr and in the log: a window that does not open loses nothing.
    crate::opened(WARNING_TITLE, opened);
}

impl Render for NoticeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let install = self.warning.install.as_ref().zip(self.command.clone());
        crate::dialog_root()
            .key_context("Dialog")
            .track_focus(&self.focus)
            .on_action(|_: &crate::Dismiss, window, _| window.remove_window())
            .gap_2()
            .child(
                // The theme's "outside the scale" color, as the Python app.
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p().bad))
                    .child(WARNING_FIRST),
            )
            .child(self.warning.cause.clone())
            .children(install.map(|((name, command), input)| {
                let command = command.to_string();
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_color(rgb(p().muted)).child(format!("{name}:")))
                    .child(div().flex_1().child(input))
                    .child(
                        crate::button(p(), "notice-copy".into(), "Copiar", false)
                            .px_5()
                            .on_click(move |_, _, cx| {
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
                    .child(crate::link("Ajuda", HELP_URL))
                    .child(
                        crate::button(p(), "notice-ok".into(), "OK", true)
                            .px_5()
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}
