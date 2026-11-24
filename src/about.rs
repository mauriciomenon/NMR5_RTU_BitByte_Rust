//! Ajuda > Sobre: own window, so the GitHub and GitLab links can be clicked.

use gpui::{
    App, Bounds, Context, FontWeight, SharedString, Window, WindowBounds, WindowHandle, WindowOptions, div, prelude::*,
    px, rgb, size,
};
use nmr5_rtu_bitbyte_rust as app;

use crate::p;

pub struct AboutView;

/// Opens Sobre, or brings the open one to the front.
pub fn open(existing: Option<WindowHandle<AboutView>>, cx: &mut App) -> WindowHandle<AboutView> {
    if let Some(handle) = existing
        && handle.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return handle;
    }
    let bounds = Bounds::centered(None, size(px(560.), px(412.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(nmr5_rtu_bitbyte_rust::sub_window_title("Sobre").into()),
            ..Default::default()
        }),
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    };
    cx.open_window(options, |_, cx| cx.new(|_| AboutView))
        .expect("open the About window")
}

fn link(name: &'static str, url: &'static str) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(div().w(px(60.)).text_color(rgb(p().muted)).child(name))
        .child(
            div()
                .id(SharedString::from(url))
                .text_color(rgb(p().accent))
                .underline()
                .cursor_pointer()
                .child(url)
                .on_click(move |_, _, cx| cx.open_url(url)),
        )
}

impl Render for AboutView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_5()
            .bg(rgb(p().dialog))
            .text_color(rgb(p().text))
            .font_family("Segoe UI")
            .text_size(px(14.))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .child(app::APP_TITLE),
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
            .child(link("GitHub", app::GITHUB_URL))
            .child(link("GitLab", app::GITLAB_URL))
            .child(
                div().flex().justify_end().mt_3().child(
                    div()
                        .id("about-ok")
                        .px_5()
                        .py_1()
                        .rounded_sm()
                        .bg(rgb(p().primary))
                        .text_color(rgb(p().on_primary))
                        .cursor_pointer()
                        .child("OK")
                        .on_click(|_, window, _| window.remove_window()),
                ),
            )
    }
}
