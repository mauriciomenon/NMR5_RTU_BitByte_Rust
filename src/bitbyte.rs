//! Digital point converter (SOSTAT): SDRM Section 21 (IEC-870-5 unbalanced), rule 6.1 of AUDITORIA_SOSTAT.md.
//! Same rule, texts and vectors as the Web (canonical, TEXTOS_sostat.md), Python, Java and C++ versions.
//!
//! Internal names are the old ones: `ptno` = BITBYT (IEC address), `bitbyte` = PNTNO (NM point). Only the screen
//! uses BITBYT/PNTNO. Not a strict inverse: BITBYT 0-2047 (analog identity) and the 2WAY block share PNTNO values.

use crate::analog::trim_py;

pub const INVALID_INPUT: &str = "Entrada invalida ou fora das faixas do SDRM.";
pub const ANALOG: &str = "Faixa 0-2047: mesmo numero (analogico, SOANLG).";
pub const TWO_WAY: &str = "Bloco 2WAY sem timestamp (Secao 21). Se for analogico (SOANLG): BITBYT = PNTNO.";
pub const PSEUDO: &str = "Faixa de pseudo ponto: BITBYT 0 nas UTRs padrao. SEMD1, SEMD3 e SEMD4 tem pontos reais aqui.";

// Visible texts of the converter tab (TEXTOS_sostat.md sections 1, 2 and 4).
pub const TAB: &str = "Conversor BITBYT/PNTNO";
pub const TITLE: &str = "Conversao de Pontos SCADA";
pub const SCOPE_LINE: &str = "Regra do SDRM Secao 21. Para um ponto especifico, o banco e a referencia.";
pub const SCOPE_TIP: &str = "Excecoes: SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, UTRs pseudo e 4WAY de CD01, ECCANDE e 765kV. \
Ha pontos divergentes tambem em UTRs padrao (ex.: UTR670-1).";
pub const FIELD_LABEL: &str = "BITBYT (endereco IEC) ou PNTNO (ponto NM)";
pub const TO_PNTNO: &str = "BITBYT \u{2192} PNTNO";
pub const TO_PNTNO_TIP: &str = "Numero digitado = BITBYT (endereco IEC). Atalho: Enter";
pub const TO_BITBYT: &str = "PNTNO \u{2192} BITBYT";
pub const TO_BITBYT_TIP: &str = "Numero digitado = PNTNO (ponto NM)";
pub const CLEAR: &str = "Limpar";
pub const RESULT: &str = "Resultado";
pub const NO_NUMBER: &str = "--";
pub const RANGE_TITLE: &str = "Faixas aceitas pelo conversor";
pub const RANGE_HEADERS: [&str; 4] = ["Tipo", "BITBYT (endereco IEC)", "PNTNO (ponto NM)", "Regra"];
pub const RANGES: [[&str; 4]; 8] = [
    [
        "Analogico",
        "0-2047",
        "0-2047",
        "PNTNO = BITBYT (so BITBYT \u{2192} PNTNO)",
    ],
    [
        "2WAY sem timestamp",
        "10000-11023",
        "0-2046",
        "PNTNO = (BITBYT - 10000) x 2",
    ],
    [
        "2WAY com timestamp",
        "15000-16023",
        "2048-4094",
        "PNTNO = (BITBYT - 15000) x 2 + 2048",
    ],
    [
        "4WAY sem timestamp",
        "20000-20255",
        "4096-4599",
        "d = BITBYT - 20000; PNTNO = int(d/8) x 16 + d mod 8 + 4096",
    ],
    [
        "4WAY com timestamp",
        "25000-25255",
        "4608-5111",
        "d = BITBYT - 25000; PNTNO = int(d/8) x 16 + d mod 8 + 4608",
    ],
    [
        "LACH sem timestamp",
        "33000-33255",
        "5120-5623",
        "d = BITBYT - 33000; PNTNO = int(d/8) x 16 + d mod 8 + 5120",
    ],
    [
        "LACH com timestamp",
        "36000-36255",
        "5632-6135",
        "d = BITBYT - 36000; PNTNO = int(d/8) x 16 + d mod 8 + 5632",
    ],
    ["Pseudo ponto", "-", "7000-8192", "PNTNO \u{2192} BITBYT da 0"],
];

/// Label over the result: "Resultado" when there is no number, else e.g. "PNTNO do BITBYT 36086".
pub fn result_label(text: &str, to_pntno: bool, value: i64) -> String {
    match (value < 0, to_pntno) {
        (true, _) => RESULT.into(),
        (false, true) => format!("PNTNO do BITBYT {}", trim_py(text)),
        (false, false) => format!("BITBYT do PNTNO {}", trim_py(text)),
    }
}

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
    fn result_label_names_the_direction() {
        assert_eq!(result_label(" 36086 ", true, 5798), "PNTNO do BITBYT 36086");
        assert_eq!(result_label("5798", false, 36086), "BITBYT do PNTNO 5798");
        assert_eq!(result_label("abc", true, -1), "Resultado");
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

    // TEXTOS_sostat.md, copied character by character.
    #[test]
    fn spec_texts() {
        assert_eq!(INVALID_INPUT, "Entrada invalida ou fora das faixas do SDRM.");
        assert_eq!(ANALOG, "Faixa 0-2047: mesmo numero (analogico, SOANLG).");
        assert_eq!(
            TWO_WAY,
            "Bloco 2WAY sem timestamp (Secao 21). Se for analogico (SOANLG): BITBYT = PNTNO."
        );
        assert_eq!(ptno_from_bitbyte_result("2"), (10001, TWO_WAY, "Resultado"));
        assert_eq!(
            PSEUDO,
            "Faixa de pseudo ponto: BITBYT 0 nas UTRs padrao. SEMD1, SEMD3 e SEMD4 tem pontos reais aqui."
        );
        assert_eq!(
            SCOPE_LINE,
            "Regra do SDRM Secao 21. Para um ponto especifico, o banco e a referencia."
        );
        assert_eq!(
            SCOPE_TIP,
            "Excecoes: SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, UTRs pseudo e 4WAY de CD01, ECCANDE e 765kV. \
             Ha pontos divergentes tambem em UTRs padrao (ex.: UTR670-1)."
        );
        assert_eq!(TO_PNTNO, "BITBYT → PNTNO");
        assert_eq!(TO_BITBYT, "PNTNO → BITBYT");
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
            SCOPE_LINE,
            SCOPE_TIP,
            FIELD_LABEL,
            TO_PNTNO,
            TO_PNTNO_TIP,
            TO_BITBYT,
            TO_BITBYT_TIP,
            CLEAR,
            RESULT,
            RANGE_TITLE,
            crate::APP_FUNCTION,
        ];
        texts.extend(RANGE_HEADERS);
        texts.extend(RANGES.iter().flatten());
        let labels = [result_label("1", true, 1), result_label("1", false, 1)];
        for text in texts.iter().copied().chain(labels.iter().map(String::as_str)) {
            let text = text.replace("NMR5 RTU BitByte", "");
            assert!(!text.contains("PTNO") && !text.contains("BitByte"), "{text}");
        }
        let buttons = [TO_PNTNO, TO_BITBYT, CLEAR];
        assert_eq!(buttons.iter().collect::<std::collections::HashSet<_>>().len(), 3);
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
