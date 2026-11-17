//! Plain logic of the app (no GPUI), tested with `cargo test`.

pub mod analog;
pub mod bitbyte;
pub mod data;

pub const APP_TITLE: &str = "NMR5 RTU BitByte (Rust)";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_FUNCTION: &str = "Conversao BitByte/PTNO, calculadora analogica, UTRs e cabos do SCADA NMR5.";
pub const APP_AUTHOR: &str = "Mauricio Menon";
pub const GPUI_VERSION: &str = "0.2.2";
// Planned repositories (same names as the other NMR5 RTU BitByte versions); not created yet.
pub const GITHUB_URL: &str = "https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust";
pub const GITLAB_URL: &str = "https://gitlab.com/mauricio.menon/nmr5_rtu_bitbyte_rust";

pub fn window_title() -> String {
    format!("NMR5 RTU BitByte {APP_VERSION} - Rust")
}

/// "build N (AAAA-MM-DD)" from the official build (build_w11_amd64.ps1 sets the variables), else "build dev".
pub fn build_label() -> String {
    match (option_env!("NMR5_BUILD_NUMBER"), option_env!("NMR5_BUILD_DATE")) {
        (Some(n), Some(d)) => format!("build {n} ({d})"),
        _ => "build dev".into(),
    }
}

pub fn rust_version() -> &'static str {
    option_env!("NMR5_RUSTC_VERSION").unwrap_or("(build dev)")
}

#[cfg(test)]
mod tests {
    #[test]
    fn title_version_and_pinned_gpui() {
        let pin = format!("gpui = \"={}\"", super::GPUI_VERSION);
        assert!(
            include_str!("../Cargo.toml").contains(&pin),
            "Cargo.toml must pin {pin}"
        );
        assert_eq!(super::window_title(), "NMR5 RTU BitByte 0.1.0 - Rust");
        assert!(super::build_label().starts_with("build "));
    }
}
