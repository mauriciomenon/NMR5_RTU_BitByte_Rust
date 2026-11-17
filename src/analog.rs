//! NMR5 analog calculator (no GPUI here, so `cargo test` covers all of it).
//!
//! SCADA NMR5 rule (spreadsheet "Escala de conversao entre a UTR e o SCADA", Plan1):
//!   eng = BIAS + (SCALE - BIAS) * INT16 / 32767, SCALE = engineering value at INT16 32767.
//!   4-20 mA: BIAS = (5*min - max) / 4, SCALE = max.   0-20 mA: BIAS = min, SCALE = max.
//! For both transducers the current follows from the same line: mA = 20 * (eng - BIAS) / (SCALE - BIAS).

pub const RAW_MIN: i64 = -32768;
pub const RAW_MAX: i64 = 32767;
const FULL_SCALE_MA: f64 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transducer {
    Ma0To20,
    Ma4To20,
}

impl Transducer {
    pub fn label(self) -> &'static str {
        match self {
            Transducer::Ma0To20 => "0-20 mA",
            Transducer::Ma4To20 => "4-20 mA",
        }
    }
    fn low_ma(self) -> f64 {
        match self {
            Transducer::Ma0To20 => 0.0,
            Transducer::Ma4To20 => 4.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    Unipolar,
    Bipolar,
}

impl Polarity {
    pub fn label(self) -> &'static str {
        match self {
            Polarity::Unipolar => "Unipolar",
            Polarity::Bipolar => "Bipolar",
        }
    }
}

/// (BIAS, SCALE) of an engineering range.
pub fn bias_scale(t: Transducer, min: f64, max: f64) -> (f64, f64) {
    match t {
        Transducer::Ma4To20 => ((5.0 * min - max) / 4.0, max),
        Transducer::Ma0To20 => (min, max),
    }
}

/// (min, max) of the engineering range from BIAS and SCALE read from the database.
pub fn range_from_bias_scale(t: Transducer, bias: f64, scale: f64) -> (f64, f64) {
    match t {
        Transducer::Ma4To20 => ((4.0 * bias + scale) / 5.0, scale),
        Transducer::Ma0To20 => (bias, scale),
    }
}

/// INT16 of a current, as the spreadsheet: positive INT(mA/20*32767), negative ROUNDDOWN(mA/20*32768).
/// None when it does not fit in 16 bits.
pub fn int16_from_ma(ma: f64) -> Option<i64> {
    let x = if ma > 0.0 {
        ma / FULL_SCALE_MA * RAW_MAX as f64
    } else {
        ma / FULL_SCALE_MA * 32768.0
    };
    // Float error must not turn an exact 19660 into 19659.
    let raw = (x + x.signum() * 1e-7).trunc();
    (RAW_MIN as f64..=RAW_MAX as f64).contains(&raw).then_some(raw as i64)
}

pub fn ma_from_int16(raw: i64) -> f64 {
    if raw > 0 {
        raw as f64 * FULL_SCALE_MA / RAW_MAX as f64
    } else {
        raw as f64 * FULL_SCALE_MA / 32768.0
    }
}

pub fn eng_from_int16(bias: f64, scale: f64, raw: i64) -> f64 {
    bias + (scale - bias) * raw as f64 / RAW_MAX as f64
}

pub fn ma_from_eng(bias: f64, scale: f64, eng: f64) -> f64 {
    FULL_SCALE_MA * (eng - bias) / (scale - bias)
}

pub fn eng_from_ma(bias: f64, scale: f64, ma: f64) -> f64 {
    bias + (scale - bias) * ma / FULL_SCALE_MA
}

pub fn hex16(raw: i64) -> String {
    format!("0x{:04X}", raw & 0xFFFF)
}

/// One row of the 5-point table: UTR side (eng, mA, INT16, HEX16) and the SCADA engineering value.
#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub eng: f64,
    pub ma: f64,
    pub int16: Option<i64>,
    pub scada_eng: Option<f64>,
}

/// The 5 points of Plan1 rows 12-16. Unipolar: min, 25%, 50%, 75%, max of the range.
/// Bipolar (spreadsheet formulas): -max, -50% of the span, BIAS, +50% of the span, max.
pub fn table(t: Transducer, p: Polarity, min: f64, max: f64) -> Vec<TableRow> {
    let (bias, scale) = bias_scale(t, min, max);
    let span = max - min;
    let points = match p {
        Polarity::Unipolar => [0.0, 0.25, 0.5, 0.75, 1.0].map(|f| min + span * f),
        Polarity::Bipolar => [-max, -span * 0.5, bias, span * 0.5, max],
    };
    points
        .into_iter()
        .map(|eng| {
            let ma = ma_from_eng(bias, scale, eng);
            let int16 = int16_from_ma(ma);
            TableRow {
                eng,
                ma,
                int16,
                scada_eng: int16.map(|r| eng_from_int16(bias, scale, r)),
            }
        })
        .collect()
}

/// Number text as shown in the fields: up to 6 decimals, no trailing zeros, never "-0".
pub fn fmt_num(x: f64) -> String {
    let s = format!("{x:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

// ---- input grammar (same table as the Python, Java and C++ versions) ----

/// Python str.strip(): Unicode whitespace plus the ASCII separators 0x1C-0x1F.
pub fn trim_py(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

fn split_sign(s: &str) -> (bool, &str) {
    match s.as_bytes().first() {
        Some(b'+') => (false, &s[1..]),
        Some(b'-') => (true, &s[1..]),
        _ => (false, s),
    }
}

/// Decimal number; the comma is a decimal point (operators type PT-BR numbers).
pub fn parse_finite_float(text: &str, field: &str) -> Result<f64, String> {
    let t = trim_py(text).replace(',', ".");
    let (_, body) = split_sign(&t);
    let digits = body.bytes().filter(u8::is_ascii_digit).count();
    let dots = body.bytes().filter(|b| *b == b'.').count();
    if digits == 0 || dots > 1 || digits + dots != body.len() {
        return Err(format!("{field}: valor numerico invalido."));
    }
    let n: f64 = t.parse().map_err(|_| format!("{field}: valor numerico invalido."))?;
    if !n.is_finite() {
        return Err(format!("{field}: valor deve ser um numero finito."));
    }
    Ok(n)
}

pub fn parse_int16(text: &str) -> Result<i64, String> {
    let msg = || format!("INT16 deve ser um inteiro entre {RAW_MIN} e {RAW_MAX}.");
    let t = trim_py(text);
    let (_, body) = split_sign(t);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
        return Err(msg());
    }
    let n: i64 = t.parse().map_err(|_| msg())?;
    if !(RAW_MIN..=RAW_MAX).contains(&n) {
        return Err(msg());
    }
    Ok(n)
}

/// 0x0000..0xffff, read as two's complement 16 bits.
pub fn parse_hex16(text: &str) -> Result<i64, String> {
    let msg = || "HEX16 deve estar entre 0x0000 e 0xffff.".to_string();
    let lower = trim_py(text).to_ascii_lowercase();
    let (negative, body) = split_sign(&lower);
    let digits = body.strip_prefix("0x").unwrap_or(body);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(msg());
    }
    let n = i64::from_str_radix(digits, 16).map_err(|_| msg())?;
    let n = if negative { -n } else { n };
    if !(0..=0xFFFF).contains(&n) {
        return Err(msg());
    }
    Ok(if n > 0x7FFF { n - 0x10000 } else { n })
}

// ---- calculator state: any field recalculates the others, nothing is cleared ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Min,
    Max,
    Bias,
    Scale,
    Eng,
    Ma,
    Int16,
    Hex16,
}

pub const FIELDS: [Field; 8] = [
    Field::Min,
    Field::Max,
    Field::Bias,
    Field::Scale,
    Field::Eng,
    Field::Ma,
    Field::Int16,
    Field::Hex16,
];

#[derive(Clone, Debug)]
pub struct Calc {
    pub transducer: Transducer,
    pub polarity: Polarity,
    text: [String; 8],
    /// The value field (eng, mA, INT16 or HEX16) the others are computed from.
    pub source: Field,
    pub status: String,
    pub out_of_scale: bool,
}

impl Default for Calc {
    fn default() -> Self {
        let mut c = Calc {
            transducer: Transducer::Ma4To20,
            polarity: Polarity::Unipolar,
            text: Default::default(),
            source: Field::Eng,
            status: String::new(),
            out_of_scale: false,
        };
        c.text[Field::Min as usize] = "0".into();
        c.text[Field::Max as usize] = "100".into();
        c.text[Field::Eng as usize] = "0".into();
        c.edit(Field::Min, "0");
        c
    }
}

impl Calc {
    pub fn text(&self, f: Field) -> &str {
        &self.text[f as usize]
    }

    fn put(&mut self, f: Field, s: String) {
        self.text[f as usize] = s;
    }

    pub fn set_transducer(&mut self, t: Transducer) {
        self.transducer = t;
        self.edit(Field::Min, &self.text(Field::Min).to_string());
    }

    pub fn set_polarity(&mut self, p: Polarity) {
        self.polarity = p;
        self.edit(Field::Min, &self.text(Field::Min).to_string());
    }

    /// The user typed `text` in `field`: keep it and recompute what depends on it.
    pub fn edit(&mut self, field: Field, text: &str) {
        self.put(field, text.to_string());
        let result = match field {
            Field::Min | Field::Max => self.range_changed(),
            Field::Bias | Field::Scale => self.bias_scale_changed(),
            _ => {
                self.source = field;
                Ok(())
            }
        }
        .and_then(|_| self.recompute_values());
        if let Err(e) = result {
            self.status = e;
        }
    }

    /// (min, max, BIAS, SCALE) from the range fields.
    pub fn range(&self) -> Result<(f64, f64, f64, f64), String> {
        let min = parse_finite_float(self.text(Field::Min), "Minimo")?;
        let max = parse_finite_float(self.text(Field::Max), "Maximo")?;
        if (max - min).abs() <= 1e-12 {
            return Err("Maximo deve ser diferente do minimo".into());
        }
        let (bias, scale) = bias_scale(self.transducer, min, max);
        Ok((min, max, bias, scale))
    }

    fn range_changed(&mut self) -> Result<(), String> {
        let (_, _, bias, scale) = self.range()?;
        self.put(Field::Bias, fmt_num(bias));
        self.put(Field::Scale, fmt_num(scale));
        Ok(())
    }

    fn bias_scale_changed(&mut self) -> Result<(), String> {
        let bias = parse_finite_float(self.text(Field::Bias), "BIAS")?;
        let scale = parse_finite_float(self.text(Field::Scale), "SCALE")?;
        if (scale - bias).abs() <= 1e-12 {
            return Err("SCALE deve ser diferente de BIAS".into());
        }
        let (min, max) = range_from_bias_scale(self.transducer, bias, scale);
        self.put(Field::Min, fmt_num(min));
        self.put(Field::Max, fmt_num(max));
        Ok(())
    }

    fn recompute_values(&mut self) -> Result<(), String> {
        let (_, _, bias, scale) = self.range()?;
        let src = self.text(self.source).to_string();
        let (eng, ma, raw) = match self.source {
            Field::Eng => {
                let eng = parse_finite_float(&src, "Valor de engenharia")?;
                let ma = ma_from_eng(bias, scale, eng);
                (eng, ma, int16_from_ma(ma))
            }
            Field::Ma => {
                let ma = parse_finite_float(&src, "Corrente (mA)")?;
                (eng_from_ma(bias, scale, ma), ma, int16_from_ma(ma))
            }
            _ => {
                let raw = if self.source == Field::Int16 {
                    parse_int16(&src)?
                } else {
                    parse_hex16(&src)?
                };
                (eng_from_int16(bias, scale, raw), ma_from_int16(raw), Some(raw))
            }
        };
        if !eng.is_finite() || !ma.is_finite() {
            return Err("Resultado fora da faixa numerica.".into());
        }
        let low = match self.polarity {
            Polarity::Unipolar => self.transducer.low_ma(),
            Polarity::Bipolar => -FULL_SCALE_MA,
        };
        let tol = 1e-9;
        self.out_of_scale = raw.is_none() || ma < low - tol || ma > FULL_SCALE_MA + tol;
        for (f, s) in [
            (Field::Eng, fmt_num(eng)),
            (Field::Ma, fmt_num(ma)),
            (Field::Int16, raw.map_or("--".into(), |r| r.to_string())),
            (Field::Hex16, raw.map_or("--".into(), hex16)),
        ] {
            if f != self.source {
                self.put(f, s);
            }
        }
        self.status = if self.out_of_scale {
            format!(
                "Fora da escala do transdutor {} {}",
                self.transducer.label(),
                self.polarity.label()
            )
        } else {
            String::new()
        };
        Ok(())
    }

    pub fn table(&self) -> Option<Vec<TableRow>> {
        let (min, max, _, _) = self.range().ok()?;
        Some(table(self.transducer, self.polarity, min, max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Polarity::*;
    use Transducer::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn spreadsheet_vector_4_20_unipolar_0_80() {
        assert_eq!(bias_scale(Ma4To20, 0.0, 80.0), (-20.0, 80.0));
        let rows = table(Ma4To20, Unipolar, 0.0, 80.0);
        let eng: Vec<f64> = rows.iter().map(|r| r.eng).collect();
        let ma: Vec<f64> = rows.iter().map(|r| r.ma).collect();
        let raw: Vec<Option<i64>> = rows.iter().map(|r| r.int16).collect();
        assert_eq!(eng, [0.0, 20.0, 40.0, 60.0, 80.0]);
        assert!(
            ma.iter().zip([4.0, 8.0, 12.0, 16.0, 20.0]).all(|(a, b)| close(*a, b)),
            "{ma:?}"
        );
        assert_eq!(raw, [6553, 13106, 19660, 26213, 32767].map(Some));
        assert!(close(rows[4].scada_eng.unwrap(), 80.0));
    }

    #[test]
    fn db4_points() {
        assert_eq!(bias_scale(Ma4To20, 0.0, 100.0), (-25.0, 100.0));
        assert_eq!(bias_scale(Ma4To20, -10.0, 10.0), (-15.0, 10.0));
        assert_eq!(bias_scale(Ma0To20, -36.0, 36.0), (-36.0, 36.0));
    }

    #[test]
    fn reverse_path() {
        assert_eq!(range_from_bias_scale(Ma4To20, -25.0, 100.0), (0.0, 100.0));
        assert_eq!(range_from_bias_scale(Ma4To20, -20.0, 80.0), (0.0, 80.0));
        assert_eq!(range_from_bias_scale(Ma4To20, -15.0, 10.0), (-10.0, 10.0));
        assert_eq!(range_from_bias_scale(Ma0To20, -36.0, 36.0), (-36.0, 36.0));
    }

    #[test]
    fn scale_is_eng_at_full_scale_int16() {
        assert_eq!(eng_from_int16(-25.0, 100.0, 32767), 100.0);
        assert_eq!(eng_from_int16(-25.0, 100.0, 0), -25.0);
    }

    #[test]
    fn bipolar_0_20_table() {
        let rows = table(Ma0To20, Bipolar, 0.0, 100.0);
        assert_eq!(
            rows.iter().map(|r| r.eng).collect::<Vec<_>>(),
            [-100.0, -50.0, 0.0, 50.0, 100.0]
        );
        assert_eq!(
            rows.iter().map(|r| r.ma).collect::<Vec<_>>(),
            [-20.0, -10.0, 0.0, 10.0, 20.0]
        );
        assert_eq!(
            rows.iter().map(|r| r.int16).collect::<Vec<_>>(),
            [-32768, -16384, 0, 16383, 32767].map(Some)
        );
    }

    #[test]
    fn bipolar_4_20_table_follows_spreadsheet_formulas() {
        // Spreadsheet 4-20 bipolar 0..100: B = A/max*16 + 4.
        let rows = table(Ma4To20, Bipolar, 0.0, 100.0);
        assert_eq!(
            rows.iter().map(|r| r.eng).collect::<Vec<_>>(),
            [-100.0, -50.0, -25.0, 50.0, 100.0]
        );
        let ma: Vec<f64> = rows.iter().map(|r| r.ma).collect();
        assert!(
            ma.iter().zip([-12.0, -4.0, 0.0, 12.0, 20.0]).all(|(a, b)| close(*a, b)),
            "{ma:?}"
        );
        assert_eq!(rows[0].int16, Some(-19660)); // ROUNDDOWN(-12/20*32768) = -19660.8 -> -19660
    }

    #[test]
    fn int16_rule_and_hex() {
        assert_eq!(int16_from_ma(-20.0), Some(-32768));
        assert_eq!(int16_from_ma(20.0), Some(32767));
        assert_eq!(int16_from_ma(20.1), None);
        assert_eq!(int16_from_ma(-20.1), None);
        assert_eq!(hex16(-32768), "0x8000");
        assert_eq!(hex16(32767), "0x7FFF");
        assert_eq!(hex16(-1), "0xFFFF");
    }

    #[test]
    fn calc_default_shows_db4_case() {
        let c = Calc::default();
        assert_eq!((c.text(Field::Bias), c.text(Field::Scale)), ("-25", "100"));
        assert_eq!(
            (c.text(Field::Ma), c.text(Field::Int16), c.text(Field::Hex16)),
            ("4", "6553", "0x1999")
        );
    }

    #[test]
    fn calc_every_value_field_recomputes_the_others() {
        let mut c = Calc::default();
        c.edit(Field::Int16, "32767");
        assert_eq!(
            (c.text(Field::Eng), c.text(Field::Ma), c.text(Field::Hex16)),
            ("100", "20", "0x7FFF")
        );
        c.edit(Field::Hex16, "0x4CCC");
        assert_eq!(c.text(Field::Int16), "19660");
        assert_eq!(c.text(Field::Ma), "11.999878");
        c.edit(Field::Ma, "12");
        assert_eq!((c.text(Field::Eng), c.text(Field::Int16)), ("50", "19660"));
        c.edit(Field::Eng, "75");
        assert_eq!((c.text(Field::Ma), c.text(Field::Int16)), ("16", "26213"));
        assert!(!c.out_of_scale);
    }

    #[test]
    fn calc_bias_scale_give_range_and_nothing_is_cleared() {
        let mut c = Calc::default();
        c.edit(Field::Eng, "40");
        c.edit(Field::Bias, "-20");
        c.edit(Field::Scale, "80");
        assert_eq!((c.text(Field::Min), c.text(Field::Max)), ("0", "80"));
        assert_eq!(
            (c.text(Field::Eng), c.text(Field::Ma), c.text(Field::Int16)),
            ("40", "12", "19660")
        );
        // An invalid value keeps every other field as it was.
        c.edit(Field::Ma, "abc");
        assert_eq!(c.text(Field::Ma), "abc");
        assert_eq!(
            (c.text(Field::Eng), c.text(Field::Int16), c.text(Field::Min)),
            ("40", "19660", "0")
        );
        assert!(c.status.starts_with("Corrente (mA): valor numerico invalido"));
        // Changing the range keeps the typed value and recomputes from it.
        c.edit(Field::Eng, "40");
        c.edit(Field::Max, "100");
        assert_eq!(
            (c.text(Field::Eng), c.text(Field::Bias), c.text(Field::Scale)),
            ("40", "-25", "100")
        );
        assert_eq!(c.text(Field::Ma), "10.4");
    }

    #[test]
    fn calc_transducer_and_polarity() {
        let mut c = Calc::default();
        c.edit(Field::Min, "-36");
        c.edit(Field::Max, "36");
        c.set_transducer(Ma0To20);
        assert_eq!((c.text(Field::Bias), c.text(Field::Scale)), ("-36", "36"));
        c.edit(Field::Int16, "-100");
        assert!(c.out_of_scale);
        c.set_polarity(Bipolar);
        assert!(!c.out_of_scale);
        assert_eq!(c.text(Field::Int16), "-100");
    }

    #[test]
    fn number_grammar() {
        for (t, v) in [
            (" 7 ", 7),
            ("\t+5\u{a0}", 5),
            ("-0", 0),
            ("\u{3000} 9 \u{3000}", 9),
            ("\u{2007}8\u{202f}", 8),
        ] {
            assert_eq!(parse_int16(t), Ok(v));
            assert_eq!(parse_hex16(t), Ok(v));
            assert_eq!(parse_finite_float(t, "Valor"), Ok(v as f64));
        }
        for t in [
            "\u{ff11}\u{ff12}",
            "\u{663}",
            "\u{969}",
            "1 2",
            "1_0",
            "++1",
            "+-1",
            "--1",
            "1z",
            "",
            " ",
            "+",
            "\u{200b}7",
        ] {
            assert!(
                parse_int16(t).unwrap_err().starts_with("INT16 deve ser um inteiro"),
                "{t:?}"
            );
            assert!(
                parse_hex16(t).unwrap_err().starts_with("HEX16 deve estar entre"),
                "{t:?}"
            );
            assert!(
                parse_finite_float(t, "Valor")
                    .unwrap_err()
                    .starts_with("Valor: valor numerico invalido"),
                "{t:?}"
            );
        }
        for (t, v) in [("1,5", 1.5), ("-1.5", -1.5), (" +,5 ", 0.5), ("5.", 5.0)] {
            assert_eq!(parse_finite_float(t, "Valor"), Ok(v));
        }
        for t in [
            "1e3",
            "inf",
            "nan",
            "0x10",
            "1.2.3",
            "1,2,3",
            ".",
            "\u{ff11},5",
            "1.\u{665}",
        ] {
            assert!(parse_finite_float(t, "Valor").is_err(), "{t:?}");
        }
        for (t, v) in [("0xFF", 255), ("ff", 255), (" 0X7fff ", 32767), ("+8000", -32768)] {
            assert_eq!(parse_hex16(t), Ok(v));
        }
        for t in [
            "0x",
            "0x0x10",
            "0x+ff",
            "f f",
            "\u{ff46}\u{ff46}",
            "0x\u{661}",
            "fg",
            "1_0",
            "0x1_0",
            "-1",
            "10000",
        ] {
            assert!(parse_hex16(t).is_err(), "{t:?}");
        }
        assert!(parse_int16("32768").is_err());
        assert!(parse_int16("-32769").is_err());
    }

    #[test]
    fn number_text() {
        assert_eq!(fmt_num(-25.0), "-25");
        assert_eq!(fmt_num(37.5), "37.5");
        assert_eq!(fmt_num(-0.0000001), "0");
        assert_eq!(fmt_num(11.99987792596851), "11.999878");
    }
}
