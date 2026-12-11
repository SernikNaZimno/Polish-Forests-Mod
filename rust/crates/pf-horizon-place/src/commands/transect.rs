//! Step S9 (`Transect`): a transect from the bank of the nearest watercourse outwards, for the belts of a few blocks
//! along the water (`find zone montane_tall_herbs`), which a lattice of tens of meters misses. From a point near a bank
//! it walks down the distance to the channel (about 1 m per meter) to the bank, then tests columns every [`STEP`] m
//! along the direction away from the channel, from a little inside the channel to the given length.

use super::super::world::PolandWorld;
use super::targets::code;

/// Spacing of the tested columns (m).
pub const STEP: f64 = 0.5;
/// Start of the transect inside the channel (m), for belts on the bank line and in the channel.
pub const INSIDE: f64 = 4.0;
/// Steps of the walk to the bank.
const WALK: i32 = 8;
/// Distance for the gradient of the distance to the channel (m).
const H: f64 = 1.0;

/// The first column of the transect from the bank near (x, z) that passes the test, [x, z], or `None` when the point
/// lies farther than `band` from a channel or no column of the transect passes.
pub fn from_bank(world: &PolandWorld, x: f64, z: f64, band: f64, length: f64, test: &dyn Fn(i32) -> bool) -> Option<[f64; 2]> {
    let model = world.model();
    let distance = |x: f64, z: f64| model.sample(x, z).waters.channel_dist;
    let (mut x, mut z) = (x, z);
    let mut d = distance(x, z);
    if !(d <= band) {
        return None;
    }
    let (mut ux, mut uz) = (0.0, 0.0);
    for _ in 0..WALK {
        let gx = distance(x + H, z) - distance(x - H, z);
        let gz = distance(x, z + H) - distance(x, z - H);
        let len = pf_core::jmath::hypot(gx, gz);
        if !(len > 1e-9) {
            return None;
        }
        ux = gx / len;
        uz = gz / len;
        if d.abs() < STEP {
            break;
        }
        x -= ux * d;
        z -= uz * d;
        d = distance(x, z);
        if !d.is_finite() {
            return None;
        }
    }
    let mut t = -INSIDE;
    while t <= length {
        let qx = x + ux * t;
        let qz = z + uz * t;
        if test(code(world, qx, qz)) {
            return Some([qx, qz]);
        }
        t += STEP;
    }
    None
}
