//! Java's `String.format(Locale.ROOT, "%.Nf", v)` for the numbers of the messages.

/// `String.format(Locale.ROOT, "%.<prec>f", v)`: Java rounds the shortest decimal representation of the double
/// (`Double.toString`'s digits) half up, where Rust's `{:.N}` rounds the exact binary value half to even (0.25 → "0.3"
/// in Java, "0.2" in Rust).
pub fn fixed(v: f64, prec: usize) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let negative = v.is_sign_negative();
    // The shortest round-trip digits: "d.ddde±x".
    let s = format!("{:e}", v.abs());
    let (mantissa, exp) = s.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent");
    let mut digits: Vec<u8> = mantissa.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();
    // value = 0.d1d2d3… · 10^point
    let mut point = exp + 1;
    if point <= 0 {
        let pad = (1 - point) as usize;
        digits.splice(0..0, std::iter::repeat_n(0, pad));
        point += pad as i32;
    }
    let keep = (point + prec as i32) as usize;
    while digits.len() <= keep {
        digits.push(0);
    }
    let up = digits[keep] >= 5;
    digits.truncate(keep);
    if up {
        let mut i = keep;
        loop {
            if i == 0 {
                digits.insert(0, 1);
                point += 1;
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let point = point as usize;
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    let int: String = digits[..point].iter().map(|d| (b'0' + d) as char).collect();
    let int = int.trim_start_matches('0');
    out.push_str(if int.is_empty() { "0" } else { int });
    if prec > 0 {
        out.push('.');
        out.extend(digits[point..].iter().map(|d| (b'0' + d) as char));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::fixed;

    #[test]
    fn rounds_like_java() {
        assert_eq!(fixed(0.25, 1), "0.3");
        assert_eq!(fixed(0.35, 1), "0.4");
        assert_eq!(fixed(2.5, 0), "3");
        assert_eq!(fixed(1.005, 2), "1.01");
        assert_eq!(fixed(123.456, 1), "123.5");
        assert_eq!(fixed(0.04, 1), "0.0");
        assert_eq!(fixed(-0.04, 1), "-0.0");
        assert_eq!(fixed(-1.25, 1), "-1.3");
        assert_eq!(fixed(9.96, 1), "10.0");
        assert_eq!(fixed(99.5, 0), "100");
        assert_eq!(fixed(0.0, 2), "0.00");
        assert_eq!(fixed(1234.0, 0), "1234");
        assert_eq!(fixed(1e-7, 2), "0.00");
        assert_eq!(fixed(300.0, 0), "300");
        assert_eq!(fixed(0.001, 0), "0");
        assert_eq!(fixed(0.5, 0), "1");
    }
}
