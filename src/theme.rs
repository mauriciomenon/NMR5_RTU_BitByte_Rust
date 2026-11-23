//! Themes of Configurações > Tema: the same 7 themes, names and colors as the Python app (SCADA_NMR5_tool.py:
//! style.qss, THEME_STYLE_OVERRIDES, THEME_COLORS, THEME_ACCENTS). The chosen theme is kept between runs in the
//! same kind of file as the Python app (QSettings ini): %APPDATA%\NMR5\nmr5-rtu-bitbyte-rust.ini on Windows,
//! $XDG_CONFIG_HOME/NMR5 or ~/.config/NMR5 on Linux.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Colors of one theme (0xRRGGBB).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Window background and text.
    pub bg: u32,
    pub text: u32,
    /// Secondary text (field labels, notes, shortcuts in the menus).
    pub muted: u32,
    /// Table borders, row lines and section lines.
    pub line: u32,
    /// Text fields: background, read-only background, border, border with the focus.
    pub field: u32,
    pub field_ro: u32,
    pub field_border: u32,
    pub focus: u32,
    /// Buttons that are not chosen, and the hover of buttons and menu entries.
    pub button: u32,
    pub button_border: u32,
    pub hover: u32,
    /// Tables: rows, every other row, header, selected cell.
    pub table: u32,
    pub table_alt: u32,
    pub header: u32,
    pub header_text: u32,
    pub selected: u32,
    pub selected_text: u32,
    /// Text of the cells "Ir" found, with no background (owner 23/11: a colored column was too much).
    pub found: u32,
    /// Menu bar, open menus and hover texts; the Sobre and Gráfico windows.
    pub menu: u32,
    pub dialog: u32,
    /// Chosen option, Converter, chosen tab, scale line of the charts.
    pub primary: u32,
    pub on_primary: u32,
    /// Inside / outside the scale, error messages, the 5 points of the charts.
    pub ok: u32,
    pub bad: u32,
    pub error: u32,
    pub point: u32,
    /// Grid lines of the charts.
    pub grid: u32,
    /// Theme square and links, and the square under the mouse.
    pub accent: u32,
    pub accent_hover: u32,
}

/// `fg` over `bg` with `alpha` of 255 (the Python charts draw the grid in the text color with alpha 40).
const fn mix(fg: u32, bg: u32, alpha: u32) -> u32 {
    const fn channel(fg: u32, bg: u32, alpha: u32, shift: u32) -> u32 {
        (((fg >> shift) & 0xff) * alpha + ((bg >> shift) & 0xff) * (255 - alpha)) / 255
    }
    (channel(fg, bg, alpha, 16) << 16) | (channel(fg, bg, alpha, 8) << 8) | channel(fg, bg, alpha, 0)
}

/// The dark base of the Python app (style.qss) with a theme's own colors on top.
#[allow(clippy::too_many_arguments)]
const fn dark_family(
    bg: u32,
    text: u32,
    field: u32,
    field_border: u32,
    button: (u32, u32, u32),
    table: (u32, u32),
    header: (u32, u32),
    selected: (u32, u32, u32),
    colors: [u32; 8],
    accent: (u32, u32),
) -> Palette {
    let [primary, on_primary, line, muted, ok, bad, error, point] = colors;
    Palette {
        bg,
        text,
        muted,
        line,
        field,
        field_ro: field,
        field_border,
        focus: 0x6a737b,
        button: button.0,
        button_border: button.1,
        hover: button.2,
        table: table.0,
        table_alt: table.1,
        header: header.0,
        header_text: header.1,
        selected: selected.0,
        selected_text: selected.1,
        found: selected.2,
        menu: bg,
        dialog: bg,
        primary,
        on_primary,
        ok,
        bad,
        error,
        point,
        grid: mix(text, bg, 40),
        accent: accent.0,
        accent_hover: accent.1,
    }
}

/// (key kept in the settings file, name in the menu, colors), in the order of the menu.
pub const THEMES: [(&str, &str, Palette); 7] = [
    (
        "gruvbox",
        "Gruvbox",
        dark_family(
            0x282828,
            0xfbf1c7,
            0x1d2021,
            0x928374,
            (0x3c3836, 0x665c54, 0x504945),
            (0x1d2021, 0x282828),
            (0x3c3836, 0xfbf1c7),
            (0x665c54, 0xfabd2f, 0xfabd2f),
            [
                0x458588, 0xfbf1c7, 0x665c54, 0xbdae93, 0xb8bb26, 0xfb5a45, 0xfb5a45, 0x83a598,
            ],
            (0xfe8019, 0xfabd2f),
        ),
    ),
    (
        "dark",
        "Escuro",
        dark_family(
            0x202224,
            0xf1f3f5,
            0x16181a,
            0x4b5158,
            (0x4d5358, 0x626970, 0x5c646b),
            (0x151719, 0x1b1e20),
            (0x2f3438, 0xf1f3f5),
            (0x005f88, 0xffffff, 0x9cc1ff),
            [
                0x3d6fd1, 0xffffff, 0x4c535a, 0xb8c0c7, 0x8fcf9f, 0xf08a8a, 0xf08a8a, 0x9cc1ff,
            ],
            (0x7aa2f7, 0x9cc1ff),
        ),
    ),
    (
        "light",
        "Claro",
        dark_family(
            0xf2f3f7,
            0x1f2a32,
            0xffffff,
            0x9ca6b2,
            (0xedf2f7, 0x9ca6b2, 0xe3e9f0),
            (0xf7f8fa, 0xeceff4),
            (0xe5eaf2, 0x1f2a32),
            (0xa0b7d6, 0x1f2a32, 0x2563eb),
            [
                0x2563eb, 0xffffff, 0xa9b2bd, 0x5b6773, 0x2e6b3f, 0x8f2d2d, 0xb91c1c, 0x1e3a8a,
            ],
            (0x2563eb, 0x3b82f6),
        ),
    ),
    (
        "gray",
        "Cinza",
        dark_family(
            0xd8dce0,
            0x242c33,
            0xffffff,
            0x8f969f,
            (0xf0f2f5, 0x8f969f, 0xdfe3e8),
            (0xf5f6f8, 0xedf0f3),
            (0xd2d8de, 0x20252b),
            (0x8d99aa, 0x20252b, 0x2563eb),
            [
                0x4b6f8f, 0xffffff, 0x8f969f, 0x4a535c, 0x2e6b3f, 0x8f2d2d, 0xb91c1c, 0x2d4a63,
            ],
            (0x2d4a63, 0x4b6f8f),
        ),
    ),
    (
        "blue",
        "Azul",
        dark_family(
            0x12324f,
            0xecf4ff,
            0x163f5f,
            0x86aeca,
            (0x2f6891, 0x4e7ca4, 0x3e84ad),
            (0x163f5f, 0x194b75),
            (0x275f87, 0xecf4ff),
            (0x2f6891, 0xecf4ff, 0xfabd2f),
            [
                0x3e84ad, 0xffffff, 0x4d7190, 0xc3d7ea, 0x9fdcae, 0xffb0a8, 0xffb0a8, 0xcfe6ff,
            ],
            (0x5fa8ff, 0x8fc2ff),
        ),
    ),
    (
        "dracula",
        "Dracula",
        dark_family(
            0x282a36,
            0xf8f8f2,
            0x191a21,
            0x6272a4,
            (0x44475a, 0x6272a4, 0x6272a4),
            (0x191a21, 0x21222c),
            (0x343746, 0xf8f8f2),
            (0x44475a, 0xf1fa8c, 0xf1fa8c),
            [
                0x6272a4, 0xf8f8f2, 0x6272a4, 0xc0c4d6, 0x50fa7b, 0xff5555, 0xff5555, 0x8be9fd,
            ],
            (0xbd93f9, 0xff79c6),
        ),
    ),
    // The look of the Rust app 1.0.0: white menu bar, fields, buttons, tables and windows on a light gray window.
    (
        "rust",
        "Rust",
        Palette {
            bg: 0xf2f3f7,
            text: 0x1f2a32,
            muted: 0x5b6773,
            line: 0xa9b2bd,
            field: 0xffffff,
            field_ro: 0xf6f7f9,
            field_border: 0xb8c0cc,
            focus: 0x2563eb,
            button: 0xffffff,
            button_border: 0xa9b2bd,
            hover: 0xe8edf3,
            table: 0xffffff,
            table_alt: 0xffffff,
            header: 0xe8edf3,
            header_text: 0x1f2a32,
            selected: 0xdbe4f0,
            selected_text: 0x1f2a32,
            found: 0x2563eb,
            menu: 0xffffff,
            dialog: 0xffffff,
            primary: 0x2563eb,
            on_primary: 0xffffff,
            ok: 0x2e6b3f,
            bad: 0x8f2d2d,
            error: 0xb91c1c,
            point: 0x1e3a8a,
            grid: 0xe3e8ef,
            accent: 0x2563eb,
            accent_hover: 0x3b82f6,
        },
    ),
];

/// Theme of a first run (or of an unknown saved value): the app's own look.
pub const DEFAULT: usize = 6;

static CURRENT: AtomicUsize = AtomicUsize::new(DEFAULT);

/// Index in THEMES of the theme on screen.
pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

pub fn palette() -> &'static Palette {
    &THEMES[current()].2
}

/// Show theme `index` (out of range: the default one).
pub fn set(index: usize) {
    CURRENT.store(if index < THEMES.len() { index } else { DEFAULT }, Ordering::Relaxed);
}

pub fn index_of(key: &str) -> Option<usize> {
    THEMES.iter().position(|t| t.0 == key)
}

/// Folder of the settings file (the QSettings user scope of the Python app, organization "NMR5").
pub fn settings_dir() -> Option<PathBuf> {
    let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        var("APPDATA").map(|d| d.join("NMR5"))
    } else {
        var("XDG_CONFIG_HOME")
            .or_else(|| var("HOME").map(|h| h.join(".config")))
            .map(|d| d.join("NMR5"))
    }
}

pub const SETTINGS_FILE: &str = "nmr5-rtu-bitbyte-rust.ini";

/// Saved theme in `dir`, or the default one (no file, unreadable or unknown value).
pub fn load(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join(SETTINGS_FILE))
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|l| l.trim().strip_prefix("theme=").map(|v| v.trim().to_string()))
        })
        .and_then(|key| index_of(&key))
        .unwrap_or(DEFAULT)
}

/// Keep theme `index` for the next run. A file that cannot be written only loses the choice.
pub fn save(dir: &Path, index: usize) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(
        dir.join(SETTINGS_FILE),
        format!("[General]\ntheme={}\n", THEMES[index].0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seven_themes_of_the_python_app_in_its_order() {
        let names: Vec<&str> = THEMES.iter().map(|t| t.1).collect();
        assert_eq!(
            names,
            ["Gruvbox", "Escuro", "Claro", "Cinza", "Azul", "Dracula", "Rust"]
        );
        // The Rust theme is the look of 1.0.0, and it is the default.
        let rust = THEMES[DEFAULT].2;
        assert_eq!(THEMES[DEFAULT].0, "rust");
        assert_eq!(
            (rust.bg, rust.text, rust.line, rust.primary),
            (0xf2f3f7, 0x1f2a32, 0xa9b2bd, 0x2563eb)
        );
        assert_eq!(
            (rust.ok, rust.bad, rust.selected, rust.header),
            (0x2e6b3f, 0x8f2d2d, 0xdbe4f0, 0xe8edf3)
        );
        // A few colors of the Python app.
        assert_eq!(THEMES[0].2.primary, 0x458588);
        assert_eq!(THEMES[5].2.selected_text, 0xf1fa8c);
        assert_eq!(mix(0xffffff, 0x000000, 255), 0xffffff);
        assert_eq!(mix(0xffffff, 0x000000, 0), 0x000000);
    }

    #[test]
    fn readable_texts_in_every_theme() {
        // WCAG contrast of the texts that carry information, as the Python test of the themes.
        let lum = |c: u32| {
            let ch = |s: u32| {
                let v = ((c >> s) & 0xff) as f64 / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
        };
        let contrast = |a: u32, b: u32| {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        for (key, _, p) in THEMES {
            for color in [p.text, p.ok, p.bad, p.error, p.muted] {
                assert!(contrast(color, p.bg) >= 4.5, "{key} {color:06x}");
            }
            assert!(contrast(p.on_primary, p.primary) >= 3., "{key}");
            // Links (Sobre, the Linux notice) are text in the accent color on the window.
            assert!(contrast(p.accent, p.dialog) >= 4.5, "{key} links");
            // The selected cell and the selected text of a field (input.rs) are readable (Gruvbox's own yellow on
            // its selection is 3.8:1).
            assert!(contrast(p.selected_text, p.selected) >= 3., "{key} selected");
            assert!(contrast(p.text, p.selected) >= 4.5, "{key} field selection");
            // A found cell is told apart from the others by its text alone, on both row colors.
            assert_ne!(p.found, p.text, "{key}");
            for row in [p.table, p.table_alt] {
                assert!(contrast(p.found, row) >= 3., "{key} found {:06x} on {row:06x}", p.found);
            }
        }
    }

    #[test]
    fn the_chosen_theme_comes_back_on_the_next_run() {
        // Under target/ (git-ignored).
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/theme-test");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load(&dir), DEFAULT);
        save(&dir, 5).unwrap();
        assert_eq!(load(&dir), 5);
        let text = std::fs::read_to_string(dir.join(SETTINGS_FILE)).unwrap();
        assert_eq!(text, "[General]\ntheme=dracula\n");
        std::fs::write(dir.join(SETTINGS_FILE), "[General]\ntheme=no-such-theme\n").unwrap();
        assert_eq!(load(&dir), DEFAULT);
        std::fs::remove_dir_all(&dir).unwrap();
        set(99);
        assert_eq!(current(), DEFAULT);
        set(2);
        assert_eq!(palette().table, 0xf7f8fa);
        set(DEFAULT);
    }
}
