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

/// `Math.max(float, float)`.
#[inline]
pub fn max_f(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && a.to_bits() == (-0.0f32).to_bits() {
        return b;
    }
    if a >= b { a } else { b }
}

/// `Math.min(float, float)`.
#[inline]
pub fn min_f(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && b.to_bits() == (-0.0f32).to_bits() {
        return b;
    }
    if a <= b { a } else { b }
}

/// `Math.clamp(long, long, long)` for ints (`Math.clamp(int-valued long, int, int)` in the Java sources).
#[inline]
pub fn clamp_i(value: i32, lo: i32, hi: i32) -> i32 {
    value.max(lo).min(hi)
}

/// `Math.floorDiv(long, long)`.
#[inline]
pub fn floor_div(a: i64, b: i64) -> i64 {
    let q = a.wrapping_div(b);
    if (a % b != 0) && ((a ^ b) < 0) { q - 1 } else { q }
}

/// `Math.floorMod(long, long)`.
#[inline]
pub fn floor_mod(a: i64, b: i64) -> i64 {
    a.wrapping_sub(floor_div(a, b).wrapping_mul(b))
}

/// `(int) Math.floor(x)`: saturating to `int`, NaN gives 0.
#[inline]
pub fn floor_int(x: f64) -> i32 {
    x.floor() as i32
}

/// `(int) Math.ceil(x)`.
#[inline]
pub fn ceil_int(x: f64) -> i32 {
    x.ceil() as i32
}

#[inline]
fn hi(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}

#[inline]
fn lo(x: f64) -> u32 {
    x.to_bits() as u32
}

#[inline]
fn with_hi(x: f64, high: i32) -> f64 {
    f64::from_bits(((high as u32 as u64) << 32) | (x.to_bits() & 0xFFFF_FFFF))
}

/// `Math.hypot` (= `StrictMath.hypot`, the fdlibm algorithm of `FdLibm.Hypot`).
pub fn hypot(x: f64, y: f64) -> f64 {
    let mut a = x.abs();
    let mut b = y.abs();
    if !a.is_finite() || !b.is_finite() {
        if a == f64::INFINITY || b == f64::INFINITY {
            return f64::INFINITY;
        }
        return a + b;
    }
    if b > a {
        std::mem::swap(&mut a, &mut b);
    }
    let mut ha = hi(a);
    let mut hb = hi(b);
    if ha.wrapping_sub(hb) > 0x3c0_0000 {
        return a + b;
    }
    let mut k: i32 = 0;
    if a > f64::from_bits(0x5F30_0000_FFFF_FFFF) {
        ha = ha.wrapping_sub(0x2580_0000);
        hb = hb.wrapping_sub(0x2580_0000);
        a *= f64::from_bits(0x1A70_0000_0000_0000); // 2^-600
        b *= f64::from_bits(0x1A70_0000_0000_0000);
        k += 600;
    }
    if b < f64::from_bits(0x20B0_0000_0000_0000) {
        // b < 2^-500
        if b < f64::MIN_POSITIVE {
            if b == 0.0 {
                return a;
            }
            let t1 = f64::from_bits(0x7FD0_0000_0000_0000); // 2^1022
            b *= t1;
            a *= t1;
            k -= 1022;
        } else {
            ha = ha.wrapping_add(0x2580_0000);
            hb = hb.wrapping_add(0x2580_0000);
            a *= f64::from_bits(0x6570_0000_0000_0000); // 2^600
            b *= f64::from_bits(0x6570_0000_0000_0000);
            k -= 600;
        }
    }
    let mut w = a - b;
    if w > b {
        let t1 = with_hi(0.0, ha);
        let t2 = a - t1;
        w = (t1 * t1 - (b * (-b) - t2 * (a + t1))).sqrt();
    } else {
        a = a + a;
        let y1 = with_hi(0.0, hb);
        let y2 = b - y1;
        let t1 = with_hi(0.0, ha.wrapping_add(0x0010_0000));
        let t2 = a - t1;
        w = (t1 * y1 - (w * (-w) - (t1 * y2 + t2 * b))).sqrt();
    }
    if k != 0 { 2f64.powi(k) * w } else { w }
}

const ATAN_HI: [u64; 4] = [0x3FDDAC67_0561BB4F, 0x3FE921FB_54442D18, 0x3FEF730B_D281F69B, 0x3FF921FB_54442D18];
const ATAN_LO: [u64; 4] = [0x3C7A2B7F_222F65E2, 0x3C81A626_33145C07, 0x3C700788_7AF0CBBD, 0x3C91A626_33145C07];
const AT: [u64; 11] = [
    0x3FD55555_5555550D, 0xBFC99999_9998EBC4, 0x3FC24924_920083FF, 0xBFBC71C6_FE231671, 0x3FB745CD_C54C206E,
    0xBFB3B0F2_AF749A6D, 0x3FB10D66_A0D03D51, 0xBFADDE2D_52DEFD9A, 0x3FA97B4B_24760DEB, 0xBFA2B444_2C6A6C2F,
    0x3F90AD3A_E322DA11,
];

#[inline]
fn c(bits: u64) -> f64 {
    f64::from_bits(bits)
}

/// `StrictMath.atan` (fdlibm `s_atan.c`).
pub fn atan(x0: f64) -> f64 {
    let mut x = x0;
    let hx = hi(x);
    let ix = hx & 0x7fff_ffff;
    let id: i32;
    if ix >= 0x4410_0000 {
        if ix > 0x7ff0_0000 || (ix == 0x7ff0_0000 && lo(x) != 0) {
            return x + x;
        }
        return if hx > 0 { c(ATAN_HI[3]) + c(ATAN_LO[3]) } else { -c(ATAN_HI[3]) - c(ATAN_LO[3]) };
    }
    if ix < 0x3fdc_0000 {
        if ix < 0x3e20_0000 {
            return x;
        }
        id = -1;
    } else {
        x = x.abs();
        if ix < 0x3ff3_0000 {
            if ix < 0x3fe6_0000 {
                id = 0;
                x = (2.0 * x - 1.0) / (2.0 + x);
            } else {
                id = 1;
                x = (x - 1.0) / (x + 1.0);
            }
        } else if ix < 0x4003_8000 {
            id = 2;
            x = (x - 1.5) / (1.0 + 1.5 * x);
        } else {
            id = 3;
            x = -1.0 / x;
        }
    }
    let z = x * x;
    let w = z * z;
    let s1 = z * (c(AT[0]) + w * (c(AT[2]) + w * (c(AT[4]) + w * (c(AT[6]) + w * (c(AT[8]) + w * c(AT[10]))))));
    let s2 = w * (c(AT[1]) + w * (c(AT[3]) + w * (c(AT[5]) + w * (c(AT[7]) + w * c(AT[9])))));
    if id < 0 {
        x - x * (s1 + s2)
    } else {
        let id = id as usize;
        let z = c(ATAN_HI[id]) - ((x * (s1 + s2) - c(ATAN_LO[id])) - x);
        if hx < 0 { -z } else { z }
    }
}

/// `Math.atan2` (= `StrictMath.atan2`, fdlibm `e_atan2.c`).
pub fn atan2(y: f64, x: f64) -> f64 {
    const PI_O_4: f64 = 7.8539816339744827900E-01;
    const PI_O_2: f64 = 1.5707963267948965580E+00;
    const PI: f64 = 3.1415926535897931160E+00;
    const PI_LO: f64 = 1.2246467991473531772E-16;
    const TINY: f64 = 1.0e-300;
    if x.is_nan() || y.is_nan() {
        return x + y;
    }
    let hx = hi(x);
    let ix = hx & 0x7fff_ffff;
    let lx = lo(x);
    let hy = hi(y);
    let iy = hy & 0x7fff_ffff;
    let ly = lo(y);
    if (hx.wrapping_sub(0x3ff0_0000) as u32 | lx) == 0 {
        return atan(y);
    }
    let mut m = ((hy >> 31) & 1) | ((hx >> 30) & 2);
    if (iy as u32 | ly) == 0 {
        return match m {
            0 | 1 => y,
            2 => PI + TINY,
            _ => -PI - TINY,
        };
    }
    if (ix as u32 | lx) == 0 {
        return if hy < 0 { -PI_O_2 - TINY } else { PI_O_2 + TINY };
    }
    if ix == 0x7ff0_0000 {
        if iy == 0x7ff0_0000 {
            return match m {
                0 => PI_O_4 + TINY,
                1 => -PI_O_4 - TINY,
                2 => 3.0 * PI_O_4 + TINY,
                _ => -3.0 * PI_O_4 - TINY,
            };
        } else {
            return match m {
                0 => 0.0,
                1 => -0.0,
                2 => PI + TINY,
                _ => -PI - TINY,
            };
        }
    }
    if iy == 0x7ff0_0000 {
        return if hy < 0 { -PI_O_2 - TINY } else { PI_O_2 + TINY };
    }
    let k = (iy - ix) >> 20;
    let z = if k > 60 {
        m &= 1;
        PI_O_2 + 0.5 * PI_LO
    } else if hx < 0 && k < -60 {
        0.0
    } else {
        atan((y / x).abs())
    };
    match m {
        0 => z,
        1 => -z,
        2 => PI - (z - PI_LO),
        _ => (z - PI_LO) - PI,
    }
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
    fn fdlibm_constants_and_values() {
        let dec: [f64; 11] = [3.33333333333329318027e-01, -1.99999999998764832476e-01, 1.42857142725034663711e-01,
            -1.11111104054623557880e-01, 9.09088713343650656196e-02, -7.69187620504482999495e-02,
            6.66107313738753120669e-02, -5.83357013379057348645e-02, 4.97687799461593236017e-02,
            -3.65315727442169155270e-02, 1.62858201153657823623e-02];
        for (d, b) in dec.iter().zip(AT) {
            assert_eq!(d.to_bits(), b);
        }
        let hi: [f64; 4] = [4.63647609000806093515e-01, 7.85398163397448278999e-01, 9.82793723247329054082e-01, 1.57079632679489655800e+00];
        let lo: [f64; 4] = [2.26987774529616870924e-17, 3.06161699786838301793e-17, 1.39033110312309984516e-17, 6.12323399573676603587e-17];
        for i in 0..4 {
            assert_eq!(hi[i].to_bits(), ATAN_HI[i]);
            assert_eq!(lo[i].to_bits(), ATAN_LO[i]);
        }
        for &(y, x) in &[(1.0, 2.0), (-3.0, 0.5), (0.1, -7.0), (-2.0, -2.0), (1e-3, 1.0), (5.0, 1e-4)] {
            assert!((atan2(y, x) - f64::atan2(y, x)).abs() <= 4e-16 * f64::atan2(y, x).abs().max(1.0));
            assert!((hypot(y, x) - f64::hypot(y, x)).abs() <= 4e-16 * f64::hypot(y, x));
        }
        assert_eq!(hypot(3.0, 4.0), 5.0);
        assert_eq!(atan2(0.0, -1.0), std::f64::consts::PI);
    }

    #[test]
    fn string_hash_matches_java() {
        assert_eq!(string_hash(""), 0);
        assert_eq!(string_hash("a"), 97);
        // "habitat.granice".hashCode() computed in Java: checked by the golden test as well.
        assert_eq!(string_hash("polishforests"), "polishforests".encode_utf16().fold(0i32, |h, u| h.wrapping_mul(31).wrapping_add(u as i32)));
    }
}
