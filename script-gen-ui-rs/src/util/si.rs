//! SI-prefix aware number parsing and formatting, ported from
//! `input-parser.util.ts`.

/// Exponent (power of ten) for an SI prefix character.
fn prefix_exponent(prefix: char) -> Option<i32> {
    Some(match prefix {
        'p' => -12,
        'n' => -9,
        'µ' | 'u' => -6,
        'm' => -3,
        'k' => 3,
        'M' => 6,
        'G' => 9,
        'T' => 12,
        _ => return None,
    })
}

/// SI prefix for a multiple-of-three exponent.
fn exponent_prefix(exponent: i32) -> Option<&'static str> {
    Some(match exponent {
        -12 => "p",
        -9 => "n",
        -6 => "µ",
        -3 => "m",
        0 => "",
        3 => "k",
        6 => "M",
        9 => "G",
        12 => "T",
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
struct Parsed {
    value: f64,
    exponent: i32,
    prefix: Option<char>,
    base_unit: Option<String>,
}

/// Equivalent of the regex
/// `^(-?[\d.]+)(e([+-]?\d+))?\s*([a-zA-Zµ]?)\s*([a-zA-Z]+)?$`.
fn parse(input: &str) -> Option<Parsed> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    let mut number = String::new();
    if chars.get(i) == Some(&'-') {
        number.push('-');
        i += 1;
    }
    let digits_start = i;
    while let Some(c) = chars.get(i) {
        if c.is_ascii_digit() || *c == '.' {
            number.push(*c);
            i += 1;
        } else {
            break;
        }
    }
    if i == digits_start {
        return None;
    }
    let value: f64 = number.parse().ok()?;

    let mut exponent = 0;
    if chars.get(i) == Some(&'e') {
        let mut j = i + 1;
        let mut exp = String::new();
        if matches!(chars.get(j), Some('+' | '-')) {
            exp.push(chars[j]);
            j += 1;
        }
        let exp_digits = j;
        while let Some(c) = chars.get(j) {
            if c.is_ascii_digit() {
                exp.push(*c);
                j += 1;
            } else {
                break;
            }
        }
        if j > exp_digits {
            exponent = exp.parse().ok()?;
            i = j;
        }
    }

    while chars.get(i).is_some_and(|c| c.is_whitespace()) {
        i += 1;
    }

    let mut prefix = None;
    if let Some(c) = chars.get(i) {
        if c.is_ascii_alphabetic() || *c == 'µ' {
            prefix = Some(*c);
            i += 1;
        }
    }

    while chars.get(i).is_some_and(|c| c.is_whitespace()) {
        i += 1;
    }

    let mut base_unit = String::new();
    while let Some(c) = chars.get(i) {
        if c.is_ascii_alphabetic() {
            base_unit.push(*c);
            i += 1;
        } else {
            break;
        }
    }

    if i != chars.len() {
        return None;
    }

    Some(Parsed {
        value,
        exponent,
        prefix,
        base_unit: (!base_unit.is_empty()).then_some(base_unit),
    })
}

/// Formats `input` as a value with an SI prefix and unit (e.g. `"1.5 mV"`).
/// Returns `None` when the input does not parse.
#[must_use]
pub fn parse_scientific_input(input: &str, unit: Option<&str>) -> Option<String> {
    let parsed = parse(input.trim())?;
    let unit_str = parsed.base_unit.as_deref().or(unit).unwrap_or("");

    let mut numeric = parsed.value * 10f64.powi(parsed.exponent);
    if numeric == 0.0 {
        return Some(format!("0 {unit_str}"));
    }

    let existing = parsed.prefix.and_then(prefix_exponent).unwrap_or(0);
    numeric *= 10f64.powi(existing);

    let final_exponent = ((numeric.abs().log10() / 3.0).floor() * 3.0) as i32;
    let scaled = numeric / 10f64.powi(final_exponent);
    let rounded = (scaled * 1000.0).round() / 1000.0;
    let prefix =
        exponent_prefix(final_exponent).map_or_else(|| format!("e{final_exponent}"), String::from);

    Some(format!("{} {prefix}{unit_str}", format_number(rounded)))
}

/// Parses an SI-prefixed string into a plain number. Returns `None` for invalid
/// input or when the entered unit does not match `unit`.
#[must_use]
pub fn parse_to_decimal(input: &str, unit: Option<&str>) -> Option<f64> {
    let parsed = parse(input.trim())?;
    if let Some(base) = &parsed.base_unit {
        if Some(base.as_str()) != unit {
            return None;
        }
    }
    let existing = parsed.prefix.and_then(prefix_exponent).unwrap_or(0);
    let value = parsed.value * 10f64.powi(parsed.exponent) * 10f64.powi(existing);
    value.is_finite().then_some(value)
}

/// Formats a float the way JavaScript's default `Number.toString` would for
/// values already rounded to three decimals (no trailing zeros).
#[must_use]
pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        let s = format!("{value}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Formats a plain number into an SI-prefixed display string
/// (`format_si(0.0015, "V") == "1.5 mV"`).
#[must_use]
pub fn format_si(value: f64, unit: &str) -> String {
    parse_scientific_input(&format!("{value}"), Some(unit))
        .unwrap_or_else(|| format!("{value} {unit}"))
}

/// Compact SI tick label with three significant digits and no space, like
/// Plotly's `.3~s` format: `format_tick(0.0015, "s") == "1.5ms"`.
#[must_use]
pub fn format_tick(value: f64, unit: &str) -> String {
    if value == 0.0 || !value.is_finite() {
        return format!("0{unit}");
    }
    let exponent = ((value.abs().log10() / 3.0).floor() * 3.0) as i32;
    let scaled = value / 10f64.powi(exponent);
    let digits = 3 - (scaled.abs().log10().floor() as i32 + 1);
    let factor = 10f64.powi(digits.max(0));
    let rounded = (scaled * factor).round() / factor;
    let prefix = exponent_prefix(exponent).map_or_else(|| format!("e{exponent}"), String::from);
    format!("{}{prefix}{unit}", format_number(rounded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prefixes() {
        assert_eq!(parse_to_decimal("1.5mV", Some("V")), Some(0.0015));
        assert_eq!(parse_to_decimal("2 kA", Some("A")), Some(2000.0));
        assert_eq!(parse_to_decimal("3uV", Some("V")), Some(3e-6));
        assert_eq!(parse_to_decimal("1e-3", Some("V")), Some(1e-3));
        assert_eq!(parse_to_decimal("1e-3 m", Some("V")), Some(1e-6));
    }

    #[test]
    fn rejects_invalid() {
        assert_eq!(parse_to_decimal("abc", Some("V")), None);
        assert_eq!(parse_to_decimal("1 mA", Some("V")), None);
        assert_eq!(parse_to_decimal("", Some("V")), None);
    }

    #[test]
    fn rejects_non_finite() {
        assert_eq!(parse_to_decimal("1e309", None), None);
        assert_eq!(parse_to_decimal("1e308 T", Some("V")), None);
        assert_eq!(parse_to_decimal("-1e309", None), None);
    }

    #[test]
    fn formats_scientific() {
        assert_eq!(
            parse_scientific_input("0.0015", Some("V")).unwrap(),
            "1.5 mV"
        );
        assert_eq!(parse_scientific_input("1500", Some("A")).unwrap(), "1.5 kA");
        assert_eq!(parse_scientific_input("0", Some("V")).unwrap(), "0 V");
        assert_eq!(parse_scientific_input("1", Some("s")).unwrap(), "1 s");
        assert_eq!(parse_scientific_input("-2.5", Some("V")).unwrap(), "-2.5 V");
        assert_eq!(parse_scientific_input("abc", Some("V")), None);
    }

    #[test]
    fn formats_ticks() {
        assert_eq!(format_tick(0.0015, "s"), "1.5ms");
        assert_eq!(format_tick(0.0, "s"), "0s");
        assert_eq!(format_tick(123.456, "s"), "123s");
        assert_eq!(format_tick(2.0, " V"), "2 V");
        assert_eq!(format_tick(-0.5, " A"), "-500m A");
    }
}
