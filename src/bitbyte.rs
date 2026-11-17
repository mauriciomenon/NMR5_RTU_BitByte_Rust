//! BitByte <-> PTNO for digital points (SOSTAT): SDRM Section 21 (IEC-870-5 unbalanced), rule 6.1 of
//! AUDITORIA_SOSTAT.md. Same rule, texts and vectors as the Web (canonical), Python, Java and C++ versions.
//!
//! The app field "PTNO" is the IEC address (database column BITBYT); "BitByte" is the NM point (column PNTNO).
//! Not a strict inverse: PTNO 0-2047 (analog identity) and the 2WAY block share part of the BitByte space.

use crate::analog::trim_py;

pub const INVALID_INPUT: &str = "Entrada invalida";
pub const OUT_OF_RANGE: &str = "Entrada fora dos intervalos validos";
pub const SOSTAT: &str = "Calculadora para SOSTAT, verifique a SOANLG para pontos analogicos";
pub const TWO_WAY: &str = "2WAY sem timestamp (Secao 21)";
pub const PSEUDO: &str = "Faixa de pseudo ponto (7000-8192): nas UTRs padrao nao ha endereco IEC (BITBYT = 0). SEMD1, \
                          SEMD3 e SEMD4 tem pontos reais nesta faixa: consultar o banco.";
/// Fixed note shown under the converter: which RTUs the rule is valid for.
pub const SCOPE_NOTE: &str = "Regra da Secao 21 do SDRM (IEC-870-5 nao balanceado). Vale para as UTRs padrao. Nao vale \
                              para SEMD1, SEMD3, SEMD4, CAG60 e UTRCLP (numeracao propria: consultar o banco), nem \
                              para UTRs pseudo (CCR*, UTRRTC*, UTRDTS*, UTRCMD, UTRDUP, UTRIDB, UTRIBCAL, AGC*, \
                              STAUTR: BITBYT = 0). Nas UTRs CD01, ECCANDE (em parte), 765kV-P e 765kV-A os pontos \
                              4WAY usam PNTNO = 4096 + 2 x (BITBYT - 25000).";
pub const PTNO_LABEL: &str = "PTNO (endereco IEC = BITBYT no banco)";
pub const BITBYTE_LABEL: &str = "BitByte (ponto NM = PNTNO no banco)";
pub const TIMESTAMP_NOTE: &str =
    "Com/sem timestamp (pelo bloco do endereco; o tipo de SOE real esta no banco, SOETYP).";
/// Ranges shown on screen: type, PTNO (IEC address), BitByte (NM point), rule.
pub const RANGE_HEADERS: [&str; 4] = ["Tipo", "PTNO (BITBYT)", "BitByte (PNTNO)", "Regra"];
pub const RANGES: [[&str; 4]; 7] = [
    [
        "2WAY sem timestamp",
        "10000-11023",
        "0-2046",
        "(PTNO - 10000) x 2; so BitByte par",
    ],
    [
        "2WAY com timestamp",
        "15000-16023",
        "2048-4094",
        "(PTNO - 15000) x 2 + 2048; so BitByte par",
    ],
    [
        "4WAY sem timestamp",
        "20000-20255",
        "4096-4599",
        "8 pontos a cada 16 BitBytes (restos 0 a 7)",
    ],
    [
        "4WAY com timestamp",
        "25000-25255",
        "4608-5111",
        "8 pontos a cada 16 BitBytes (restos 0 a 7)",
    ],
    [
        "LATCH sem timestamp",
        "33000-33255",
        "5120-5623",
        "8 pontos a cada 16 BitBytes (restos 0 a 7)",
    ],
    [
        "LATCH com timestamp",
        "36000-36255",
        "5632-6135",
        "8 pontos a cada 16 BitBytes (restos 0 a 7)",
    ],
    ["Pseudo ponto", "-", "7000-8192", "BitByte -> PTNO retorna 0"],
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
        (-1, error_message(ptno), "Erro")
    } else if (0..=2047).contains(&ptno) {
        (result, SOSTAT, "SOSTAT")
    } else {
        (result, "", "Resultado")
    }
}

pub fn ptno_from_bitbyte_result(text: &str) -> (i64, &'static str, &'static str) {
    let bitbyte = parse_input(text);
    let result = ptno_from_bitbyte(text);
    if result < 0 {
        (-1, error_message(bitbyte), "Erro")
    } else if (0..=2047).contains(&bitbyte) {
        (result, TWO_WAY, "Resultado")
    } else if (7000..=8192).contains(&bitbyte) {
        (result, PSEUDO, "Atencao")
    } else {
        (result, "", "Resultado")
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

// A negative number is an invalid input, like text.
fn error_message(parsed: i64) -> &'static str {
    if parsed < 0 { INVALID_INPUT } else { OUT_OF_RANGE }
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
        assert_eq!(bitbyte_from_ptno_result("0"), (0, SOSTAT, "SOSTAT"));
        assert_eq!(bitbyte_from_ptno_result("2047"), (2047, SOSTAT, "SOSTAT"));
        assert_eq!(bitbyte_from_ptno_result("10000"), (0, "", "Resultado"));
        assert_eq!(bitbyte_from_ptno_result(" 15100 "), (2248, "", "Resultado"));
        assert_eq!(bitbyte_from_ptno_result("36095"), (5815, "", "Resultado"));
        for value in ["-1", "abc", "1.5", ""] {
            assert_eq!(
                bitbyte_from_ptno_result(value),
                (-1, INVALID_INPUT, "Erro"),
                "{value:?}"
            );
        }
        for value in ["2048", "36256", " 99999 ", "99999999999999999999999"] {
            assert_eq!(bitbyte_from_ptno_result(value), (-1, OUT_OF_RANGE, "Erro"), "{value:?}");
        }
    }

    #[test]
    fn ptno_from_bitbyte_result_messages() {
        assert_eq!(ptno_from_bitbyte_result("0"), (10000, TWO_WAY, "Resultado"));
        assert_eq!(ptno_from_bitbyte_result("2046"), (11023, TWO_WAY, "Resultado"));
        assert_eq!(ptno_from_bitbyte_result("2048"), (15000, "", "Resultado"));
        assert_eq!(ptno_from_bitbyte_result("4727"), (25063, "", "Resultado"));
        for value in ["-5", "abc", ""] {
            assert_eq!(
                ptno_from_bitbyte_result(value),
                (-1, INVALID_INPUT, "Erro"),
                "{value:?}"
            );
        }
        for value in ["1", "4095", "6999", "8193"] {
            assert_eq!(ptno_from_bitbyte_result(value), (-1, OUT_OF_RANGE, "Erro"), "{value:?}");
        }
    }

    #[test]
    fn pseudo_point_result_zero_is_not_an_error() {
        for value in ["7000", "7001", "8192"] {
            assert_eq!(ptno_from_bitbyte_result(value), (0, PSEUDO, "Atencao"));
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
            let (value, message, title) = bitbyte_from_ptno_result(ptno);
            assert_eq!(value, expected, "{ptno:?}");
            assert_eq!(title == "Erro", expected < 0, "{ptno:?}");
            assert_eq!(
                message.is_empty(),
                expected >= 0 && parse_input(ptno) > 2047,
                "{ptno:?}"
            );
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
            assert_eq!(
                ptno_from_bitbyte_result(bitbyte).2 == "Erro",
                expected < 0,
                "{bitbyte:?}"
            );
        }
        for bitbyte in ["7000", "7934", "8192"] {
            assert_eq!(ptno_from_bitbyte_result(bitbyte), (0, PSEUDO, "Atencao"), "{bitbyte}");
        }
        assert_eq!(ptno_from_bitbyte_result("1180"), (10590, TWO_WAY, "Resultado"));
    }

    #[test]
    fn spec_texts() {
        assert_eq!(TWO_WAY, "2WAY sem timestamp (Secao 21)");
        assert_eq!(
            PSEUDO,
            "Faixa de pseudo ponto (7000-8192): nas UTRs padrao nao ha endereco IEC (BITBYT = 0). SEMD1, SEMD3 e \
             SEMD4 tem pontos reais nesta faixa: consultar o banco."
        );
        let scope = [
            "Regra da Secao 21 do SDRM (IEC-870-5 nao balanceado).",
            "Vale para as UTRs padrao.",
            "Nao vale para SEMD1, SEMD3, SEMD4, CAG60 e UTRCLP (numeracao propria: consultar o banco),",
            "nem para UTRs pseudo (CCR*, UTRRTC*, UTRDTS*, UTRCMD, UTRDUP, UTRIDB, UTRIBCAL, AGC*, STAUTR: BITBYT = 0).",
            "Nas UTRs CD01, ECCANDE (em parte), 765kV-P e 765kV-A os pontos 4WAY usam PNTNO = 4096 + 2 x (BITBYT - 25000).",
        ];
        assert_eq!(SCOPE_NOTE, scope.join(" "));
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
