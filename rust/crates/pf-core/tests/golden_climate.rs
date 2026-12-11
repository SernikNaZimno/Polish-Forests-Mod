//! `PolandClimate.temperature` and `noise` against Java (section `climate` of `GoldenDump`), bit for bit.

use pf_core::climate;
use pf_core::surface::vertical::VerticalScale;

#[test]
fn temperature_matches_java() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/climate.txt")).unwrap();
    let mut n = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (input, output) = line.split_once(": ").unwrap();
        let i: Vec<i64> = input.split_whitespace().map(|v| v.parse().unwrap()).collect();
        let o: Vec<i64> = output.split_whitespace().map(|v| v.parse().unwrap()).collect();
        let scale = if i[0] == 1 { VerticalScale::GAMEPLAY } else { VerticalScale::REAL };
        let base = f32::from_bits(i[1] as u32);
        let (x, y, z) = (i[2] as i32, i[3] as i32, i[4] as i32);
        assert_eq!(climate::noise(x, z).to_bits() as i64, o[1], "noise at {line}");
        assert_eq!(climate::temperature(base, scale, x, y, z).to_bits() as i32 as i64, o[0], "temperature at {line}");
        n += 1;
    }
    assert_eq!(n, 4000);
}
