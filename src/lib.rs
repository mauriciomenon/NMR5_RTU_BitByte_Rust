//! Plain logic of the app (no GPUI), tested with `cargo test`.

pub mod analog;
pub mod bitbyte;
pub mod data;
pub mod display;
pub mod guide;
pub mod layout;
pub mod search;
pub mod theme;

/// The language of this version, in its names ("NMR5 RTU BitByte (Rust)", "NMR5 RTU BitByte 2.0.1 - Rust").
pub const APP_LANGUAGE: &str = "Rust";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_FUNCTION: &str = "Conversão BITBYTE/PNTNO, calculadora analógica, UTRs e cabos do SCADA NMR5.";
pub const APP_AUTHOR: &str = "Mauricio Menon";
pub const LICENSE_LINE: &str = "Licença: GPL v2 ou posterior";
pub const GPUI_VERSION: &str = "0.2.2";
// Repositories (same names as the other NMR5 RTU BitByte versions).
pub const GITHUB_URL: &str = "https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust";
pub const GITLAB_URL: &str = "https://gitlab.com/mauricio.menon/nmr5_rtu_bitbyte_rust";
/// Application id of the windows (Wayland and X11 group them and take the icon of the installed .desktop file).
pub const APP_ID: &str = "nmr5-rtu-bitbyte-rust";

/// After the name of every other window ("Sobre - NMR5 RTU BitByte"), as the Python APP_SHORT_NAME.
pub const APP_SHORT_NAME: &str = "NMR5 RTU BitByte";

/// Name of the app in Sobre: "NMR5 RTU BitByte (Rust)".
pub fn app_title() -> String {
    format!("{APP_SHORT_NAME} ({APP_LANGUAGE})")
}

pub fn window_title() -> String {
    format!("{APP_SHORT_NAME} {APP_VERSION} - {APP_LANGUAGE}")
}

/// Title of a window other than the main one: "<name> - NMR5 RTU BitByte".
pub fn sub_window_title(name: &str) -> String {
    format!("{name} - {APP_SHORT_NAME}")
}

/// "commit <full hash> - AAAA-MM-DD" from the official build (the build_* scripts set the variables), else "dev".
/// The Sobre window shows "Versão 2.0.1 - commit <full hash> - <date>" (owner 20/11).
pub fn build_label() -> String {
    match (option_env!("NMR5_BUILD_COMMIT"), option_env!("NMR5_BUILD_DATE")) {
        (Some(c), Some(d)) => format!("commit {c} - {d}"),
        _ => "dev".into(),
    }
}

pub fn rust_version() -> &'static str {
    option_env!("NMR5_RUSTC_VERSION").unwrap_or("(build dev)")
}

pub const PANIC_LOG: &str = "nmr5-rtu-bitbyte-rust-erro.log";

/// A folder named by environment variable `name`, when it is set and not empty.
pub fn env_dir(name: &str) -> Option<std::path::PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
}

/// Folder of the error log (and of the web copy of the guide): Windows %LOCALAPPDATA%\NMR5, Linux
/// $XDG_STATE_HOME/nmr5 or ~/.local/state/nmr5.
pub fn log_dir() -> Option<std::path::PathBuf> {
    if cfg!(windows) {
        env_dir("LOCALAPPDATA").map(|d| d.join("NMR5"))
    } else {
        env_dir("XDG_STATE_HOME")
            .map(|d| d.join("nmr5"))
            .or_else(|| env_dir("HOME").map(|h| h.join(".local/state/nmr5")))
    }
}

/// One report to the log when its folder is known (as the Python log_error): a failure the app goes on after.
pub fn log(report: &str) {
    if let Some(dir) = log_dir() {
        append_log(&dir, report);
    }
}

/// Appends one report (panic or display warning) to the log. Called from the panic hook: IO errors are ignored.
pub fn append_log(dir: &std::path::Path, report: &str) {
    use std::io::Write;
    let _ = std::fs::create_dir_all(dir);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(PANIC_LOG));
    if let Ok(mut file) = file {
        let _ = writeln!(file, "{report}");
    }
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
        assert_eq!(super::window_title(), "NMR5 RTU BitByte 2.0.1 - Rust");
        assert_eq!(super::app_title(), "NMR5 RTU BitByte (Rust)");
        assert_eq!(super::sub_window_title("Sobre"), "Sobre - NMR5 RTU BitByte");
        let label = super::build_label();
        assert!(label == "dev" || label.split(" - ").count() == 2, "{label}");
        // The Linux menu entry and the .deb describe the app with the text of Sobre.
        let desktop = include_str!("../assets/linux/nmr5-rtu-bitbyte-rust.desktop");
        assert!(
            desktop.contains(&format!("Comment={}", super::APP_FUNCTION)),
            "{desktop}"
        );
        let control = format!("Description: {}", super::APP_FUNCTION);
        assert!(include_str!("../scripts/build_unix.sh").contains(&control));
    }

    #[test]
    fn license_is_gpl_2_or_later() {
        // LICENSE is the GPL text byte for byte (CRLF, kept by .gitattributes "LICENSE -text").
        let first_lines: Vec<&str> = include_str!("../LICENSE").lines().take(2).map(str::trim).collect();
        assert_eq!(first_lines, ["GNU GENERAL PUBLIC LICENSE", "Version 2, June 1991"]);
        assert!(include_str!("../Cargo.toml").contains("license = \"GPL-2.0-or-later\""));
    }

    #[test]
    fn panic_log_creates_the_folder_and_appends() {
        // Under target/ (git-ignored); the nested folder proves create_dir_all.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/panic-log-test/a/b");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
        super::append_log(&dir, "primeiro");
        super::append_log(&dir, "segundo");
        let text = std::fs::read_to_string(dir.join(super::PANIC_LOG)).unwrap();
        assert_eq!(text.lines().collect::<Vec<_>>(), ["primeiro", "segundo"]);
        // A folder that cannot be created (a file is in the way) is ignored, no panic.
        super::append_log(&dir.join(super::PANIC_LOG).join("x"), "nada");
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
        assert!(super::log_dir().is_some_and(|d| d.ends_with("NMR5") || d.ends_with("nmr5")));
    }
}
