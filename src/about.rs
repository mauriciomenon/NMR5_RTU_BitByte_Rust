//! Ajuda > Sobre: own window, so the GitHub and GitLab links can be clicked; OK, Enter or Esc closes it.

use gpui::{App, Context, FocusHandle, FontWeight, Window, WindowHandle, div, prelude::*, px, rgb};
use nmr5_rtu_bitbyte_rust as app;

use crate::p;

/// Name of the window and of its Ajuda entry.
pub const NAME: &str = "Sobre";

pub struct AboutView {
    focus: FocusHandle,
}

/// Opens Sobre, or brings the open one to the front.
pub fn open(existing: Option<WindowHandle<AboutView>>, cx: &mut App) -> Option<WindowHandle<AboutView>> {
    crate::reuse(existing, cx).or_else(|| {
        // 600 px: "Versão 2.0.0 - commit <40 hex digits> - <date>" takes about 520 of the 560 px inside (at 560 px
        // the wider digits of some hashes wrapped the date; only a hash of the widest digit alone would still wrap).
        let options = crate::window_options(NAME, 600., 412., true, false, cx);
        let opened = cx.open_window(options, |window, cx| {
            let view = cx.new(|cx| AboutView {
                focus: cx.focus_handle(),
            });
            // Enter and Esc work at once, as in a dialog.
            window.focus(&view.read(cx).focus);
            view
        });
        crate::opened(NAME, opened)
    })
}

/// "GitHub  <url>": the name in the muted color, the address a link.
fn repository(name: &'static str, url: &'static str) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(div().w(px(60.)).text_color(rgb(p().muted)).child(name))
        .child(crate::link(url, url))
}

impl Render for AboutView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        crate::dialog_root()
            .key_context("Dialog")
            .track_focus(&self.focus)
            .on_action(|_: &crate::Dismiss, window, _| window.remove_window())
            .gap_2()
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .child(app::app_title()),
            )
            .child(div().font_weight(FontWeight::SEMIBOLD).child(format!(
                "Versão {} - {}",
                app::APP_VERSION,
                app::build_label()
            )))
            .child(div().text_color(rgb(p().muted)).child(app::APP_FUNCTION))
            .child(
                div()
                    .mt_2()
                    .child(format!("Rust {}, GPUI {}", app::rust_version(), app::GPUI_VERSION)),
            )
            .child(format!("Autor: {}", app::APP_AUTHOR))
            .child(app::LICENSE_LINE)
            .child(
                div()
                    .mt_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(p().line))
                    .child("Código"),
            )
            .child(repository("GitHub", app::GITHUB_URL))
            .child(repository("GitLab", app::GITLAB_URL))
            .child(
                div().flex().justify_end().mt_3().child(
                    crate::button(p(), "about-ok".into(), "OK", true)
                        .px_5()
                        .on_click(|_, window, _| window.remove_window()),
                ),
            )
    }
}
