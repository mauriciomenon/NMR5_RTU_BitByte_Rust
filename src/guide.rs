//! Guia NMR5 (Ajuda > Guia NMR5): the guide shared by the 5 NMR5 apps (guia.json, format "guia-nmr5/1", and its
//! figures), built into the exe. Only the @2x PNGs are embedded; they are drawn at the logical width x height.

use serde_json::Value;

pub const GUIDE_JSON: &str = include_str!("../assets/guia/guia.json");

macro_rules! figures {
    ($($name:literal),* $(,)?) => {
        [$((concat!("img/", $name, "@2x.png"), include_bytes!(concat!("../assets/guia/img/", $name, "@2x.png")) as &[u8])),*]
    };
}

/// (png2x path as written in guia.json, PNG bytes).
pub const FIGURES: [(&str, &[u8]); 11] = figures!(
    "fig01_fluxo",
    "fig02_reta_4a20",
    "fig03_reta_bipolar",
    "fig04_erro_scale",
    "fig05_bias_scale",
    "fig06_grupo16",
    "fig07_mapa_blocos",
    "fig08_ex1",
    "fig09_ex2",
    "fig10_ex3",
    "fig11_ex4",
);

/// The same guide as a web page (copied from NMR5_RTU_BitByte_Web tools/guia): selectable text, SVG figures.
const WEB_HTML: &str = include_str!("../assets/guia/web/guia_web.html");

macro_rules! svgs {
    ($($name:literal),* $(,)?) => {
        [$((concat!($name, ".svg"), include_str!(concat!("../assets/guia/web/img/", $name, ".svg")))),*]
    };
}

const WEB_FIGURES: [(&str, &str); 11] = svgs!(
    "fig01_fluxo",
    "fig02_reta_4a20",
    "fig03_reta_bipolar",
    "fig04_erro_scale",
    "fig05_bias_scale",
    "fig06_grupo16",
    "fig07_mapa_blocos",
    "fig08_ex1",
    "fig09_ex2",
    "fig10_ex3",
    "fig11_ex4",
);

/// Writes guia_web.html and img/*.svg into `dir` (rewritten every time, so a newer app version replaces them) and
/// returns the page path, for Ajuda > Guia no navegador.
pub fn write_web(dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    std::fs::create_dir_all(dir.join("img"))?;
    for (name, svg) in WEB_FIGURES {
        std::fs::write(dir.join("img").join(name), svg)?;
    }
    let page = dir.join("guia_web.html");
    std::fs::write(&page, WEB_HTML)?;
    Ok(page)
}

/// file:// URL of a local page (forward slashes, also on Windows).
pub fn file_url(path: &std::path::Path) -> String {
    let p = path.to_string_lossy().replace('\\', "/").replace(' ', "%20");
    if p.starts_with('/') {
        format!("file://{p}")
    } else {
        format!("file:///{p}")
    }
}

pub fn guide() -> Value {
    serde_json::from_str(GUIDE_JSON).expect("guia.json is valid JSON (tested)")
}

pub fn figure(png2x: &str) -> Option<&'static [u8]> {
    FIGURES.iter().find(|(path, _)| *path == png2x).map(|(_, bytes)| *bytes)
}

/// Column widths (px) of a guide table `width` px wide, from each column's (longest text, longest word) in chars,
/// and whether the table may grow to the full width. Natural widths that do not fit give width back in proportion
/// to their slack, down to the longest word, so long text wraps before the right edge instead of running past it.
pub fn table_widths(columns: &[(usize, usize)], width: f32) -> (Vec<f32>, bool) {
    // 13 px table text; 12 px of padding on each side (owner 19/11: more room before and after the text).
    let px = |chars: usize| chars as f32 * 7.5 + 24.;
    let natural: Vec<f32> = columns.iter().map(|&(text, _)| px(text.min(60))).collect();
    let excess = natural.iter().sum::<f32>() - width;
    if excess <= 0. {
        return (natural, true);
    }
    let least: Vec<f32> = columns
        .iter()
        .zip(&natural)
        .map(|(&(_, word), &n)| px(word).min(n))
        .collect();
    let slack: f32 = natural.iter().zip(&least).map(|(n, l)| n - l).sum();
    let give = if slack > 0. { (excess / slack).min(1.) } else { 0. };
    (
        natural.iter().zip(&least).map(|(n, l)| n - (n - l) * give).collect(),
        false,
    )
}

/// "#1d232b" -> 0x1d232b (black for anything else).
pub fn hex_color(value: &Value) -> u32 {
    value
        .as_str()
        .and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_blocks(blocks: &Value, out: &mut Vec<Value>) {
        for block in blocks.as_array().expect("blocks is a list") {
            out.push(block.clone());
            if block["type"] == "callout" {
                all_blocks(&block["blocks"], out);
            }
        }
    }

    // The "4-20 mA a partir de 0 (...)" table at the default guide window ran past the right edge (owner, 18/11).
    #[test]
    fn wide_tables_fit_the_column() {
        let razao = [(20, 7), (7, 7), (6, 6), (72, 15)];
        // Maximized: natural widths, growing to the full width.
        assert_eq!(table_widths(&razao, 1098.), (vec![174., 76.5, 69., 474.], true));
        // A column narrower than the natural sum: exactly the column; numbers keep their width, text wraps.
        let (w, grow) = table_widths(&razao, 700.);
        assert!(!grow);
        assert!((w.iter().sum::<f32>() - 700.).abs() < 0.01, "{w:?}");
        assert_eq!((w[1], w[2]), (76.5, 69.));
        assert!(w[3] < 474. && w[0] < 174.);
        // Narrower than the longest words: each column at its longest word.
        assert_eq!(table_widths(&razao, 100.), (vec![76.5, 76.5, 69., 136.5], false));
    }

    // Every figure the web page uses is written next to it, and the text is the same guide.
    #[test]
    fn web_guide_is_written_with_its_figures() {
        let dir = std::env::temp_dir().join(format!("nmr5-guia-test-{}", std::process::id()));
        let page = write_web(&dir).unwrap();
        let html = std::fs::read_to_string(&page).unwrap();
        let used: Vec<&str> = html
            .split("src=\"img/")
            .skip(1)
            .map(|s| &s[..s.find('"').unwrap()])
            .collect();
        assert_eq!(used.len(), 11);
        for name in used {
            assert!(dir.join("img").join(name).is_file(), "{name}");
        }
        assert!(html.contains(guide()["title"].as_str().unwrap()));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            file_url(std::path::Path::new(r"C:\a b\g.html")),
            "file:///C:/a%20b/g.html"
        );
        assert_eq!(file_url(std::path::Path::new("/tmp/g.html")), "file:///tmp/g.html");
    }

    #[test]
    fn guide_parses_and_every_figure_exists() {
        let doc = guide();
        assert_eq!(doc["format"], "guia-nmr5/1");
        assert_eq!(doc["title"], "Guia NMR5");
        let sections = doc["sections"].as_array().unwrap();
        assert_eq!(sections.len(), 5);
        let mut blocks = Vec::new();
        all_blocks(&doc["intro"], &mut blocks);
        for section in sections {
            assert!(section["title"].is_string() && section["id"].is_string());
            all_blocks(&section["blocks"], &mut blocks);
        }
        let known = [
            "heading",
            "paragraph",
            "list",
            "formula",
            "quote",
            "callout",
            "table",
            "image",
        ];
        let mut used = Vec::new();
        for block in &blocks {
            let kind = block["type"].as_str().unwrap();
            assert!(known.contains(&kind), "unknown block {kind}");
            if kind == "image" {
                let png2x = block["png2x"].as_str().unwrap();
                let bytes = figure(png2x).unwrap_or_else(|| panic!("{png2x} not embedded"));
                assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{png2x}");
                assert!(block["width"].as_f64().unwrap() > 0. && block["height"].as_f64().unwrap() > 0.);
                let png = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("assets/guia")
                    .join(block["png"].as_str().unwrap());
                assert!(png.is_file(), "{}", png.display());
                used.push(png2x);
            }
        }
        // Every embedded figure is used, each once.
        used.sort_unstable();
        let mut embedded: Vec<&str> = FIGURES.iter().map(|(path, _)| *path).collect();
        embedded.sort_unstable();
        assert_eq!(used, embedded);
        // Colors of every callout kind and table mark exist in the light palette.
        let palette = &doc["palette"];
        for (map, key) in [
            ("callout_color", "info"),
            ("callout_color", "bug"),
            ("mark_color", "no"),
        ] {
            let color = palette[map][key].as_str().unwrap();
            assert!(palette["light"][color]["strong"].is_string(), "{map}.{key}");
        }
        assert_eq!(hex_color(&palette["light"]["text"]), 0x1d232b);
        // The window shows no author byline.
        assert!(!include_str!("guide_window.rs").contains("author"));
    }
}
