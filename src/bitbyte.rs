//! Digital point converter (SOSTAT): SDRM Section 21 (IEC-870-5 unbalanced), rule 6.1 of AUDITORIA_SOSTAT.md.
//! Same rule, texts and vectors as the Web (canonical, TEXTOS_sostat.md), Python, Java and C++ versions.
//!
//! BITBYTE is the IEC address (database column BITBYT), PNTNO the Network Manager point. Not a strict inverse:
//! BITBYTE 0-2047 (analog identity) and the 2WAY block share PNTNO values.

use crate::analog::trim_py;

/// The only message of the converter (owner 20/11: no informative texts, a short error only).
pub const INVALID_INPUT: &str = "Entrada inválida.";

// Visible texts of the converter tab (TEXTOS_sostat.md sections 1, 2 and 4; 0.5.0: BITBYTE on screen, accents).
pub const TAB: &str = "Pontos Digitais";
pub const TITLE: &str = "Conversão";
pub const REFERENCE_TITLE: &str = "Referência";
pub const SCOPE_LINE: &str = "Fonte: SDRM Seção 21 (ABB/Hitachi) e database SCADA NMR5.";
pub const EXCEPTIONS: &str = "Atenção: cálculo não aplicável para SEMD1, SEMD3, SEMD4, CAG60, UTRCLP, pseudo (UTR), \
                              CD-01 (4WAY), ECCANDE e 765kV.";
pub const TO_PNTNO: &str = "BITBYTE \u{2192} PNTNO";
pub const TO_BITBYT: &str = "PNTNO \u{2192} BITBYTE";
pub const CONVERT: &str = "Converter";
/// In place of a number that does not exist: the converter result of an invalid input, a count outside 16 bits.
pub const NO_VALUE: &str = "--";
pub const RANGE_TITLE: &str = "Faixas definidas";
/// "S_F" is TeX notation: the screen writes S with a subscript F (start of the BITBYTE range of the row).
pub const RANGE_HEADERS: [&str; 5] = ["Tipo", "S_F", "BITBYTE", "PNTNO", "Equação"];
/// Column of the equations in RANGE_HEADERS and RANGES.
pub const EQUATION: usize = 4;
// Owner 19/11: one short line per equation, all with d = BITBYTE - S_F (RANGE_NOTE); 20/11: no dot for thousands
// (confusing). U+2212 minus, U+00B7 product; "div" (integer division) pairs with "mod" (floor brackets fell back to a font that drew L
// and J). S_F only where an equation uses d.
pub const RANGES: [[&str; 5]; 8] = [
    ["Analógico", "", "0-2047", "0-2047", "PNTNO = BITBYTE"],
    [
        "2WAY sem timestamp",
        "10000",
        "10000-11023",
        "0-2046",
        "PNTNO = 2\u{b7}d",
    ],
    [
        "2WAY com timestamp",
        "15000",
        "15000-16023",
        "2048-4094",
        "PNTNO = 2048 + 2\u{b7}d",
    ],
    [
        "4WAY sem timestamp",
        "20000",
        "20000-20255",
        "4096-4599",
        "PNTNO = 4096 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    [
        "4WAY com timestamp",
        "25000",
        "25000-25255",
        "4608-5111",
        "PNTNO = 4608 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    [
        "LACH sem timestamp",
        "33000",
        "33000-33255",
        "5120-5623",
        "PNTNO = 5120 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    [
        "LACH com timestamp",
        "36000",
        "36000-36255",
        "5632-6135",
        "PNTNO = 5632 + 16\u{b7}(d div 8) + (d mod 8)",
    ],
    ["Pseudoponto", "", "-", "7000-8192", "PNTNO \u{2192} BITBYTE é 0"],
];
/// Legend under the table, one line: d with its example, a wide gap (about 5 tabs), div and mod.
pub const RANGE_NOTE: [&str; 2] = [
    "Legenda: d = BITBYTE \u{2212} S_F  (Exemplo: no 4WAY sem timestamp S_F é 20000)",
    "div e mod: quociente e resto da divisão inteira.",
];

/// (first BITBYTE, last BITBYTE, first PNTNO) of the 1-bit blocks, SDRM 21.4 a: 2WAY without and with timestamp.
pub const ONE_BIT_BLOCKS: [(i64, i64, i64); 2] = [(10000, 11023, 0), (15000, 16023, 2048)];
/// The same for the 2-bit blocks, SDRM 21.4 b/c: 4WAY and LACH, without and with timestamp; 8 BITBYTE per group of
/// 16 PNTNO.
pub const TWO_BIT_BLOCKS: [(i64, i64, i64); 4] = [
    (20000, 20255, 4096),
    (25000, 25255, 4608),
    (33000, 33255, 5120),
    (36000, 36255, 5632),
];

/// A conversion of a typed number; None when it gives no number.
pub type Conversion = fn(&str) -> Option<i64>;

/// The two directions of the converter, in the order on screen: (label, conversion).
pub const DIRECTIONS: [(&str, Conversion); 2] = [(TO_PNTNO, pntno_from_bitbyte), (TO_BITBYT, bitbyte_from_pntno)];

/// Optional sign and ASCII digits after trimming; None for anything else (and for a number past i64).
pub fn parse_input(text: &str) -> Option<i64> {
    let t = trim_py(text);
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    t.parse().ok()
}

/// PNTNO of a typed BITBYTE; None for an invalid input or an address outside the blocks.
pub fn pntno_from_bitbyte(text: &str) -> Option<i64> {
    let bitbyte = parse_input(text)?;
    // (offset in the block, first PNTNO) of the block holding the address.
    let inside =
        |&(first, last, pntno): &(i64, i64, i64)| (first..=last).contains(&bitbyte).then_some((bitbyte - first, pntno));
    if (0..=2047).contains(&bitbyte) {
        return Some(bitbyte);
    }
    ONE_BIT_BLOCKS
        .iter()
        .find_map(inside)
        .map(|(d, pntno)| pntno + 2 * d)
        .or_else(|| {
            TWO_BIT_BLOCKS
                .iter()
                .find_map(inside)
                .map(|(d, pntno)| pntno + 16 * (d / 8) + d % 8)
        })
}

/// BITBYTE of a typed PNTNO; 0 for a pseudo point (7000-8192); None for an invalid input or a PNTNO no address
/// gives (odd in a 1-bit block, the last 8 of each group of 16 in a 2-bit block).
pub fn bitbyte_from_pntno(text: &str) -> Option<i64> {
    let pntno = parse_input(text)?;
    // Every block spans two PNTNO per address: (offset in its PNTNO range, first BITBYTE).
    let inside = |&(first, last, base): &(i64, i64, i64)| {
        (base..base + 2 * (last - first + 1))
            .contains(&pntno)
            .then_some((pntno - base, first))
    };
    if let Some((d, first)) = ONE_BIT_BLOCKS.iter().find_map(inside) {
        return (d % 2 == 0).then_some(first + d / 2);
    }
    if let Some((d, first)) = TWO_BIT_BLOCKS.iter().find_map(inside) {
        // Only the first 8 NM points of each group of 16 exist.
        return (d % 16 <= 7).then_some(first + d / 16 * 8 + d % 16);
    }
    (7000..=8192).contains(&pntno).then_some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Cases the audit vectors and the grammar below do not hold.
    #[test]
    fn trimmed_inputs_and_java_collision() {
        assert_eq!(pntno_from_bitbyte(" 15100 "), Some(2248));
        assert_eq!(bitbyte_from_pntno("\t2248\n"), Some(15100));
        // Intentional, as in Java: two BITBYTE give the same PNTNO.
        assert_eq!(pntno_from_bitbyte("100"), Some(100));
        assert_eq!(pntno_from_bitbyte("10050"), Some(100));
        assert_eq!(bitbyte_from_pntno("100"), Some(10050));
        for text in ["1.5", " 99999 ", "99999999999999999999999"] {
            assert_eq!(pntno_from_bitbyte(text), None, "{text:?}");
        }
        assert_eq!(bitbyte_from_pntno("-5"), None);
        // Pseudo point range: 0 is a result, not an error.
        assert_eq!(bitbyte_from_pntno("7001"), Some(0));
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
            assert_eq!(parse_input(text), Some(v), "{text:?}");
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
            assert_eq!(parse_input(text), None, "{text:?}");
            assert_eq!(pntno_from_bitbyte(text), None, "{text:?}");
            assert_eq!(bitbyte_from_pntno(text), None, "{text:?}");
        }
    }

    // AUDITORIA_SOSTAT.md 6.2 (BITBYT -> PNTNO), every row (-1 = erro).
    #[test]
    fn sostat_vectors_bitbyte_to_pntno() {
        for (bitbyte, expected) in [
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
            // Not in the audit table; kept from the range tests these lists replaced.
            ("10100", 200),
            ("36008", 5648),
            ("2050", -1),
            ("12000", -1),
        ] {
            assert_eq!(
                pntno_from_bitbyte(bitbyte),
                (expected >= 0).then_some(expected),
                "{bitbyte:?}"
            );
        }
    }

    // AUDITORIA_SOSTAT.md 6.3 (PNTNO -> BITBYT), every row (-1 = erro).
    #[test]
    fn sostat_vectors_pntno_to_bitbyte() {
        for (pntno, expected) in [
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
            // Not in the audit table; kept from the range tests these lists replaced.
            ("200", 10100),
            ("5648", 36008),
            ("4607", -1),
            ("9000", -1),
        ] {
            assert_eq!(
                bitbyte_from_pntno(pntno),
                (expected >= 0).then_some(expected),
                "{pntno:?}"
            );
        }
        for pntno in ["7000", "7934", "8192"] {
            assert_eq!(bitbyte_from_pntno(pntno), Some(0), "{pntno}");
        }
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
            let uses_d = row[EQUATION].contains('d');
            assert_eq!(row[1].is_empty(), !uses_d, "{}", row[0]);
            if uses_d {
                assert_eq!(n(row[1]), n(lo), "{}", row[0]);
            }
            for (b, p) in [(n(lo), n(p_lo)), (n(hi), n(p_hi))] {
                let got = eval(row[EQUATION], b - n(lo), b);
                assert_eq!(Some(got), pntno_from_bitbyte(&b.to_string()), "{} {b}", row[0]);
                assert_eq!(got, p, "{} {b}", row[0]);
            }
        }
    }

    // No visible text says "PTNO" or "BitByte" (the app name "NMR5 RTU BitByte" is the only exception), and each
    // converter button has its own label.
    #[test]
    fn visible_texts_use_the_database_names() {
        let mut texts = vec![
            INVALID_INPUT,
            TAB,
            TITLE,
            REFERENCE_TITLE,
            SCOPE_LINE,
            EXCEPTIONS,
            TO_PNTNO,
            TO_BITBYT,
            CONVERT,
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
            include_str!("analog.rs").split("#[cfg(test)]").next().unwrap(),
            include_str!("guide_window.rs"),
            include_str!("theme.rs").split("#[cfg(test)]").next().unwrap(),
            include_str!("search.rs").split("#[cfg(test)]").next().unwrap(),
        ] {
            for literal in source.split('"').skip(1).step_by(2) {
                // The app name and the repository name (help link) are the only allowed "BitByte".
                let literal = literal.replace("NMR5 RTU BitByte", "").replace("NMR5_RTU_BitByte", "");
                assert!(!literal.contains("PTNO") && !literal.contains("BitByte"), "{literal}");
                assert!(hints.iter().all(|h| !literal.contains(h)), "{literal}");
            }
        }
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
                let pntno = pntno_from_bitbyte(&x.to_string()).unwrap();
                assert_eq!(bitbyte_from_pntno(&pntno.to_string()), Some(x), "{x}");
                count += 1;
            }
        }
        assert_eq!(count, 3072);
    }
}
