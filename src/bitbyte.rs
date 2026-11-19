//! Digital point converter (SOSTAT): SDRM Section 21 (IEC-870-5 unbalanced), rule 6.1 of AUDITORIA_SOSTAT.md.
//! Same rule, texts and vectors as the Web (canonical, TEXTOS_sostat.md), Python, Java and C++ versions.
//!
//! Internal names are the old ones: `ptno` = BITBYT (IEC address), `bitbyte` = PNTNO (NM point). Only the screen
//! uses BITBYT/PNTNO. Not a strict inverse: BITBYT 0-2047 (analog identity) and the 2WAY block share PNTNO values.

use crate::analog::trim_py;

pub const INVALID_INPUT: &str = "Entrada inválida ou fora das faixas do SDRM.";
pub const ANALOG: &str = "Faixa 0-2047: mesmo número (analógico, SOANLG).";
pub const TWO_WAY: &str = "Bloco 2WAY sem timestamp (Seção 21). Se for analógico (SOANLG): BITBYTE = PNTNO.";
pub const PSEUDO: &str =
    "Faixa de pseudo ponto: BITBYTE 0 nas UTRs padrão. SEMD1, SEMD3 e SEMD4 têm pontos reais aqui.";

// Visible texts of the converter tab (TEXTOS_sostat.md sections 1, 2 and 4; 0.5.0: BITBYTE on screen, accents).
pub const TAB: &str = "Pontos Digitais";
pub const TITLE: &str = "Conversão";
pub const REFERENCE_TITLE: &str = "Referência";
pub const SCOPE_LINE: &str = "SDRM Seção 21 (ABB/Hitachi) e db SCADA NMR5.";
pub const EXCEPTIONS: &str = "Atenção: cálculo não aplicável para SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, pseudo (UTR), \
                              CD-01 (4WAY), ECCANDE e 765kV.";
pub const TO_PNTNO: &str = "BITBYTE \u{2192} PNTNO";
pub const TO_BITBYT: &str = "PNTNO \u{2192} BITBYTE";
pub const CONVERT: &str = "Converter";
pub const RESULT: &str = "Resultado";
pub const NO_NUMBER: &str = "--";
pub const RANGE_TITLE: &str = "Faixas definidas";
/// "S_F" is TeX notation: the screen writes S with a subscript F (start of the BITBYTE range of the row).
pub const RANGE_HEADERS: [&str; 5] = ["Tipo", "S_F", "BITBYTE", "PNTNO", "Equação"];
// Owner 19/11: one short line per equation, all with d = BITBYTE - S_F (RANGE_NOTE), and a dot for thousands. U+2212
// minus, U+00B7 product; "div" (integer division) pairs with "mod" (floor brackets fell back to a font that drew L
// and J). S_F only where an equation uses d.
pub const RANGES: [[&str; 5]; 8] = [
    ["Analógico", "", "0-2.047", "0-2.047", "PNTNO = BITBYTE"],
    [
        "2WAY sem timestamp",
        "10.000",
        "10.000-11.023",
        "0-2.046",
        "PNTNO = 2\u{b7}d",
    ],
    [
        "2WAY com timestamp",
        "15.000",
        "15.000-16.023",
        "2.048-4.094",
        "PNTNO = 2.048 + 2\u{b7}d",
    ],
    [
        "4WAY sem timestamp",
        "20.000",
        "20.000-20.255",
        "4.096-4.599",
        "PNTNO = 4.096 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    [
        "4WAY com timestamp",
        "25.000",
        "25.000-25.255",
        "4.608-5.111",
        "PNTNO = 4.608 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    [
        "LACH sem timestamp",
        "33.000",
        "33.000-33.255",
        "5.120-5.623",
        "PNTNO = 5.120 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    [
        "LACH com timestamp",
        "36.000",
        "36.000-36.255",
        "5.632-6.135",
        "PNTNO = 5.632 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    ["Pseudo ponto", "", "-", "7.000-8.192", "PNTNO \u{2192} BITBYTE é 0"],
];
/// Legend under the table, one line: the definition of d, one tab, an example, two tabs, div and mod.
pub const RANGE_NOTE: [&str; 3] = [
    "d = BITBYTE \u{2212} S_F",
    "(ex.: 4WAY sem timestamp, S_F é 20.000)",
    "div e mod: quociente e resto da divisão inteira.",
];

/// Optional sign and ASCII digits after trimming; -1 for anything else (and for negatives' callers).
pub fn parse_input(text: &str) -> i64 {
    let t = trim_py(text);
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
        return -1;
    }
    // A huge positive number is still a number (out of range), as in Python.
    t.parse().unwrap_or(if t.starts_with('-') { -1 } else { i64::MAX })
}

pub fn bitbyte_from_ptno(text: &str) -> i64 {
    let ptno = parse_input(text);
    match ptno {
        0..=2047 => ptno,
        10000..=11023 => (ptno - 10000) * 2,
        15000..=16023 => (ptno - 15000) * 2 + 2048,
        20000..=20255 => from_ptno_block(ptno, 20000, 4096),
        25000..=25255 => from_ptno_block(ptno, 25000, 4608),
        33000..=33255 => from_ptno_block(ptno, 33000, 5120),
        36000..=36255 => from_ptno_block(ptno, 36000, 5632),
        _ => -1,
    }
}

pub fn ptno_from_bitbyte(text: &str) -> i64 {
    let bitbyte = parse_input(text);
    match bitbyte {
        0..=2047 if bitbyte % 2 == 0 => bitbyte / 2 + 10000,
        2048..=4095 if bitbyte % 2 == 0 => (bitbyte + 27952) / 2,
        4096..=4607 => to_ptno_block(bitbyte, 4096, 20000),
        4608..=5119 => to_ptno_block(bitbyte, 4608, 25000),
        5120..=5631 => to_ptno_block(bitbyte, 5120, 33000),
        5632..=6143 => to_ptno_block(bitbyte, 5632, 36000),
        7000..=8192 => 0,
        _ => -1,
    }
}

/// (result, message, title) as the Python *_result functions.
pub fn bitbyte_from_ptno_result(text: &str) -> (i64, &'static str, &'static str) {
    let ptno = parse_input(text);
    let result = bitbyte_from_ptno(text);
    if result < 0 {
        (-1, INVALID_INPUT, "Erro")
    } else if (0..=2047).contains(&ptno) {
        (result, ANALOG, RESULT)
    } else {
        (result, "", RESULT)
    }
}

pub fn ptno_from_bitbyte_result(text: &str) -> (i64, &'static str, &'static str) {
    let bitbyte = parse_input(text);
    let result = ptno_from_bitbyte(text);
    if result < 0 {
        (-1, INVALID_INPUT, "Erro")
    } else if (0..=2047).contains(&bitbyte) {
        (result, TWO_WAY, RESULT)
    } else if (7000..=8192).contains(&bitbyte) {
        (result, PSEUDO, "Aviso")
    } else {
        (result, "", RESULT)
    }
}

fn from_ptno_block(value: i64, start: i64, offset: i64) -> i64 {
    (value - start) / 8 * 16 + (value - start) % 8 + offset
}

// Only the first 8 NM points of each group of 16 exist.
fn to_ptno_block(value: i64, base: i64, start: i64) -> i64 {
    let d = value - base;
    if d % 16 > 7 { -1 } else { start + d / 16 * 8 + d % 16 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ptno_range_boundaries() {
        for (ptno, expected) in [
            (0, 0),
            (2047, 2047),
            (2048, -1),
            (9999, -1),
            (10000, 0),
            (11023, 2046),
            (11024, -1),
            (15000, 2048),
            (16023, 4094),
            (16024, -1),
            (25000, 4608),
            (25063, 4727),
            (25064, 4736),
            (25255, 5111),
            (25256, -1),
            (36000, 5632),
            (36063, 5751),
            (36064, 5760),
            (36087, 5799),
            (36088, 5808),
            (36095, 5815),
            (36255, 6135),
            (36256, -1),
        ] {
            assert_eq!(bitbyte_from_ptno(&ptno.to_string()), expected, "{ptno}");
        }
    }

    #[test]
    fn bitbyte_range_boundaries() {
        for (bitbyte, expected) in [
            (0, 10000),
            (2046, 11023),
            (2048, 15000),
            (4094, 16023),
            (4095, -1),
            (4096, 20000),
            (4607, -1),
            (4608, 25000),
            (4727, 25063),
            (4728, -1),
            (5751, 36063),
            (5752, -1),
            (5815, 36095),
            (6999, -1),
            (7000, 0),
            (8192, 0),
            (8193, -1),
        ] {
            assert_eq!(ptno_from_bitbyte(&bitbyte.to_string()), expected, "{bitbyte}");
        }
    }

    #[test]
    fn bitbyte_from_ptno_result_messages() {
        assert_eq!(bitbyte_from_ptno_result("0"), (0, ANALOG, "Resultado"));
        assert_eq!(bitbyte_from_ptno_result("2047"), (2047, ANALOG, "Resultado"));
        assert_eq!(bitbyte_from_ptno_result("10000"), (0, "", "Resultado"));
        assert_eq!(bitbyte_from_ptno_result(" 15100 "), (2248, "", "Resultado"));
        assert_eq!(bitbyte_from_ptno_result("36095"), (5815, "", "Resultado"));
        for value in [
            "-1",
            "abc",
            "1.5",
            "",
            "2048",
            "36256",
            " 99999 ",
            "99999999999999999999999",
        ] {
            assert_eq!(
                bitbyte_from_ptno_result(value),
                (-1, INVALID_INPUT, "Erro"),
                "{value:?}"
            );
        }
    }

    #[test]
    fn ptno_from_bitbyte_result_messages() {
        assert_eq!(ptno_from_bitbyte_result("0"), (10000, TWO_WAY, "Resultado"));
        assert_eq!(ptno_from_bitbyte_result("2046"), (11023, TWO_WAY, "Resultado"));
        assert_eq!(ptno_from_bitbyte_result("2048"), (15000, "", "Resultado"));
        assert_eq!(ptno_from_bitbyte_result("4727"), (25063, "", "Resultado"));
        for value in ["-5", "abc", "", "1", "4095", "6999", "8193"] {
            assert_eq!(
                ptno_from_bitbyte_result(value),
                (-1, INVALID_INPUT, "Erro"),
                "{value:?}"
            );
        }
    }

    #[test]
    fn pseudo_point_result_zero_is_not_an_error() {
        for value in ["7000", "7001", "8192"] {
            assert_eq!(ptno_from_bitbyte_result(value), (0, PSEUDO, "Aviso"));
        }
    }

    #[test]
    fn calculo_1_valid_and_invalid() {
        for (ptno, bb) in [
            ("100", 100),
            ("10100", 200),
            ("15100", 2248),
            ("25008", 4624),
            ("36008", 5648),
            ("36088", 5808),
            ("36095", 5815),
        ] {
            assert_eq!(bitbyte_from_ptno(ptno), bb, "{ptno}");
        }
        for value in ["invalid", "-1", "2050", "12000", "20256", "36256", "40000"] {
            assert_eq!(bitbyte_from_ptno(value), -1, "{value}");
        }
    }

    #[test]
    fn calculo_2_valid_and_invalid() {
        for (bb, ptno) in [
            ("0", 10000),
            ("200", 10100),
            ("2046", 11023),
            ("2248", 15100),
            ("4608", 25000),
            ("4624", 25008),
            ("4727", 25063),
            ("5632", 36000),
            ("5648", 36008),
            ("5751", 36063),
            ("5808", 36088),
            ("5815", 36095),
            ("4736", 25064),
            ("5760", 36064),
            ("7000", 0),
        ] {
            assert_eq!(ptno_from_bitbyte(bb), ptno, "{bb}");
        }
        for value in [
            "invalid", "-5", "1", "2047", "2049", "4616", "4728", "5752", "5816", "9000",
        ] {
            assert_eq!(ptno_from_bitbyte(value), -1, "{value}");
        }
    }

    #[test]
    fn trimmed_inputs_and_java_collision() {
        assert_eq!(bitbyte_from_ptno(" 15100 "), 2248);
        assert_eq!(ptno_from_bitbyte("\t2248\n"), 15100);
        // Intentional, as in Java: two PTNO give the same BitByte.
        assert_eq!(bitbyte_from_ptno("100"), 100);
        assert_eq!(bitbyte_from_ptno("10050"), 100);
        assert_eq!(ptno_from_bitbyte("100"), 10050);
    }

    #[test]
    fn input_grammar() {
        for (text, v) in [
            (" 7 ", 7),
            ("\t+5\u{a0}", 5),
            ("-0", 0),
            ("\u{3000} 9 \u{3000}", 9),
            ("\u{2007}8\u{202f}", 8),
        ] {
            assert_eq!(parse_input(text), v, "{text:?}");
        }
        for text in [
            "\u{ff11}\u{ff12}",
            "\u{663}",
            "\u{969}",
            "1 2",
            "1_0",
            "1_000",
            "_12",
            "12_",
            "++1",
            "+-1",
            "--1",
            "1z",
            "",
            " ",
            "+",
            "\u{200b}7",
        ] {
            assert_eq!(parse_input(text), -1, "{text:?}");
            assert_eq!(bitbyte_from_ptno_result(text).2, "Erro");
            assert_eq!(ptno_from_bitbyte_result(text).2, "Erro");
        }
    }

    // AUDITORIA_SOSTAT.md 6.2, every row (-1 = erro).
    #[test]
    fn sostat_vectors_ptno_to_bitbyte() {
        for (ptno, expected) in [
            ("10000", 0),
            ("10001", 2),
            ("10590", 1180),
            ("11023", 2046),
            ("11024", -1),
            ("15000", 2048),
            ("15134", 2316),
            ("16023", 4094),
            ("16024", -1),
            ("20000", 4096),
            ("20007", 4103),
            ("20008", 4112),
            ("20064", 4224),
            ("20255", 4599),
            ("20256", -1),
            ("25000", 4608),
            ("25007", 4615),
            ("25008", 4624),
            ("25063", 4727),
            ("25064", 4736),
            ("25133", 4869),
            ("25143", 4887),
            ("25255", 5111),
            ("25256", -1),
            ("33000", 5120),
            ("33008", 5136),
            ("33255", 5623),
            ("33256", -1),
            ("36000", 5632),
            ("36023", 5671),
            ("36063", 5751),
            ("36064", 5760),
            ("36086", 5798),
            ("36087", 5799),
            ("36088", 5808),
            ("36094", 5814),
            ("36095", 5815),
            ("36255", 6135),
            ("36256", -1),
            ("0", 0),
            ("1", 1),
            ("156", 156),
            ("2047", 2047),
            ("2048", -1),
            ("9999", -1),
            ("40000", -1),
            ("66817", -1),
            ("-1", -1),
            ("abc", -1),
            ("", -1),
        ] {
            assert_eq!(bitbyte_from_ptno(ptno), expected, "{ptno:?}");
            let want = match (expected, parse_input(ptno)) {
                (..=-1, _) => (-1, INVALID_INPUT, "Erro"),
                (_, 0..=2047) => (expected, ANALOG, "Resultado"),
                _ => (expected, "", "Resultado"),
            };
            assert_eq!(bitbyte_from_ptno_result(ptno), want, "{ptno:?}");
        }
    }

    // AUDITORIA_SOSTAT.md 6.3, every row (-1 = erro).
    #[test]
    fn sostat_vectors_bitbyte_to_ptno() {
        for (bitbyte, expected) in [
            ("0", 10000),
            ("2", 10001),
            ("1180", 10590),
            ("2046", 11023),
            ("1", -1),
            ("2047", -1),
            ("2049", -1),
            ("4095", -1),
            ("2048", 15000),
            ("2316", 15134),
            ("4094", 16023),
            ("4096", 20000),
            ("4103", 20007),
            ("4104", -1),
            ("4112", 20008),
            ("4599", 20255),
            ("4600", -1),
            ("4608", 25000),
            ("4615", 25007),
            ("4616", -1),
            ("4624", 25008),
            ("4727", 25063),
            ("4728", -1),
            ("4736", 25064),
            ("4869", 25133),
            ("4887", 25143),
            ("5111", 25255),
            ("5112", -1),
            ("5120", 33000),
            ("5127", 33007),
            ("5128", -1),
            ("5136", 33008),
            ("5623", 33255),
            ("5632", 36000),
            ("5671", 36023),
            ("5751", 36063),
            ("5752", -1),
            ("5760", 36064),
            ("5798", 36086),
            ("5799", 36087),
            ("5808", 36088),
            ("5814", 36094),
            ("5815", 36095),
            ("5816", -1),
            ("6135", 36255),
            ("6136", -1),
            ("6144", -1),
            ("6999", -1),
            ("8193", -1),
        ] {
            assert_eq!(ptno_from_bitbyte(bitbyte), expected, "{bitbyte:?}");
            let want = match (expected, parse_input(bitbyte)) {
                (..=-1, _) => (-1, INVALID_INPUT, "Erro"),
                (_, 0..=2047) => (expected, TWO_WAY, "Resultado"),
                _ => (expected, "", "Resultado"),
            };
            assert_eq!(ptno_from_bitbyte_result(bitbyte), want, "{bitbyte:?}");
        }
        for bitbyte in ["7000", "7934", "8192"] {
            assert_eq!(ptno_from_bitbyte_result(bitbyte), (0, PSEUDO, "Aviso"), "{bitbyte}");
        }
    }

    // TEXTOS_sostat.md (0.5.0 with accents; the spec file follows when the other apps are ported).
    #[test]
    fn spec_texts() {
        assert_eq!(INVALID_INPUT, "Entrada inválida ou fora das faixas do SDRM.");
        assert_eq!(ANALOG, "Faixa 0-2047: mesmo número (analógico, SOANLG).");
        assert_eq!(
            TWO_WAY,
            "Bloco 2WAY sem timestamp (Seção 21). Se for analógico (SOANLG): BITBYTE = PNTNO."
        );
        assert_eq!(ptno_from_bitbyte_result("2"), (10001, TWO_WAY, "Resultado"));
        assert_eq!(
            PSEUDO,
            "Faixa de pseudo ponto: BITBYTE 0 nas UTRs padrão. SEMD1, SEMD3 e SEMD4 têm pontos reais aqui."
        );
        // Owner 2026-11-19: the reference says only these two lines (written, no tooltip).
        assert_eq!(SCOPE_LINE, "SDRM Seção 21 (ABB/Hitachi) e db SCADA NMR5.");
        assert_eq!(
            EXCEPTIONS,
            "Atenção: cálculo não aplicável para SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, pseudo (UTR), CD-01 (4WAY), \
             ECCANDE e 765kV."
        );
        assert_eq!(TO_PNTNO, "BITBYTE → PNTNO");
        assert_eq!(TO_BITBYT, "PNTNO → BITBYTE");
        assert_eq!(RANGES[3][4], "PNTNO = 4.096 + 16·(d div 8) + (d mod 8)");
    }

    // Each written equation, with d = BITBYTE - S_F, gives the converter's answer at both ends; S_F is the start of
    // the BITBYTE range and the PNTNO range written next to it is what those ends give.
    #[test]
    fn written_rules_match_the_converter() {
        let n = |s: &str| -> i64 { s.replace('.', "").parse().unwrap() };
        let eval = |rule: &str, d: i64, b: i64| -> i64 {
            let nums: Vec<i64> = rule
                .replace('.', "")
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|n| n.parse().ok())
                .collect();
            if rule.contains("div") {
                nums[0] + 16 * (d / 8) + d % 8
            } else if rule.contains("2·d") {
                2 * d + if nums.len() > 1 { nums[0] } else { 0 }
            } else {
                b
            }
        };
        for row in &RANGES[..7] {
            let (lo, hi) = row[2].split_once('-').unwrap();
            let (p_lo, p_hi) = row[3].split_once('-').unwrap();
            let uses_d = row[4].contains('d');
            assert_eq!(row[1].is_empty(), !uses_d, "{}", row[0]);
            if uses_d {
                assert_eq!(n(row[1]), n(lo), "{}", row[0]);
            }
            for (b, p) in [(n(lo), n(p_lo)), (n(hi), n(p_hi))] {
                let got = eval(row[4], b - n(lo), b);
                assert_eq!(got, bitbyte_from_ptno(&b.to_string()), "{} {b}", row[0]);
                assert_eq!(got, p, "{} {b}", row[0]);
            }
        }
    }

    // Sweeping -5..9000 in both directions shows only the 5 title + text pairs of TEXTOS_sostat.md section 3.
    #[test]
    fn only_the_five_messages() {
        let mut seen = std::collections::BTreeSet::new();
        for x in -5..=9000_i64 {
            let text = x.to_string();
            for (_, message, title) in [bitbyte_from_ptno_result(&text), ptno_from_bitbyte_result(&text)] {
                seen.insert((title, message));
            }
        }
        let want = [
            ("Aviso", PSEUDO),
            ("Erro", INVALID_INPUT),
            ("Resultado", ""),
            ("Resultado", ANALOG),
            ("Resultado", TWO_WAY),
        ];
        assert_eq!(seen, want.into_iter().collect());
    }

    // No visible text says "PTNO" or "BitByte" (the app name "NMR5 RTU BitByte" is the only exception), and each
    // converter button has its own label.
    #[test]
    fn visible_texts_use_the_database_names() {
        let mut texts = vec![
            INVALID_INPUT,
            ANALOG,
            TWO_WAY,
            PSEUDO,
            TAB,
            TITLE,
            REFERENCE_TITLE,
            SCOPE_LINE,
            EXCEPTIONS,
            TO_PNTNO,
            TO_BITBYT,
            CONVERT,
            RESULT,
            RANGE_TITLE,
            crate::APP_FUNCTION,
        ];
        texts.extend(RANGE_NOTE);
        texts.extend(RANGE_HEADERS);
        texts.extend(RANGES.iter().flatten());
        for text in texts {
            let text = text.replace("NMR5 RTU BitByte", "");
            assert!(!text.contains("PTNO") && !text.contains("BitByte"), "{text}");
            // 0.5.0: the screen says BITBYTE, never the bare database column BITBYT.
            assert!(!text.replace("BITBYTE", "").contains("BITBYT"), "{text}");
        }
        // String literals of the screen code: none with the old names (the tab and buttons come from here).
        // No lecturing hints or copyright line on screen either (REGRA_VISUAL.md).
        let hints = [
            "recalcula",
            "verifique",
            "confira",
            "lembre",
            "Com/sem",
            "clique",
            "Copyright",
            "eng.",
            // Arrows on screen are U+2192, never "->" (REGRA_VISUAL.md).
            "->",
            "eng = ",
        ];
        for source in [
            include_str!("main.rs"),
            include_str!("about.rs"),
            include_str!("notice.rs"),
            include_str!("display.rs").split("#[cfg(test)]").next().unwrap(),
            include_str!("chart.rs"),
            include_str!("data.rs"),
            include_str!("bitbyte.rs").split("#[cfg(test)]").next().unwrap(),
        ] {
            for literal in source.split('"').skip(1).step_by(2) {
                // The app name and the repository name (help link) are the only allowed "BitByte".
                let literal = literal.replace("NMR5 RTU BitByte", "").replace("NMR5_RTU_BitByte", "");
                assert!(!literal.contains("PTNO") && !literal.contains("BitByte"), "{literal}");
                assert!(hints.iter().all(|h| !literal.contains(h)), "{literal}");
            }
        }
    }

    // The rule of 0.2.0, kept only to prove that no answer that was a number changed.
    fn old_bitbyte_from_ptno(ptno: i64) -> i64 {
        match ptno {
            0..=2047 => ptno,
            10000..=11023 => (ptno - 10000) * 2,
            15000..=16023 => (ptno - 15000) * 2 + 2048,
            25000..=25063 => (ptno - 25000) / 8 * 16 + (ptno - 25000) % 8 + 4608,
            36000..=36063 => (ptno - 36000) / 8 * 16 + (ptno - 36000) % 8 + 5632,
            36088..=36095 => ptno - 36088 + 5808,
            _ => -1,
        }
    }

    fn old_ptno_from_bitbyte(bitbyte: i64) -> i64 {
        let block = |start: i64, offset: i64| {
            if (bitbyte - start) % 16 > 7 {
                -1
            } else {
                bitbyte + offset - 8 * ((bitbyte - start) / 16)
            }
        };
        match bitbyte {
            0..=2047 if bitbyte % 2 == 0 => bitbyte / 2 + 10000,
            2048..=4095 if bitbyte % 2 == 0 => (bitbyte + 27952) / 2,
            4608..=4727 => block(4608, 20392),
            5632..=5751 => block(5632, 30368),
            5808..=5815 => 36088 + (bitbyte - 5808),
            7000..=8192 => 0,
            _ => -1,
        }
    }

    #[test]
    fn non_regression_sweep_against_the_old_rule() {
        let (mut new_forward, mut new_reverse) = (0, 0);
        for x in -5..=70000_i64 {
            let text = x.to_string();
            let (old, new) = (old_bitbyte_from_ptno(x), bitbyte_from_ptno(&text));
            if old >= 0 {
                assert_eq!(new, old, "PTNO {x}");
            } else if new >= 0 {
                new_forward += 1;
            }
            let (old, new) = (old_ptno_from_bitbyte(x), ptno_from_bitbyte(&text));
            if old >= 0 {
                assert_eq!(new, old, "BitByte {x}");
            } else if new >= 0 {
                new_reverse += 1;
            }
        }
        // Audit E1: 888 inputs in each direction go from error to a number.
        assert_eq!((new_forward, new_reverse), (888, 888));
    }

    #[test]
    fn round_trip_of_every_block_address() {
        let mut count = 0;
        for (start, end) in [
            (10000, 11023),
            (15000, 16023),
            (20000, 20255),
            (25000, 25255),
            (33000, 33255),
            (36000, 36255),
        ] {
            for x in start..=end {
                let bitbyte = bitbyte_from_ptno(&x.to_string());
                assert_eq!(ptno_from_bitbyte(&bitbyte.to_string()), x, "{x}");
                count += 1;
            }
        }
        assert_eq!(count, 3072);
    }
}
