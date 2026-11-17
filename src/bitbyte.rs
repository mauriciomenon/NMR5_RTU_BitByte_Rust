//! BitByte <-> PTNO, port of the Python bitbyte_logic.py (Java-compatible).
//!
//! The original Java utility is not a strict inverse for every value: SOSTAT identity points and 2WAY no
//! timestamp points share part of the BitByte space, so the reverse conversion follows the Java behavior.

use crate::analog::trim_py;

pub const INVALID_INPUT: &str = "Entrada invalida";
pub const OUT_OF_RANGE: &str = "Entrada fora dos intervalos validos";
pub const SOSTAT: &str = "Calculadora para SOSTAT, verifique a SOANLG para pontos analogicos";
pub const TWO_WAY: &str = "2WAY sem timestamp, verificar se e analogico";
pub const PSEUDO: &str = "PseudoPoint retorna PTNO 0";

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
        25000..=25063 => from_ptno_block(ptno, 25000, 4608),
        36000..=36063 => from_ptno_block(ptno, 36000, 5632),
        36088..=36095 => from_ptno_block(ptno, 36088, 5808),
        _ => -1,
    }
}

pub fn ptno_from_bitbyte(text: &str) -> i64 {
    let bitbyte = parse_input(text);
    match bitbyte {
        0..=2047 if bitbyte % 2 == 0 => bitbyte / 2 + 10000,
        2048..=4095 if bitbyte % 2 == 0 => (bitbyte + 27952) / 2,
        4608..=4727 => to_ptno_block(bitbyte, 4608, 20392),
        5632..=5751 => to_ptno_block(bitbyte, 5632, 30368),
        5808..=5815 => 36088 + (bitbyte - 5808),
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

fn to_ptno_block(value: i64, start: i64, offset: i64) -> i64 {
    if (value - start) % 16 > 7 {
        return -1;
    }
    value + offset - 8 * ((value - start) / 16)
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
            (25064, -1),
            (36000, 5632),
            (36063, 5751),
            (36064, -1),
            (36087, -1),
            (36088, 5808),
            (36095, 5815),
            (36096, -1),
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
            (4096, -1),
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
        for value in ["2048", "36087", " 99999 ", "99999999999999999999999"] {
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
        for value in ["invalid", "-1", "2050", "12000", "20000", "36070", "40000"] {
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
            ("7000", 0),
        ] {
            assert_eq!(ptno_from_bitbyte(bb), ptno, "{bb}");
        }
        for value in [
            "invalid", "-5", "1", "2047", "2049", "4616", "4736", "5760", "5816", "9000",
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
}
