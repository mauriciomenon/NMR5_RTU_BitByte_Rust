//! Plain logic of the app (no GPUI), tested with `cargo test`.

pub mod analog;
pub mod bitbyte;
pub mod data;
pub mod guide;

pub const APP_TITLE: &str = "NMR5 RTU BitByte (Rust)";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_FUNCTION: &str = "Conversao BITBYT/PNTNO, calculadora analogica, UTRs e cabos do SCADA NMR5.";
pub const APP_AUTHOR: &str = "Mauricio Menon";
pub const LICENSE_LINE: &str = "Licenca: GPL v2 ou posterior";
pub const GPUI_VERSION: &str = "0.2.2";
// Planned repositories (same names as the other NMR5 RTU BitByte versions); not created yet.
pub const GITHUB_URL: &str = "https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust";
pub const GITLAB_URL: &str = "https://gitlab.com/mauricio.menon/nmr5_rtu_bitbyte_rust";

pub fn window_title() -> String {
    format!("NMR5 RTU BitByte {APP_VERSION} - Rust")
}

/// "build N (AAAA-MM-DD)" from the official build (the build_* scripts set the variables), else "build dev".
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
        assert_eq!(super::window_title(), "NMR5 RTU BitByte 0.4.0 - Rust");
        assert!(super::build_label().starts_with("build "));
    }

    #[test]
    fn license_is_gpl_2_or_later() {
        // LICENSE is the GPL text byte for byte (CRLF, kept by .gitattributes "LICENSE -text").
        let first_lines: Vec<&str> = include_str!("../LICENSE").lines().take(2).map(str::trim).collect();
        assert_eq!(first_lines, ["GNU GENERAL PUBLIC LICENSE", "Version 2, June 1991"]);
        assert!(include_str!("../Cargo.toml").contains("license = \"GPL-2.0-or-later\""));
        assert!(include_str!("about.rs").contains("app::LICENSE_LINE"));
        assert_eq!(super::LICENSE_LINE, "Licenca: GPL v2 ou posterior");
    }
}
