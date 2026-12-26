//! NMR5 analog calculator (no GPUI here, so `cargo test` covers all of it).
//!
//! SCADA NMR5 rule (spreadsheet "Escala de conversao entre a UTR e o SCADA", Plan1):
//!   eng = BIAS + (SCALE - BIAS) * INT16 / 32767, SCALE = engineering value at INT16 32767.
//!   4-20 mA: BIAS = (5*min - max) / 4, SCALE = max.   0-20 mA: BIAS = min, SCALE = max.
//!   Bipolar (always 0-20 type, -20..+20 mA): min = value at -20 mA, BIAS = value at 0 mA, SCALE = max.
//! Same formulas, term by term, as the Python version (analog.py), so the 5 apps give the same numbers.

use crate::bitbyte::NO_VALUE;

pub const RAW_MIN: i64 = -32768;
pub const RAW_MAX: i64 = 32767;
const NEAR_ZERO: f64 = 1e-12;
/// Largest range end, engineering value or current (either sign): far above any point of the database (100000), low
/// enough for every result to be a finite number that the fields write in full.
pub const MAX_VALUE: i64 = 1_000_000_000;
/// A count this close to a whole one is that one: float noise, far below one digit of any field.
const COUNT_NOISE: f64 = 1e-8;
/// Significant digits of a field, and of a table value too small for 4 decimals (below SMALL).
const FIELD_DIGITS: usize = 10;
const SMALL_DIGITS: usize = 6;
const SMALL: f64 = 0.0001;

/// a + b, and 0 for the float residue of a sum that should cancel (-1.4e-17 for -0.2 + 0.2). Against `a`, never against
/// the range: a small end of a large range (0.0001 to 1000000000) is a real value.
fn add(a: f64, b: f64) -> f64 {
    let total = a + b;
    // "<", not "<=": an infinite sum (a BIAS of 309 digits) goes on to the limit message.
    if total.abs() < NEAR_ZERO * a.abs() { 0.0 } else { total }
}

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

/// Engineering range [min, max] over the transducer current range [lo, hi] mA.
#[derive(Clone, Copy, Debug)]
pub struct Scaling {
    pub lo: f64,
    pub hi: f64,
    pub min: f64,
    pub max: f64,
    pub bipolar: bool,
}

impl Scaling {
    /// Bipolar is always -20..+20 mA (the 4-20 choice is not used with it).
    pub fn new(t: Transducer, p: Polarity, min: f64, max: f64) -> Scaling {
        let lo = match (p, t) {
            (Polarity::Bipolar, _) => -20.0,
            (_, Transducer::Ma4To20) => 4.0,
            (_, Transducer::Ma0To20) => 0.0,
        };
        Scaling {
            lo,
            hi: 20.0,
            min,
            max,
            bipolar: p == Polarity::Bipolar,
        }
    }

    /// (BIAS, SCALE): BIAS is the value at INT16 0 (0 mA), SCALE the value at INT16 32767 (20 mA).
    /// Each form directly: max minus the slope left a residue where BIAS is min or 0. SCALE is max itself.
    pub fn bias_scale(&self) -> (f64, f64) {
        let bias = if self.bipolar {
            add(self.min, self.max) / 2.0
        } else if self.lo > 0.0 {
            add(5.0 * self.min, -self.max) / 4.0
        } else {
            self.min
        };
        (bias, self.max)
    }

    /// The fraction of the range first: exactly 1 at max (x * 20 / x is not always 20, and lost one count).
    pub fn ma_from_eng(&self, eng: f64) -> f64 {
        add((eng - self.min) / (self.max - self.min) * (self.hi - self.lo), self.lo)
    }

    pub fn eng_from_ma(&self, ma: f64) -> f64 {
        add((ma - self.lo) / (self.hi - self.lo) * (self.max - self.min), self.min)
    }

    /// Spreadsheet: mA > 0 -> INT(mA/20*32767); bipolar mA < 0 -> ROUNDDOWN(mA/20*32768). Unipolar keeps one
    /// factor (32767) on both sides, like the desktop apps. Not limited to 16 bits (see `fits16`); None past i64 (a
    /// cast would saturate and show a wrong count).
    pub fn int16_from_ma(&self, ma: f64) -> Option<i64> {
        let count = ma / self.hi * self.factor(ma < 0.0);
        let nearest = count.round();
        let x = if (count - nearest).abs() <= COUNT_NOISE {
            nearest
        } else {
            count.trunc()
        };
        (i64::MIN as f64..i64::MAX as f64).contains(&x).then_some(x as i64)
    }

    pub fn ma_from_int16(&self, raw: i64) -> f64 {
        raw as f64 * self.hi / self.factor(raw < 0)
    }

    fn factor(&self, negative: bool) -> f64 {
        if self.bipolar && negative {
            32768.0
        } else {
            RAW_MAX as f64
        }
    }

    /// Outside the transducer current range.
    pub fn ma_out_of_scale(&self, ma: f64) -> bool {
        // Float rounding can push an exact full-scale input just past the limit.
        let tol = (self.hi - self.lo) * 1e-9;
        !(self.lo - tol..=self.hi + tol).contains(&ma)
    }

    /// Outside the counts the RTU sends: from the count of the low current, cut to a whole one (6553 at 4 mA, which
    /// goes back to 3.99976 mA), to RAW_MAX.
    pub fn count_out_of_scale(&self, raw: i64) -> bool {
        !(self.int16_from_ma(self.lo).unwrap_or(0)..=RAW_MAX).contains(&raw)
    }

    /// Lowest INT16 the RTU sends for this transducer: -32768 bipolar, 0 unipolar.
    pub fn raw_low(&self) -> i64 {
        if self.bipolar { RAW_MIN } else { 0 }
    }
}

/// (min, max) from BIAS and SCALE read from the database; unique only with the transducer chosen.
pub fn range_from_bias_scale(t: Transducer, p: Polarity, bias: f64, scale: f64) -> (f64, f64) {
    match (p, t) {
        (Polarity::Bipolar, _) => (add(2.0 * bias, -scale), scale),
        (_, Transducer::Ma4To20) => (add(4.0 * bias, scale) / 5.0, scale),
        (_, Transducer::Ma0To20) => (bias, scale),
    }
}

/// What the SCADA shows for a raw count (spreadsheet column I).
pub fn eng_from_int16(bias: f64, scale: f64, raw: i64) -> f64 {
    add((scale - bias) * raw as f64 / RAW_MAX as f64, bias)
}

pub fn fits16(raw: i64) -> bool {
    (RAW_MIN..=RAW_MAX).contains(&raw)
}

/// "0x%04x" of a 16-bit count; NO_VALUE outside 16 bits (a masked hex would look like a valid reading).
pub fn hex16(raw: i64) -> String {
    if fits16(raw) {
        format!("0x{:04x}", raw & 0xFFFF)
    } else {
        NO_VALUE.into()
    }
}

/// One row of the 5-point table: UTR side (eng, mA, INT16, HEX16) and the SCADA engineering value.
#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub eng: f64,
    pub ma: f64,
    pub int16: Option<i64>,
    pub scada_eng: Option<f64>,
}

/// The 5 points of Plan1 rows 12-16: min, 25%, 50%, 75%, max. For a symmetric bipolar range that is
/// -max, -50%, BIAS, +50%, max.
pub fn table(t: Transducer, p: Polarity, min: f64, max: f64) -> Vec<TableRow> {
    let s = Scaling::new(t, p, min, max);
    let (bias, scale) = s.bias_scale();
    (0..5)
        .map(|k| {
            let eng = if k == 4 {
                max
            } else {
                add((max - min) * k as f64 / 4.0, min)
            };
            let ma = s.ma_from_eng(eng);
            let int16 = s.int16_from_ma(ma).filter(|&raw| fits16(raw));
            TableRow {
                eng,
                ma,
                int16,
                scada_eng: int16.map(|r| eng_from_int16(bias, scale, r)),
            }
        })
        .collect()
}

/// `digits` significant digits, never with an exponent (a field does not read one back). Rust formatting is exact,
/// ties to even, as Python "%g".
pub fn fmt_digits(x: f64, digits: usize) -> String {
    let sci = format!("{:.*e}", digits - 1, x);
    let (mantissa, exp) = sci.split_once('e').expect("{:e} has an exponent");
    let exp: i32 = exp.parse().expect("integer exponent");
    let decimals = digits as i32 - 1 - exp;
    if decimals < 0 {
        // A number longer than `digits` ends in zeros.
        return mantissa.replace('.', "") + &"0".repeat(-decimals as usize);
    }
    trim_fixed(&format!("{:.*}", decimals as usize, x))
}

/// A fixed-point text without its trailing zeros (nor the point they leave), "-0" written "0".
fn trim_fixed(fixed: &str) -> String {
    let t = if fixed.contains('.') {
        fixed.trim_end_matches('0').trim_end_matches('.')
    } else {
        fixed
    };
    if t == "-0" { "0".into() } else { t.into() }
}

/// Field text: FIELD_DIGITS significant digits, as the other versions.
pub fn fmt_num(x: f64) -> String {
    fmt_digits(x, FIELD_DIGITS)
}

/// Table and chart text of the Pontos Analógicos tab (owner 20/11): fmt_num with at most 4 decimal places; a value
/// they would hide keeps SMALL_DIGITS.
pub fn fmt4(x: f64) -> String {
    if x.abs() < SMALL {
        return fmt_digits(x, SMALL_DIGITS);
    }
    let s = fmt_num(x);
    match s.split_once('.') {
        Some((_, decimals)) if decimals.len() > 4 => trim_fixed(&format!("{x:.4}")),
        _ => s,
    }
}

/// Chart axis text, short enough for the room left of the plot: a whole number from 100000 up, else at most
/// SMALL_DIGITS digits and 4 decimal places.
pub fn fmt_axis(x: f64) -> String {
    if x.abs() >= 1e5 {
        return format!("{x:.0}");
    }
    fmt4(fmt_digits(x, SMALL_DIGITS).parse().expect("fmt_digits writes a number"))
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

/// Decimal number typed in `field`; the comma is a decimal point (operators type PT-BR numbers).
pub fn parse_finite_float(text: &str, field: Field) -> Result<f64, Status> {
    let invalid = Status::Invalid(field);
    let t = trim_py(text).replace(',', ".");
    let (_, body) = split_sign(&t);
    let digits = body.bytes().filter(u8::is_ascii_digit).count();
    let dots = body.bytes().filter(|b| *b == b'.').count();
    if digits == 0 || dots > 1 || digits + dots != body.len() {
        return Err(invalid);
    }
    let n: f64 = t.parse().map_err(|_| invalid)?;
    if !n.is_finite() {
        return Err(Status::PastLimit(field));
    }
    Ok(n)
}

pub fn parse_int16(text: &str) -> Result<i64, Status> {
    let t = trim_py(text);
    let (_, body) = split_sign(t);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Status::Int16Range);
    }
    let n: i64 = t.parse().map_err(|_| Status::Int16Range)?;
    if !(RAW_MIN..=RAW_MAX).contains(&n) {
        return Err(Status::Int16Range);
    }
    Ok(n)
}

/// 0x0000..0xffff, read as two's complement 16 bits.
pub fn parse_hex16(text: &str) -> Result<i64, Status> {
    let lower = trim_py(text).to_ascii_lowercase();
    let (negative, body) = split_sign(&lower);
    let digits = body.strip_prefix("0x").unwrap_or(body);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Status::Hex16Range);
    }
    let n = i64::from_str_radix(digits, 16).map_err(|_| Status::Hex16Range)?;
    let n = if negative { -n } else { n };
    if !(0..=0xFFFF).contains(&n) {
        return Err(Status::Hex16Range);
    }
    Ok(if n > 0x7FFF { n - 0x10000 } else { n })
}

// ---- calculator state: any field recalculates the others, nothing typed is erased ----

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

impl Field {
    /// What the screen calls the field, also in its error messages (one place, as the Python FIELD_LABELS).
    pub const fn label(self) -> &'static str {
        match self {
            Field::Min => "Valor de ENG mínimo",
            Field::Max => "Valor de ENG máximo",
            Field::Bias => "BIAS",
            Field::Scale => "SCALE",
            Field::Eng => "Valor de ENG",
            Field::Ma => "Corrente (mA)",
            Field::Int16 => "INT16",
            Field::Hex16 => "HEX16",
        }
    }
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

/// Every message of the calculator's status line and of the chart, defined once (owner 20/11: short, no
/// lecturing); `text()` is what the screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    InScale,
    OutOfScale(Transducer, Polarity),
    Invalid(Field),
    /// A number past MAX_VALUE in the field, or a BIAS and SCALE that give it.
    PastLimit(Field),
    Int16Range,
    Hex16Range,
    SameRange,
    SameBiasScale,
    OutOfNumbers,
    /// In place of the chart while the range is invalid.
    InvalidScale,
}

impl Status {
    pub fn text(self) -> String {
        match self {
            Status::InScale => "Dentro da escala".into(),
            Status::OutOfScale(t, p) => format!("Fora da escala ({} {})", t.label(), p.label()),
            // "Corrente (mA)" is feminine.
            Status::Invalid(Field::Ma) => format!("{} inválida.", Field::Ma.label()),
            Status::Invalid(f) => format!("{} inválido.", f.label()),
            Status::PastLimit(f) => format!("{} fora de -{MAX_VALUE} a {MAX_VALUE}.", f.label()),
            Status::Int16Range => format!("INT16 fora de {RAW_MIN} a {RAW_MAX}."),
            Status::Hex16Range => "HEX16 fora de 0x0000 a 0xffff.".into(),
            Status::SameRange => "Mínimo igual ao máximo.".into(),
            Status::SameBiasScale => "BIAS igual a SCALE.".into(),
            Status::OutOfNumbers => "Resultado fora da faixa numérica.".into(),
            Status::InvalidScale => "Escala inválida.".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Calc {
    pub transducer: Transducer,
    pub polarity: Polarity,
    text: [String; 8],
    /// The number behind a text the app wrote, so the app never reads its own rounded text.
    exact: [Option<f64>; 8],
    /// The value field (eng, mA, INT16 or HEX16) the others are computed from.
    pub source: Field,
    /// The range in use, or the error of the range fields, kept until they are valid again: no value is computed with
    /// a range the screen does not show.
    pub scaling: Result<Scaling, Status>,
    /// (eng, mA, count) of the value; None while it or the range is invalid.
    point: Option<(f64, f64, i64)>,
    pub status: Status,
}

impl Default for Calc {
    fn default() -> Self {
        let mut c = Calc {
            transducer: Transducer::Ma4To20,
            polarity: Polarity::Unipolar,
            text: Default::default(),
            exact: [None; 8],
            source: Field::Eng,
            scaling: Err(Status::InvalidScale),
            point: None,
            status: Status::InScale,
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

    /// A number the app writes in a decimal field.
    fn write(&mut self, f: Field, x: f64) {
        self.put(f, fmt_num(x));
        self.exact[f as usize] = Some(x);
    }

    /// 4-20 mA has no bipolar form: choosing it while Bipolar switches to Unipolar.
    pub fn set_transducer(&mut self, t: Transducer) {
        let p = if t == Transducer::Ma4To20 {
            Polarity::Unipolar
        } else {
            self.polarity
        };
        self.choose(t, p);
    }

    /// Bipolar is -20..+20 mA: choosing it forces the 0-20 mA transducer.
    pub fn set_polarity(&mut self, p: Polarity) {
        let t = if p == Polarity::Bipolar {
            Transducer::Ma0To20
        } else {
            self.transducer
        };
        self.choose(t, p);
    }

    /// Transducer and range form, then everything recomputed from the range fields.
    fn choose(&mut self, t: Transducer, p: Polarity) {
        (self.transducer, self.polarity) = (t, p);
        self.range_changed(false);
    }

    /// "4-20 mA Unipolar": the range form on screen.
    pub fn faixa(&self) -> String {
        format!("{} {}", self.transducer.label(), self.polarity.label())
    }

    /// INT16 of the calculator value, or None without a value or past 16 bits.
    pub fn int16(&self) -> Option<i64> {
        self.point.map(|(_, _, raw)| raw).filter(|&raw| fits16(raw))
    }

    /// Value of a decimal field, or the status of its error.
    fn number(&self, f: Field) -> Result<f64, Status> {
        if let Some(x) = self.exact[f as usize] {
            return Ok(x);
        }
        let x = parse_finite_float(self.text(f), f)?;
        // BIAS and SCALE are checked by the range they give: BIAS alone goes past the limit in 4-20 mA.
        if matches!(f, Field::Bias | Field::Scale) {
            Ok(x)
        } else {
            within_limit(x, f)
        }
    }

    /// The user typed `text` in `field`: keep it and recompute what depends on it.
    pub fn edit(&mut self, field: Field, text: &str) {
        self.put(field, text.to_string());
        self.exact[field as usize] = None;
        match field {
            Field::Min | Field::Max => self.range_changed(false),
            Field::Bias | Field::Scale => self.range_changed(true),
            _ => {
                self.source = field;
                self.value_changed();
            }
        }
    }

    /// The range from BIAS and SCALE (`from_bias`) or from its ends, the other two fields written from it, and the
    /// value again.
    fn range_changed(&mut self, from_bias: bool) {
        self.scaling = self.read_range(from_bias);
        if let Ok(s) = self.scaling {
            let (bias, scale) = s.bias_scale();
            let written = if from_bias {
                [(Field::Min, s.min), (Field::Max, s.max)]
            } else {
                [(Field::Bias, bias), (Field::Scale, scale)]
            };
            for (f, x) in written {
                // A field that already has this value keeps its text: editing BIAS does not rewrite the max typed.
                if self.number(f) != Ok(x) {
                    self.write(f, x);
                }
            }
        }
        self.value_changed();
    }

    fn read_range(&self, from_bias: bool) -> Result<Scaling, Status> {
        let (min, max) = if from_bias {
            let (bias, scale) = (self.number(Field::Bias)?, self.number(Field::Scale)?);
            if (scale - bias).abs() <= NEAR_ZERO {
                return Err(Status::SameBiasScale);
            }
            let (min, max) = range_from_bias_scale(self.transducer, self.polarity, bias, scale);
            let max = within_limit(max, Field::Max)?;
            (within_limit(min, Field::Min)?, max)
        } else {
            (self.number(Field::Min)?, self.number(Field::Max)?)
        };
        if (max - min).abs() <= NEAR_ZERO {
            return Err(Status::SameRange);
        }
        Ok(Scaling::new(self.transducer, self.polarity, min, max))
    }

    /// The value fields again from the source field and the range in use.
    fn value_changed(&mut self) {
        let value = self.read_value();
        self.point = value.ok().map(|(eng, ma, raw, _)| (eng, ma, raw));
        self.status = match value {
            Err(e) => e,
            Ok((.., true)) => Status::OutOfScale(self.transducer, self.polarity),
            Ok((.., false)) => Status::InScale,
        };
        let Some((eng, ma, raw)) = self.point else { return };
        for (f, x) in [(Field::Eng, eng), (Field::Ma, ma)] {
            if f != self.source {
                self.write(f, x);
            }
        }
        for (f, text) in [(Field::Int16, raw.to_string()), (Field::Hex16, hex16(raw))] {
            if f != self.source {
                self.put(f, text);
            }
        }
    }

    /// (eng, mA, count, outside the scale) of the source field.
    fn read_value(&self) -> Result<(f64, f64, i64, bool), Status> {
        let s = self.scaling?;
        if matches!(self.source, Field::Int16 | Field::Hex16) {
            let text = self.text(self.source);
            // The typed count is the result; the float round trip can truncate to raw-1.
            let raw = if self.source == Field::Int16 {
                parse_int16(text)?
            } else {
                parse_hex16(text)?
            };
            let ma = s.ma_from_int16(raw);
            return Ok((s.eng_from_ma(ma), ma, raw, s.count_out_of_scale(raw)));
        }
        let x = self.number(self.source)?;
        let (eng, ma) = if self.source == Field::Eng {
            (x, s.ma_from_eng(x))
        } else {
            (s.eng_from_ma(x), x)
        };
        let raw = s.int16_from_ma(ma).ok_or(Status::OutOfNumbers)?;
        Ok((eng, ma, raw, s.ma_out_of_scale(ma)))
    }

    /// The 5 table rows, or None while the range is invalid.
    pub fn table(&self) -> Option<Vec<TableRow>> {
        let s = self.scaling.ok()?;
        Some(table(self.transducer, self.polarity, s.min, s.max))
    }
}

/// `x` of `field`, or its message past MAX_VALUE.
fn within_limit(x: f64, field: Field) -> Result<f64, Status> {
    if x.abs() <= MAX_VALUE as f64 {
        Ok(x)
    } else {
        Err(Status::PastLimit(field))
    }
}

/// Columns of the calculator table: the value fields between the point and what the SCADA shows.
pub const ANALOG_HEADERS: [&str; 6] = [
    "Ponto",
    Field::Eng.label(),
    Field::Ma.label(),
    Field::Int16.label(),
    Field::Hex16.label(),
    "SCADA",
];
/// Label of the calculator's own row in its table.
pub const CURRENT_ROW: &str = "Atual";

/// The 5 points (0% to 100% of the range) and the value of the calculator (CURRENT_ROW), in INT16 order. A current
/// value on one of the points marks that row instead of repeating it.
pub fn analog_rows(c: &Calc) -> Vec<Vec<String>> {
    let points = c.table().unwrap_or_default();
    let mut rows: Vec<(Option<i64>, Vec<String>)> = points
        .iter()
        .enumerate()
        .map(|(k, r)| {
            (
                r.int16,
                vec![
                    format!("{}%", k * 25),
                    fmt4(r.eng),
                    fmt4(r.ma),
                    r.int16.map_or(NO_VALUE.into(), |v| v.to_string()),
                    r.int16.map_or(NO_VALUE.into(), hex16),
                    r.scada_eng.map_or(NO_VALUE.into(), fmt4),
                ],
            )
        })
        .collect();
    let current = c.point.filter(|_| c.status == Status::InScale);
    if let (Some((eng, ma, raw)), Ok(s)) = (current, c.scaling) {
        let (bias, scale) = s.bias_scale();
        match rows.iter_mut().find(|(int16, _)| *int16 == Some(raw)) {
            Some((_, row)) => row[0] = format!("{CURRENT_ROW} ({})", row[0]),
            None => {
                let at = rows
                    .iter()
                    .take_while(|(int16, _)| int16.is_some_and(|v| v < raw))
                    .count();
                rows.insert(
                    at,
                    (
                        Some(raw),
                        vec![
                            CURRENT_ROW.into(),
                            fmt4(eng),
                            fmt4(ma),
                            // From the count, not the typed text ("1999", "0XFFFF", "+100").
                            raw.to_string(),
                            hex16(raw),
                            fmt4(eng_from_int16(bias, scale, raw)),
                        ],
                    ),
                );
            }
        }
    }
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Line under the small chart: "BIAS: b   SCALE: s   (INT16, Valor de ENG)" of the calculator, three spaces apart:
/// BIAS and SCALE in the number format of the fields, the value in the one of the table; without the point while the
/// value is invalid. None when the scale is invalid (the chart says so).
pub fn caption(c: &Calc) -> Option<String> {
    let (bias, scale) = c.scaling.ok()?.bias_scale();
    let mut text = format!("BIAS: {}   SCALE: {}", fmt_num(bias), fmt_num(scale));
    // The pair is the calculator's own INT16 and Valor de ENG (owner 20/11: 0, not the SCADA -0.00152593).
    if let (Some(raw), Some((eng, ..))) = (c.int16(), c.point) {
        text += &format!("   ({raw}, {})", fmt4(eng));
    }
    Some(text)
}

// Vectors from the spreadsheet, the SCADA database and the Web version 0.2.0 (tests/calculadora_v2.mjs).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt4_keeps_at_most_four_decimals() {
        for (x, want) in [
            (-0.0015259255, "-0.0015"),
            (24.996948, "24.9969"),
            (-2760.0842, "-2760.0842"),
            (100.0, "100"),
            (-0.00001, "-0.00001"),
            (-0.00004, "-0.00004"),
            (0.123456, "0.1235"),
            (-0.000049, "-0.000049"),
            (1234567.0, "1234567"),
            (0.000015259255, "0.0000152593"),
        ] {
            assert_eq!(fmt4(x), want, "{x}");
        }
        // The chart axis has room for about 10 characters.
        for (x, want) in [
            (-308641.9725, "-308642"),
            (1e9, "1000000000"),
            (12345.678, "12345.7"),
            (24.996948, "24.9969"),
            (-0.0000125, "-0.0000125"),
        ] {
            assert_eq!(fmt_axis(x), want, "{x}");
        }
    }
    use Polarity::*;
    use Transducer::*;

    fn bias_scale(t: Transducer, p: Polarity, min: f64, max: f64) -> (f64, f64) {
        Scaling::new(t, p, min, max).bias_scale()
    }

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn rows(t: Transducer, p: Polarity, min: f64, max: f64) -> Vec<(f64, f64, i64, String)> {
        table(t, p, min, max)
            .into_iter()
            .map(|r| (r.eng, r.ma, r.int16.unwrap(), hex16(r.int16.unwrap())))
            .collect()
    }

    fn calc(t: Transducer, p: Polarity, min: &str, max: &str) -> Calc {
        let mut c = Calc::default();
        c.set_polarity(p);
        if p == Unipolar {
            c.set_transducer(t);
        }
        c.edit(Field::Min, min);
        c.edit(Field::Max, max);
        c
    }

    #[test]
    fn spreadsheet_table_4_20_unipolar_0_80() {
        let expected = [
            (0., 4., 6553, "0x1999"),
            (20., 8., 13106, "0x3332"),
            (40., 12., 19660, "0x4ccc"),
        ]
        .into_iter()
        .chain([(60., 16., 26213, "0x6665"), (80., 20., 32767, "0x7fff")])
        .map(|(e, m, r, h)| (e, m, r, h.to_string()))
        .collect::<Vec<_>>();
        assert_eq!(rows(Ma4To20, Unipolar, 0., 80.), expected);
        assert_eq!(bias_scale(Ma4To20, Unipolar, 0., 80.), (-20., 80.));
        for r in table(Ma4To20, Unipolar, 0., 80.) {
            let scada = r.scada_eng.unwrap();
            assert!(
                near(scada, r.eng, 80. / 32767. + 1e-12) && scada <= r.eng + 1e-12,
                "{scada}"
            );
        }
    }

    #[test]
    fn database_bias_scale() {
        assert_eq!(bias_scale(Ma4To20, Unipolar, 0., 100.), (-25., 100.));
        assert_eq!(bias_scale(Ma4To20, Unipolar, -10., 10.), (-15., 10.));
        assert_eq!(bias_scale(Ma0To20, Unipolar, -36., 36.), (-36., 36.));
        assert_eq!(eng_from_int16(-25., 100., 32767), 100.);
    }

    #[test]
    fn extreme_range_scale_is_range_sup_exactly() {
        // 0.3.0 rebuilt SCALE as BIAS + slope and showed 0 here.
        assert_eq!(bias_scale(Ma4To20, Unipolar, -1e16, 0.1).1, 0.1);
        assert_eq!(bias_scale(Ma0To20, Bipolar, -1e16, 0.1).1, 0.1);
        let c = calc(Ma4To20, Unipolar, "-1000000000", "0.1");
        assert_eq!(c.text(Field::Scale), "0.1");
        let c = calc(Ma0To20, Bipolar, "-1000000000", "0.1");
        assert_eq!(c.text(Field::Scale), "0.1");
    }

    #[test]
    fn bipolar_table_minus_80_80() {
        let expected = [
            (-80., -20., -32768, "0x8000"),
            (-40., -10., -16384, "0xc000"),
            (0., 0., 0, "0x0000"),
        ]
        .into_iter()
        .chain([(40., 10., 16383, "0x3fff"), (80., 20., 32767, "0x7fff")])
        .map(|(e, m, r, h)| (e, m, r, h.to_string()))
        .collect::<Vec<_>>();
        assert_eq!(rows(Ma0To20, Bipolar, -80., 80.), expected);
        // BIAS is the value at 0 mA (the center), SCALE the value at 20 mA.
        assert_eq!(bias_scale(Ma0To20, Bipolar, -80., 80.), (0., 80.));
        let first = &table(Ma0To20, Bipolar, -80., 80.)[0];
        assert!(near(first.scada_eng.unwrap(), 80. / 32767. * -32768., 1e-9));
        let s = Scaling::new(Ma0To20, Bipolar, -80., 80.);
        assert!(
            table(Ma0To20, Bipolar, -80., 80.)
                .iter()
                .all(|r| !s.ma_out_of_scale(r.ma) && !s.count_out_of_scale(r.int16.unwrap()))
        );
    }

    #[test]
    fn bipolar_int16_follows_the_spreadsheet_formula() {
        let s = Scaling::new(Ma0To20, Bipolar, -80., 80.);
        for tenths in -200..=200 {
            let ma = tenths as f64 / 10.;
            let expected = if ma > 0. {
                (ma / 20. * 32767.).floor()
            } else {
                (ma / 20. * 32768.).trunc()
            } as i64;
            assert_eq!(s.int16_from_ma(ma), Some(expected), "{ma} mA");
        }
        for (field, text) in [(Field::Int16, "-32768"), (Field::Hex16, "8000")] {
            let mut c = calc(Ma0To20, Bipolar, "-80", "80");
            c.edit(field, text);
            assert_eq!((c.text(Field::Ma), c.text(Field::Eng)), ("-20", "-80"), "{text}");
            assert!(!matches!(c.status, Status::OutOfScale(..)));
        }
    }

    #[test]
    fn unipolar_negative_current_uses_32767_and_is_out_of_scale() {
        let mut c = calc(Ma0To20, Unipolar, "0", "100");
        c.edit(Field::Ma, "-10");
        assert_eq!(c.text(Field::Int16), "-16383");
        assert!(matches!(c.status, Status::OutOfScale(..)));
    }

    #[test]
    fn inverse_path_and_round_trip() {
        for (t, p, bias, scale, range) in [
            (Ma4To20, Unipolar, -25., 100., (0., 100.)),
            (Ma4To20, Unipolar, -20., 80., (0., 80.)),
            (Ma4To20, Unipolar, -15., 10., (-10., 10.)),
            (Ma0To20, Unipolar, -36., 36., (-36., 36.)),
            (Ma0To20, Unipolar, 0., 100., (0., 100.)),
            (Ma0To20, Bipolar, 0., 100., (-100., 100.)),
        ] {
            let got = range_from_bias_scale(t, p, bias, scale);
            assert_eq!(got, range, "{t:?} {p:?} {bias} {scale}");
            assert_eq!(bias_scale(t, p, got.0, got.1), (bias, scale), "round trip {t:?} {p:?}");
        }
    }

    #[test]
    fn eng_to_int16_reads_back_at_most_one_count_below() {
        let s = Scaling::new(Ma4To20, Unipolar, -10., 70.);
        let (bias, scale) = s.bias_scale();
        let count = (scale - bias) / 32767.;
        for i in 0..=4000 {
            let eng = -10. + 80. * i as f64 / 4000.;
            let back = eng_from_int16(bias, scale, s.int16_from_ma(s.ma_from_eng(eng)).unwrap());
            assert!(back <= eng + 1e-9 && eng - back <= count + 1e-9, "{eng} -> {back}");
        }
    }

    #[test]
    fn form_like_the_web_version() {
        let mut c = calc(Ma4To20, Unipolar, "0", "80");
        c.edit(Field::Eng, "40");
        let t = |c: &Calc, f| c.text(f).to_string();
        assert_eq!(
            [t(&c, Field::Ma), t(&c, Field::Int16), t(&c, Field::Hex16)],
            ["12", "19660", "0x4ccc"]
        );
        assert_eq!([t(&c, Field::Bias), t(&c, Field::Scale)], ["-20", "80"]);
        c.edit(Field::Int16, "6553");
        assert_eq!(
            [t(&c, Field::Ma), t(&c, Field::Hex16), t(&c, Field::Int16)],
            ["3.999755852", "0x1999", "6553"]
        );
        c.edit(Field::Max, "100");
        assert_eq!(
            [t(&c, Field::Int16), t(&c, Field::Bias), t(&c, Field::Scale)],
            ["6553", "-25", "100"]
        );
        assert_eq!(c.source, Field::Int16);

        let mut c = calc(Ma4To20, Unipolar, "0", "80");
        c.edit(Field::Hex16, "7fff");
        assert_eq!(
            [
                t(&c, Field::Ma),
                t(&c, Field::Int16),
                t(&c, Field::Eng),
                t(&c, Field::Hex16)
            ],
            ["20", "32767", "80", "7fff"]
        );

        let mut c = calc(Ma4To20, Unipolar, "0", "80");
        c.edit(Field::Bias, "-25");
        c.edit(Field::Scale, "100");
        assert_eq!(
            [
                t(&c, Field::Min),
                t(&c, Field::Max),
                t(&c, Field::Bias),
                t(&c, Field::Scale)
            ],
            ["0", "100", "-25", "100"]
        );

        let mut c = calc(Ma0To20, Unipolar, "0", "80");
        c.edit(Field::Bias, "-36");
        assert_eq!([t(&c, Field::Min), t(&c, Field::Max)], ["-36", "80"]);

        let mut c = calc(Ma4To20, Unipolar, "0", "80");
        c.set_transducer(Ma0To20);
        assert_eq!(
            [
                t(&c, Field::Min),
                t(&c, Field::Max),
                t(&c, Field::Bias),
                t(&c, Field::Scale)
            ],
            ["0", "80", "0", "80"]
        );
        c.edit(Field::Min, "-80");
        c.set_transducer(Ma4To20);
        c.set_polarity(Bipolar);
        assert_eq!(c.transducer, Ma0To20);
        assert_eq!([t(&c, Field::Bias), t(&c, Field::Scale)], ["0", "80"]);
        c.set_transducer(Ma4To20);
        assert_eq!(c.polarity, Unipolar);
    }

    #[test]
    fn errors_never_erase_other_fields() {
        for (field, text) in [
            (Field::Eng, "-"),
            (Field::Eng, ""),
            (Field::Int16, "40000"),
            (Field::Hex16, "g"),
            (Field::Max, "0"),
            (Field::Bias, ","),
        ] {
            let mut c = calc(Ma4To20, Unipolar, "0", "80");
            c.edit(Field::Eng, "40");
            let before: Vec<String> = FIELDS.iter().map(|&f| c.text(f).to_string()).collect();
            c.edit(field, text);
            assert!(c.status != Status::InScale, "{field:?}={text:?} must report an error");
            for (i, &f) in FIELDS.iter().enumerate() {
                let want = if f == field { text } else { before[i].as_str() };
                assert_eq!(c.text(f), want, "{field:?}={text:?} changed {f:?}");
            }
        }
    }

    // Python test_calc_status_carries_the_short_approved_messages_and_keeps_what_was_typed.
    #[test]
    fn status_texts_and_clearing() {
        let mut c = Calc::default(); // 4-20 mA Unipolar, 0..100
        c.edit(Field::Eng, "150");
        assert_eq!(c.status.text(), "Fora da escala (4-20 mA Unipolar)");
        c.edit(Field::Max, "0");
        assert_eq!(c.status.text(), "Mínimo igual ao máximo.");
        c.edit(Field::Max, "100");
        c.edit(Field::Bias, "100");
        assert_eq!(c.status.text(), "BIAS igual a SCALE.");
        // No value is computed while the range on screen is invalid, whatever is typed below it.
        c.edit(Field::Eng, "50");
        assert_eq!(
            (c.status.text().as_str(), c.table(), c.int16()),
            ("BIAS igual a SCALE.", None, None)
        );
        c.edit(Field::Bias, "-25");
        c.edit(Field::Scale, "x");
        c.edit(Field::Eng, "50");
        assert_eq!(
            (c.status.text().as_str(), analog_rows(&c).len()),
            ("SCALE inválido.", 0)
        );
        // 50 of 0..100 is 12 mA: INT(12 / 20 * 32767) = INT(19660.2).
        c.edit(Field::Scale, "100");
        assert_eq!((c.status, c.text(Field::Int16)), (Status::InScale, "19660"));
        c.set_polarity(Bipolar);
        c.edit(Field::Eng, "150");
        assert_eq!(c.status.text(), "Fora da escala (0-20 mA Bipolar)");
    }

    // Range min and max are 4/0 mA and 20 mA exactly; 0.001 beyond either end is out of scale.
    #[test]
    fn unipolar_out_of_scale_edges() {
        for t in [Ma4To20, Ma0To20] {
            for (eng, out) in [("-10", false), ("70", false), ("-10.001", true), ("70.001", true)] {
                let mut c = calc(t, Unipolar, "-10", "70");
                c.edit(Field::Eng, eng);
                assert_eq!(matches!(c.status, Status::OutOfScale(..)), out, "{t:?} {eng}");
            }
        }
    }

    #[test]
    fn hex16_edges() {
        for (raw, want) in [
            (0, "0x0000"),
            (-1, "0xffff"),
            (RAW_MAX, "0x7fff"),
            (RAW_MIN, "0x8000"),
            (RAW_MAX + 1, "--"),
            (RAW_MIN - 1, "--"),
            (0xFFFF, "--"),
            (0x10000, "--"),
        ] {
            assert_eq!(hex16(raw), want, "{raw}");
        }
        // ENG 100 of 0..10 is 164 mA, INT16 268689: no masked hex in the field.
        let mut c = calc(Ma4To20, Unipolar, "0", "10");
        c.edit(Field::Eng, "100");
        assert_eq!((c.text(Field::Int16), c.text(Field::Hex16)), ("268689", "--"));
    }

    // Numbers past MAX_VALUE (Python test_numbers_past_the_limit_are_refused_with_the_limit), counts past i64 and the
    // 1e-12 span limit.
    #[test]
    fn numeric_overflow_and_zero_span() {
        // ENG 1e9 of 0..1e-11 is 2.6e24 counts, past i64: no saturated 9223372036854775807 in the INT16 field.
        let mut c = calc(Ma4To20, Unipolar, "0", "0.00000000001");
        c.edit(Field::Eng, "1000000000");
        assert_eq!(
            (c.status.text().as_str(), c.text(Field::Int16)),
            ("Resultado fora da faixa numérica.", "6553")
        );
        let limit = |f: Field| format!("{} fora de -1000000000 a 1000000000.", f.label());
        let huge = format!("1{}", "0".repeat(308));
        for (field, text, named) in [
            (Field::Min, "-1000000001", Field::Min),
            (Field::Max, "1000000001", Field::Max),
            (Field::Max, &huge, Field::Max),
            (Field::Eng, "1000000000,1", Field::Eng),
            (Field::Ma, &"9".repeat(400), Field::Ma),
            // BIAS and SCALE by the range they give; no f64 at all by their own name.
            (Field::Bias, "-2000000000", Field::Min),
            (Field::Scale, "2000000000", Field::Max),
            (Field::Bias, &huge, Field::Min),
            (Field::Bias, &format!("-{huge}"), Field::Min),
            (Field::Bias, &"9".repeat(400), Field::Bias),
        ] {
            let mut c = Calc::default();
            c.edit(field, text);
            assert_eq!(
                (c.status.text(), c.text(field)),
                (limit(named), text),
                "{field:?}={text}"
            );
        }
        // The BIAS field keeps its value; a value typed next draws no table nor chart with a refused range.
        let mut c = calc(Ma4To20, Unipolar, "0", "100");
        c.edit(Field::Max, &huge);
        assert_eq!(c.text(Field::Bias), "-25");
        c.edit(Field::Eng, "5");
        assert_eq!((c.status.text(), c.table()), (limit(Field::Max), None));
        // The limit itself is accepted; the BIAS it gives in 4-20 mA is past it and is still the app's own number.
        let mut c = calc(Ma4To20, Unipolar, "-1000000000", "1000000000");
        assert_eq!(
            (c.text(Field::Bias), c.text(Field::Scale), c.status),
            ("-1500000000", "1000000000", Status::InScale)
        );
        c.edit(Field::Scale, "1000000000");
        assert_eq!(
            (c.text(Field::Min), c.text(Field::Max), c.status),
            ("-1000000000", "1000000000", Status::InScale)
        );
        // Every cell of the largest range is a number written in full.
        let rows = analog_rows(&c);
        assert_eq!(
            (rows[0][1].as_str(), rows[1][1].as_str()),
            ("-1000000000", "-500000000")
        );
        assert!(
            rows.iter()
                .flatten()
                .all(|cell| cell != NO_VALUE && !cell.contains("e+"))
        );
        for max in ["0.000000000001", "-0.000000000001", "0.0000000000001", "0"] {
            let c = calc(Ma4To20, Unipolar, "0", max);
            assert_eq!(c.status.text(), "Mínimo igual ao máximo.", "{max}");
        }
        let c = calc(Ma4To20, Unipolar, "0", "0.000000000002");
        assert_eq!(c.status, Status::InScale);
    }

    // Python test_table_unipolar_steps_start_at_range_inf: the spreadsheet assumes min 0, the apps add min.
    #[test]
    fn unipolar_table_starts_at_min() {
        let expected = [
            (50., 4., 6553, "0x1999"),
            (75., 8., 13106, "0x3332"),
            (100., 12., 19660, "0x4ccc"),
            (125., 16., 26213, "0x6665"),
            (150., 20., 32767, "0x7fff"),
        ]
        .map(|(e, m, r, h)| (e, m, r, h.to_string()));
        assert_eq!(rows(Ma4To20, Unipolar, 50., 150.), expected);
    }

    #[test]
    fn analog_rows_current_value() {
        // 4-20 mA 0..80: INT16 10000 is 20 * 10000 / 32767 = 6.1037 mA, SCADA -20 + 100 * 10000 / 32767 = 10.5185.
        let want = ["Atual", "10.5185", "6.1037", "10000", "0x2710", "10.5185"];
        for (field, typed) in [(Field::Int16, "+10000"), (Field::Hex16, "2710")] {
            let mut c = calc(Ma4To20, Unipolar, "0", "80");
            c.edit(field, typed);
            let rows = analog_rows(&c);
            assert_eq!((rows.len(), &rows[1]), (6, &want.map(String::from).to_vec()), "{typed}");
        }
        // A value on a point marks that row instead of adding one.
        let mut c = calc(Ma4To20, Unipolar, "0", "80");
        c.edit(Field::Int16, "19660");
        let rows = analog_rows(&c);
        assert_eq!((rows.len(), rows[2][0].as_str()), (5, "Atual (50%)"));
    }

    #[test]
    fn caption_of_the_small_chart() {
        // Default calculator: 4-20 mA, 0..100, ENG 0 (INT16 6553).
        let mut c = Calc::default();
        assert_eq!(caption(&c).as_deref(), Some("BIAS: -25   SCALE: 100   (6553, 0)"));
        c.edit(Field::Int16, "16383");
        assert_eq!(
            caption(&c).as_deref(),
            Some("BIAS: -25   SCALE: 100   (16383, 37.4981)")
        );
        c.edit(Field::Int16, "abc");
        assert_eq!(caption(&c).as_deref(), Some("BIAS: -25   SCALE: 100"));
        // An invalid value has no point (chart, caption, "Atual"): the one before went on showing.
        c.edit(Field::Int16, "16383");
        c.edit(Field::Eng, "abc");
        assert_eq!(
            (c.int16(), c.text(Field::Int16), analog_rows(&c).len()),
            (None, "16383", 5)
        );
        assert_eq!(caption(&c).as_deref(), Some("BIAS: -25   SCALE: 100"));
        c.edit(Field::Scale, "x");
        assert_eq!(caption(&c), None);
    }

    // Float noise lost one count: x * 20 / x is not always 20, and 9083 came as 9082.999999999998.
    #[test]
    fn int16_is_the_exact_count_of_the_value() {
        for (max, eng, p, raw) in [("0.94", "0.94", Unipolar, "32767"), ("42.28", "27.0", Bipolar, "9083")] {
            let mut c = calc(Ma0To20, p, "0", max);
            c.edit(Field::Eng, eng);
            assert_eq!((c.text(Field::Int16), c.status), (raw, Status::InScale), "{max} {eng}");
        }
    }

    // 4 mA is 6553.4 counts and the RTU sends 6553, the count ENG 0 gives; one less is below 4 mA.
    #[test]
    fn first_count_of_4_20_ma_is_inside_the_scale() {
        for (field, text, out) in [
            (Field::Int16, "6553", false),
            (Field::Hex16, "0x1999", false),
            (Field::Int16, "32767", false),
            (Field::Int16, "6552", true),
        ] {
            let mut c = Calc::default();
            c.edit(field, text);
            assert_eq!(matches!(c.status, Status::OutOfScale(..)), out, "{text}");
        }
    }

    #[test]
    fn the_app_accepts_every_number_it_writes() {
        let range = |c: &Calc| [Field::Min, Field::Max, Field::Bias, Field::Scale].map(|f| c.text(f).to_string());
        // BIAS 0 came as -1.38778e-17 and 0.00008 as 8e-05, which the fields refuse.
        let mut c = calc(Ma0To20, Unipolar, "0", "0.11");
        c.edit(Field::Scale, "0.2");
        assert_eq!(
            (range(&c), c.status),
            (["0", "0.2", "0", "0.2"].map(String::from), Status::InScale)
        );
        let mut c = Calc::default();
        c.edit(Field::Bias, "-1,2499");
        c.edit(Field::Scale, "5");
        assert_eq!(range(&c), ["0.00008", "5", "-1,2499", "5"]);
        assert!(c.scaling.is_ok());
        let mut c = calc(Ma4To20, Unipolar, "0", "0.00005");
        c.edit(Field::Bias, "0");
        assert_eq!(range(&c), ["0.00001", "0.00005", "0", "0.00005"]);
        assert!(c.scaling.is_ok());
        // The residue is of the sum, not of the range: the small end of a large range stays.
        let mut c = calc(Ma0To20, Unipolar, "0.0001", "1000000000");
        c.edit(Field::Int16, "0");
        assert_eq!((c.text(Field::Bias), c.text(Field::Eng)), ("0.0001", "0.0001"));
        assert_eq!(analog_rows(&c)[0][1], "0.0001");
        // Editing BIAS keeps the maximum typed, also with more digits than a field writes.
        for max in ["123456.7", "1234567", "123456789.55"] {
            let mut c = calc(Ma4To20, Unipolar, "0", max);
            c.edit(Field::Bias, "-30000");
            assert_eq!(
                (c.text(Field::Max), c.scaling.unwrap().max),
                (max, max.parse().unwrap())
            );
        }
    }

    #[test]
    fn random_edits_never_rewrite_the_typed_field_nor_blank_another() {
        let mut seed: u64 = 7;
        let mut random = || {
            seed = (seed * 1103515245 + 12345) % 2147483648;
            seed as f64 / 2147483648.
        };
        let keys = [
            Field::Eng,
            Field::Ma,
            Field::Int16,
            Field::Hex16,
            Field::Min,
            Field::Max,
            Field::Bias,
            Field::Scale,
        ];
        let mut c = calc(Ma4To20, Unipolar, "0", "80");
        for _ in 0..5000 {
            let pick = (random() * 10.) as usize;
            if pick >= 8 {
                // Transducer or range switch, like the Web "transducer"/"faixa" keys.
                if random() < 0.5 {
                    c.set_transducer(if random() < 0.5 { Ma4To20 } else { Ma0To20 });
                } else {
                    c.set_polarity(if random() < 0.5 { Unipolar } else { Bipolar });
                }
                assert!(!(c.polarity == Bipolar && c.transducer == Ma4To20));
                continue;
            }
            let key = keys[pick];
            let text = match key {
                Field::Hex16 => format!("{:x}", (random() * 65536.) as i64),
                Field::Int16 => ((random() * 65536.) as i64 - 32768).to_string(),
                _ => fmt_num(((random() - 0.3) * 2000.).round() / 10.),
            };
            let before: Vec<String> = FIELDS.iter().map(|&f| c.text(f).to_string()).collect();
            c.edit(key, &text);
            assert_eq!(c.text(key), text);
            for (i, &f) in FIELDS.iter().enumerate() {
                assert!(
                    c.text(f) == before[i] || f == key || !c.text(f).is_empty(),
                    "{f:?} blanked"
                );
            }
        }
    }

    // Ten significant digits since 2.0.1 (six before), never with the exponent of "%g".
    #[test]
    fn number_text_is_python_g6() {
        assert_eq!(fmt_num(-25.0), "-25");
        assert_eq!(fmt_num(37.5), "37.5");
        assert_eq!(fmt_num(3.999755851924192), "3.999755852");
        assert_eq!(fmt_num(11.99987792596851), "11.99987793");
        assert_eq!(fmt_num(-0.0001526), "-0.0001526");
        assert_eq!(fmt_num(1234567.0), "1234567");
        assert_eq!(fmt_num(0.00001), "0.00001");
        assert_eq!(fmt_num(9.99999999995), "10");
        assert_eq!(fmt_num(-0.0), "0");
        assert_eq!(fmt_digits(-36.0, 10), "-36");
        // Past ten digits the rest are zeros.
        assert_eq!(fmt_num(-124999999874.6), "-124999999900");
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
            assert_eq!(parse_finite_float(t, Field::Eng), Ok(v as f64));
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
            assert_eq!(
                parse_int16(t).unwrap_err().text(),
                "INT16 fora de -32768 a 32767.",
                "{t:?}"
            );
            assert_eq!(
                parse_hex16(t).unwrap_err().text(),
                "HEX16 fora de 0x0000 a 0xffff.",
                "{t:?}"
            );
            assert_eq!(
                parse_finite_float(t, Field::Eng).unwrap_err().text(),
                "Valor de ENG inválido.",
                "{t:?}"
            );
            assert_eq!(
                parse_finite_float(t, Field::Ma).unwrap_err().text(),
                "Corrente (mA) inválida.",
                "{t:?}"
            );
        }
        for (t, v) in [("1,5", 1.5), ("-1.5", -1.5), (" +,5 ", 0.5), ("5.", 5.0)] {
            assert_eq!(parse_finite_float(t, Field::Eng), Ok(v));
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
            assert!(parse_finite_float(t, Field::Eng).is_err(), "{t:?}");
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
}
