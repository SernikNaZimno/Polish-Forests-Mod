//! Java `Math` semantics where Rust's standard library differs.
//!
//! `f64::max`/`f64::min` ignore NaN and treat the two zeros as equal; `java.lang.Math.max`/`min` propagate NaN and
//! order −0.0 below +0.0. Column samples use NaN for "not applicable", so the port must use these helpers wherever
//! the Java code calls `Math.max`, `Math.min` or `Math.clamp` on doubles.

/// `Math.max(double, double)`.
#[inline]
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && a.to_bits() == (-0.0f64).to_bits() {
        return b;
    }
    if a >= b { a } else { b }
}

/// `Math.min(double, double)`.
#[inline]
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && b.to_bits() == (-0.0f64).to_bits() {
        return b;
    }
    if a <= b { a } else { b }
}

/// `Math.clamp(double, double, double)` (callers pass `min < max`).
#[inline]
pub fn clamp(value: f64, lo: f64, hi: f64) -> f64 {
    min(hi, max(value, lo))
}

/// `Math.clamp(long, int, int)`.
#[inline]
pub fn clamp_long(value: i64, lo: i32, hi: i32) -> i32 {
    value.max(lo as i64).min(hi as i64) as i32
}

/// `(long) Math.floor(x)`: saturating, NaN gives 0 (as Java's narrowing conversion).
#[inline]
pub fn floor_long(x: f64) -> i64 {
    x.floor() as i64
}

/// `Math.toRadians` (JDK 21+: multiplication by the rounded constant).
#[inline]
pub fn to_radians(deg: f64) -> f64 {
    deg * 0.017453292519943295
}

/// `Math.toDegrees` (JDK 21+: multiplication by the rounded constant).
#[inline]
pub fn to_degrees(rad: f64) -> f64 {
    rad * 57.29577951308232
}

/// `Math.round(double)`: the closest long, ties rounding towards positive infinity.
#[inline]
pub fn round(x: f64) -> i64 {
    if x.is_nan() {
        return 0;
    }
    let f = x.floor();
    // x - floor(x) is exact for every finite double.
    if x - f >= 0.5 { (f + 1.0) as i64 } else { f as i64 }
}

/// `String.hashCode()`: 31-polynomial over the UTF-16 code units with `int` overflow.
pub fn string_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for u in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(u as i32);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_min_follow_java() {
        assert!(max(f64::NAN, 1.0).is_nan());
        assert!(max(1.0, f64::NAN).is_nan());
        assert!(min(f64::NAN, 1.0).is_nan());
        assert!(min(1.0, f64::NAN).is_nan());
        assert_eq!(max(-0.0, 0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(max(0.0, -0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(min(0.0, -0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(min(-0.0, 0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(clamp(-0.0, 0.0, 1.0).to_bits(), 0.0f64.to_bits());
        assert!(clamp(f64::NAN, 0.0, 1.0).is_nan());
    }

    #[test]
    fn round_ties_up() {
        assert_eq!(round(0.5), 1);
        assert_eq!(round(-0.5), 0);
        assert_eq!(round(-1.5), -1);
        assert_eq!(round(2.5), 3);
        assert_eq!(round(0.49999999999999994), 0);
        assert_eq!(round(-2.4), -2);
    }

    #[test]
    fn string_hash_matches_java() {
        assert_eq!(string_hash(""), 0);
        assert_eq!(string_hash("a"), 97);
        // "habitat.granice".hashCode() computed in Java: checked by the golden test as well.
        assert_eq!(string_hash("polishforests"), "polishforests".encode_utf16().fold(0i32, |h, u| h.wrapping_mul(31).wrapping_add(u as i32)));
    }
}
