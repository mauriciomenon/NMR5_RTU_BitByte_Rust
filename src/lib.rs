//! Plain logic of the app (no GPUI), tested with `cargo test`.

pub mod analog;
pub mod bitbyte;
pub mod data;

pub const APP_TITLE: &str = "NMR5 RTU BitByte (Rust)";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_FUNCTION: &str = "Conversao BitByte/PTNO, calculadora analogica, UTRs e cabos do SCADA NMR5.";
pub const APP_AUTHOR: &str = "Mauricio Menon";
pub const GPUI_VERSION: &str = "0.2.2";

pub fn window_title() -> String {
    format!("NMR5 RTU BitByte {APP_VERSION} - Rust + GPUI")
}

/// "build N (AAAA-MM-DD)" from the official build (build_w11_amd64.ps1 sets the variables), else "build dev".
pub fn build_label() -> String {
    match (option_env!("NMR5_BUILD_NUMBER"), option_env!("NMR5_BUILD_DATE")) {
        (Some(n), Some(d)) => format!("build {n} ({d})"),
        _ => "build dev".into(),
    }
}

pub fn about_text() -> String {
    let rust = option_env!("NMR5_RUSTC_VERSION").unwrap_or("(versao do build dev)");
    [
        APP_TITLE.to_string(),
        format!("Versao {APP_VERSION} - {}", build_label()),
        APP_FUNCTION.to_string(),
        format!("Rust {rust}, GPUI {GPUI_VERSION}"),
        format!("Autor: {APP_AUTHOR}"),
        "Codigo: repositorio NMR5_RTU_BitByte_Rust".to_string(),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_names_the_pinned_gpui_and_the_version() {
        let pin = format!("gpui = \"={}\"", super::GPUI_VERSION);
        assert!(
            include_str!("../Cargo.toml").contains(&pin),
            "Cargo.toml must pin {pin}"
        );
        assert_eq!(super::window_title(), "NMR5 RTU BitByte 0.1.0 - Rust + GPUI");
        let about = super::about_text();
        assert!(about.contains("Versao 0.1.0 - build "), "{about}");
        assert!(about.contains("GPUI 0.2.2"), "{about}");
    }
}
