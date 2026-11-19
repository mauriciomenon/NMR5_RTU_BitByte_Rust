//! Linux display (REGRA_X11.md): X11 first, Wayland only as a fallback with a warning at start.
//!
//! gpui 0.2.2 (`guess_compositor` in src/platform.rs) takes Wayland whenever WAYLAND_DISPLAY is not empty, else
//! X11 when DISPLAY is not empty, else headless. So X11 is chosen by removing WAYLAND_DISPLAY from our own
//! environment before gpui starts. The X11 libraries (libxcb, libxkbcommon-x11) are linked, not loaded later: without
//! them the program does not start at all, so the only X11 gap seen here is the X server.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    X11,
    Wayland,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    /// Backend to use, with the fallback warning when Wayland replaces X11.
    Use(Backend, Option<Warning>),
    /// No usable display: message for stderr, exit code != 0.
    Fail(String),
}

/// Fallback warning (REGRA_X11.md): 3 short lines; the dialog adds a clickable "Ajuda" and "Copiar".
#[derive(Debug, PartialEq, Eq)]
pub struct Warning {
    /// Line 2, the fact itself (no "Falta:" label): "Servidor X não definido (DISPLAY)".
    pub cause: String,
    /// PRETTY_NAME and the install command; None for a distro family not in the table.
    pub install: Option<(String, &'static str)>,
}

impl Warning {
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![WARNING_FIRST.to_string(), self.cause.clone()];
        lines.extend(self.install.iter().map(|(name, command)| format!("{name}: {command}")));
        lines
    }

    /// Terminal and log (no link to click there, so the address goes in full).
    pub fn text(&self) -> String {
        format!("{}\nAjuda: {HELP_URL}", self.lines().join("\n"))
    }
}

pub const WARNING_FIRST: &str = "X11 indisponível; usando Wayland.";

pub const USER_VAR: &str = "NMR5_BACKEND";
pub const WARNING_TITLE: &str = "Modo de exibição";
pub const HELP_URL: &str = "https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust#linux-x11-e-wayland";

/// `var` reads the environment; `x_server` = the X server answered on DISPLAY; `os_release` = /etc/os-release.
pub fn decide(var: impl Fn(&str) -> Option<String>, x_server: bool, os_release: &str) -> Choice {
    let set = |k: &str| var(k).filter(|v| !v.is_empty());
    let (display, wayland) = (set("DISPLAY"), set("WAYLAND_DISPLAY"));
    // The user's choice wins and gets no warning.
    match set(USER_VAR).as_deref() {
        Some("x11") if display.is_some() => return Choice::Use(Backend::X11, None),
        Some("wayland") if wayland.is_some() => return Choice::Use(Backend::Wayland, None),
        Some(choice @ ("x11" | "wayland")) => {
            let needs = if choice == "x11" { "DISPLAY" } else { "WAYLAND_DISPLAY" };
            return Choice::Fail(format!(
                "{USER_VAR}={choice}, mas {needs} não está definido. Ajuda: {HELP_URL}"
            ));
        }
        Some(other) => return Choice::Fail(format!("{USER_VAR}={other}: use x11 ou wayland. Ajuda: {HELP_URL}")),
        None => {}
    }
    if display.is_some() && x_server {
        return Choice::Use(Backend::X11, None);
    }
    // WAYLAND_DISPLAY set but empty is also a user choice (X11 only): no fallback then.
    let cause = match &display {
        None => "Servidor X não definido (DISPLAY)".to_string(),
        Some(d) => format!("Servidor X sem resposta (DISPLAY={d})"),
    };
    if wayland.is_none() {
        return Choice::Fail(format!(
            "Sem X11 e sem Wayland. {cause}; WAYLAND_DISPLAY não definido. Ajuda: {HELP_URL}"
        ));
    }
    let install = install_command(os_release).map(|command| {
        let name = os_field(os_release, "PRETTY_NAME").unwrap_or_else(|| "Linux".into());
        (name, command)
    });
    Choice::Use(Backend::Wayland, Some(Warning { cause, install }))
}

fn os_field(os_release: &str, key: &str) -> Option<String> {
    os_release.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix('=')?;
        // '\u{22}' is the double quote, written so the screen-text test that splits sources on it stays aligned.
        Some(value.trim().trim_matches(['\u{22}', '\'']).to_string())
    })
}

/// XWayland (the X server of a Wayland desktop) by distro family: ID first, then ID_LIKE.
fn install_command(os_release: &str) -> Option<&'static str> {
    let ids = [os_field(os_release, "ID"), os_field(os_release, "ID_LIKE")];
    ids.iter()
        .flatten()
        .flat_map(|v| v.split_whitespace())
        .find_map(|id| match id {
            "debian" | "ubuntu" => Some("sudo apt install xwayland"),
            "fedora" | "rhel" | "centos" => Some("sudo dnf install xorg-x11-server-Xwayland"),
            "arch" => Some("sudo pacman -S xorg-xwayland"),
            _ if id.starts_with("opensuse") || id == "suse" || id == "sles" => Some("sudo zypper install xwayland"),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(vars: &[(&str, &str)], x_server: bool, os: &str) -> Choice {
        decide(
            |k| vars.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string()),
            x_server,
            os,
        )
    }

    const WSL: [(&str, &str); 2] = [("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-0")];
    const NO_X: [(&str, &str); 1] = [("WAYLAND_DISPLAY", "wayland-0")];

    fn warning(os: &str) -> Vec<String> {
        match run(&NO_X, false, os) {
            Choice::Use(Backend::Wayland, Some(w)) => w.lines(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn x11_first_when_the_server_answers() {
        assert_eq!(run(&WSL, true, ""), Choice::Use(Backend::X11, None));
        assert_eq!(run(&[("DISPLAY", ":0")], true, ""), Choice::Use(Backend::X11, None));
    }

    #[test]
    fn wayland_fallback_warns_with_the_distro_command() {
        let debian = "PRETTY_NAME=\"Debian GNU/Linux 13 (trixie)\"\nID=debian\n";
        assert_eq!(
            warning(debian),
            [
                "X11 indisponível; usando Wayland.",
                "Servidor X não definido (DISPLAY)",
                "Debian GNU/Linux 13 (trixie): sudo apt install xwayland"
            ]
        );
        let Choice::Use(_, Some(w)) = run(&NO_X, false, debian) else {
            panic!()
        };
        assert!(
            w.text().ends_with(
                "xwayland\nAjuda: https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust#linux-x11-e-wayland"
            )
        );
        for (os, command) in [
            ("ID=ubuntu\nID_LIKE=debian", "sudo apt install xwayland"),
            ("ID=fedora", "sudo dnf install xorg-x11-server-Xwayland"),
            (
                "ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"",
                "sudo dnf install xorg-x11-server-Xwayland",
            ),
            ("ID=arch", "sudo pacman -S xorg-xwayland"),
            ("ID=manjaro\nID_LIKE=arch", "sudo pacman -S xorg-xwayland"),
            (
                "ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"",
                "sudo zypper install xwayland",
            ),
        ] {
            assert!(warning(os)[2].ends_with(&format!(": {command}")), "{os}");
        }
        // Other distro: what is missing, no command line.
        assert_eq!(warning("PRETTY_NAME=\"Void Linux\"\nID=void").len(), 2);
        // DISPLAY set but no X server behind it.
        let dead = run(&WSL, false, "ID=debian");
        assert!(
            matches!(dead, Choice::Use(Backend::Wayland, Some(w)) if w.cause == "Servidor X sem resposta (DISPLAY=:0)")
        );
    }

    #[test]
    fn user_choice_is_kept_without_warning() {
        let user = |v| [WSL[0], WSL[1], (USER_VAR, v)];
        assert_eq!(run(&user("wayland"), true, ""), Choice::Use(Backend::Wayland, None));
        assert_eq!(run(&user("x11"), false, ""), Choice::Use(Backend::X11, None));
        assert!(matches!(run(&[NO_X[0], (USER_VAR, "x11")], false, ""), Choice::Fail(m) if m.contains("DISPLAY")));
        assert!(matches!(run(&user("xorg"), true, ""), Choice::Fail(m) if m.contains("x11 ou wayland")));
        // WAYLAND_DISPLAY set but empty = X11 only: no fallback.
        assert!(matches!(
            run(&[("WAYLAND_DISPLAY", "")], false, "ID=debian"),
            Choice::Fail(_)
        ));
    }

    #[test]
    fn neither_display_fails() {
        let Choice::Fail(message) = run(&[], false, "ID=debian") else {
            panic!()
        };
        assert!(message.starts_with("Sem X11 e sem Wayland. Servidor X não definido (DISPLAY)"));
    }
}
