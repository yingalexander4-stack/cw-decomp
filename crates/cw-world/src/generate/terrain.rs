//! Relief and river geometry shared with the campaign's field survey.
use super::{clamp01, smooth};
use crate::World;
use cw_math::value_noise_2d as noise;

pub(super) struct Shape {
    pub(super) height: f32,
    pub(super) enhanced_mountain: f32,
    pub(super) roughness: f32,
    pub(super) mask: f32,
}

/// Pure relief geometry shared by native voxel generation and the road-site survey.
#[inline]
pub(super) fn terrain_shape(
    x: i32,
    y: i32,
    hbase: f32,
    mf: f32,
    cell: &crate::region::Cell,
) -> Shape {
    let (xd, yd) = (f64::from(x), f64::from(y));
    let c_4234 = xd * 0.08 + 4234.0;
    let c_432a = xd * 0.08 + 432.0;
    let x01 = xd * 0.01;
    let c_423432 = xd * 0.05 + 423432.0;
    let c_34432 = x01 + 34432.0;
    let c_432b = xd * 0.04 + 432.0;
    let y08 = yd * 0.08;
    let n = noise(c_432b, yd * 0.04 + 432.0);
    let n2 = noise(c_432a, y08 + 432.0);
    // Both shaping factors form `1 - |n + n' * 0.05|` in double (Server.exe 0x518d27).
    let t = (1.0 - (f64::from(n) + f64::from(n2) * 0.05).abs()) as f32;
    let t = 1.0 - t * t * t;
    let a = t * t + 0.0;
    let n3 = noise(c_4234, y08 + 234.0);
    let n3d = f64::from(n3) * 0.05;
    let n4 = noise(c_423432, yd * 0.05 + 54352.0);
    let t = (1.0 - (n3d + f64::from(n4)).abs()) as f32;
    let t = 1.0 - t * t * t;
    let bfac = t * t + a;
    let mut mf2 = mf;
    if cell.kind == 6 || cell.kind == 13 {
        let nd = cell.norm_distance(i64::from(x) << 16, i64::from(y) << 16);
        let t = 1.0 - nd;
        let t = if t > 0.0 { t * t } else { 0.0 };
        let mut t = t * 2.0;
        if t > 1.0 {
            t = 1.0;
        }
        let t = 1.0 - t * t;
        let cfac = 1.0 - t * t;
        let n5 = noise(x01 + 985.0, yd * 0.01 + 98584.0);
        let t = clamp01(n5 * 1.3 + 1.0);
        mf2 = smooth(t) * cfac * 0.4 + mf;
    }
    let m = mf2 * bfac;
    let mask = smooth(clamp01(m * 1.25));
    let y01 = yd * 0.01;
    let n6 = noise(c_34432, y01 + 8992.0);
    // `(n6 + 1.5) * 60` is evaluated in double and rounded to float before the
    // multiplication by `mf` (`cvtps2pd`/`addsd`/`mulsd`/`cvtpd2ps`, Server.exe 0x519089).
    let height_f = ((f64::from(n6) + 1.5) * 60.0) as f32 * mf + m * 8.0 + hbase;
    Shape {
        height: height_f,
        enhanced_mountain: mf2,
        roughness: bfac,
        mask,
    }
}

pub(super) struct Valley {
    pub(super) water: f32,
    pub(super) floor: f32,
    pub(super) bed: f32,
    pub(super) erosion: f32,
}

#[inline]
pub(super) fn valley_section(
    xd: f64,
    yd: f64,
    t: f32,
    mf: f32,
    height_f: f32,
    bfac: f32,
    valley_h: f32,
) -> Valley {
    let t2 = 1.0 - t * t;
    let v = 1.0 - t2 * t2;
    let t3 = 1.0 - t * t;
    let w = 1.0 - t3 * t3 * t3 * t3;
    let n10 = noise(xd * 0.03 + 7635.0, yd * 0.03 + 123847.0);
    let d = clamp01((n10 * 10.0 + ((height_f - valley_h) - 20.0)) / 10.0);
    let e0 = 1.0 - d * d;
    let dd = 1.0 - d;
    let e = 1.0 - e0 * e0;
    let dd7 = dd * dd * dd * dd * dd * dd * dd;
    let water_h = ((mf * 20.0 + 4.0) * v + valley_h) * (1.0 - dd7) + (height_f + 2.0) * dd7;
    let f = bfac * mf * 6.0 + valley_h;
    let floor_h = (1.0 - w) * height_f + w * f + 2.0;
    Valley {
        water: water_h,
        floor: floor_h,
        bed: f,
        erosion: e,
    }
}

/// The highest solid and exposed liquid surface after the native terrain pass, before
/// trees, buildings or quest construction. No zone or random decoration is generated.
pub(crate) fn natural_surfaces(world: &World, x: i32, y: i32) -> Option<(i32, Option<i32>)> {
    let cell = world.cell_at_block(
        (x.div_euclid(256) * 256) + 128,
        (y.div_euclid(256) * 256) + 128,
    )?;
    let (xd, yd) = (f64::from(x), f64::from(y));
    let base = world.base_height(x, y);
    let mf = world.mountain_factor(x, y);
    let shape = terrain_shape(x, y, base, mf, cell);
    let mut solid = shape.height as i32 + 1;
    let valley = (noise(xd * 0.01 + 435.0, yd * 0.01 + 847.0) + 1.) * 20. + base;
    let check_lake = if valley < shape.height {
        let (a, b) = (world.seeds.f(0x800178), world.seeds.f(0x80017c));
        let t = 1.
            - (noise(xd * 0.005 + a, yd * 0.005 + b) + noise(a + xd * 0.01, b + yd * 0.01)).abs()
                * 4.;
        if t < 0. {
            false
        } else {
            let v = valley_section(xd, yd, t, mf, shape.height, shape.roughness, valley);
            if v.water > v.floor {
                let start = v.floor as i32;
                if start <= solid && (solid as f32) < v.water {
                    solid = start - 1;
                }
                solid = solid.max((v.floor - 1.) as i32);
                true
            } else {
                false
            }
        }
    } else {
        true
    };
    let mut water = 0;
    if check_lake
        && cell.kind == 4
        && cell.norm_distance(i64::from(x) << 16, i64::from(y) << 16) < 0.25
    {
        water = water.max((cell.height - 25.) as i32);
    }
    Some((solid, (water > solid).then_some(water)))
}
