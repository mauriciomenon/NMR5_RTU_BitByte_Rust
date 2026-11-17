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

pub fn guide() -> Value {
    serde_json::from_str(GUIDE_JSON).expect("guia.json is valid JSON (tested)")
}

pub fn figure(png2x: &str) -> Option<&'static [u8]> {
    FIGURES.iter().find(|(path, _)| *path == png2x).map(|(_, bytes)| *bytes)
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
