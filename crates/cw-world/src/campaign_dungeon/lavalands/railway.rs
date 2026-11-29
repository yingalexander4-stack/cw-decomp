//! The freight line is laid from the bottom up: crushed basalt, transverse
//! sleepers, then two continuous running rails. Patrol crossings are boarded
//! flush with the rails, as are the public crossing and the loading platform.
use super::{BASALT, BRASS, Block, Builder, Point, RUST, Road, route, way};
use crate::campaign_dungeon::{layout_guard_offset, guard_count, halls::Hall, patrol_circuit, shade};
use crate::surface::Finish;
use crate::zone::AIR_BLOCK;

const STEEL: Block = [146, 144, 137, Finish::Iron as u8];
const TIE: Block = [118, 84, 58, Finish::Planks as u8];
const BALLAST: Block = [96, 83, 78, 1];
const FRAME: Block = [55, 60, 61, Finish::Iron as u8];
const RIM: Block = [98, 99, 96, Finish::Iron as u8];
const PLANK: Block = [151, 109, 73, Finish::Planks as u8];
const PAINT: Block = [76, 108, 91, Finish::Iron as u8];
const COAL: Block = [43, 43, 46, 1];

/// The higher-priority component survives where two tracks meet at a turnout.
pub(super) fn lay_track(b: &mut Builder<'_>, [x, y, z]: Point, across: f32, station: i32) -> Block {
    let previous = b.zone.block(b.x + x, b.y + y, b.floor + z);
    let on_tie = station.rem_euclid(4) == 0;
    let material = if (across.abs() - 3.0).abs() <= 0.68 || previous == STEEL {
        STEEL
    } else if across.abs() <= 4.3 && on_tie || previous == TIE {
        TIE
    } else {
        BALLAST
    };
    // Individual rail lengths bridge the gap between timber ties. A continuous
    // ballast subgrade also gives the raised viaduct a coherent underside.
    let support = if material == STEEL {
        let old_support = b.zone.block(b.x + x, b.y + y, b.floor + z - 1);
        if on_tie || old_support == TIE {
            TIE
        } else {
            AIR_BLOCK
        }
    } else {
        BASALT
    };
    b.put(x, y, z - 1, support);
    b.put(x, y, z - 2, shade(BALLAST, -8));
    material
}

pub(super) fn freight_yard(b: &mut Builder<'_>) {
    // Outside the encounter courts, a long passing loop reaches the raised
    // turntable. The original inner haul line branches off at both ends.
    let line = [
        [-91, -23, 7],
        [-100, -34, 6],
        [-102, -55, 4],
        [-102, -94, 3],
        [-98, -102, 3],
        [-89, -107, 3],
        [-80, -108, 3],
        [68, -108, 3],
        [83, -104, 3],
        [95, -94, 4],
        [106, -79, 6],
        [112, -61, 8],
        [112, 15, 13],
        [107, 34, 15],
        [98, 49, 18],
        [90, 54, 18],
        [90, 65, 18],
    ];
    // Build the turntable into a bank of local rock before laying the
    // approach rails over it. Keep higher native outcrops where they exist.
    for dx in -25i32..=25 {
        for dy in -25i32..=25 {
            let radius = (dx as f32).hypot(dy as f32);
            if !(15.0..25.0).contains(&radius) {
                continue;
            }
            let (x, y) = (90 + dx, 69 + dy);
            let noise = (dx.div_euclid(3) ^ dy.div_euclid(3)).rem_euclid(3) - 1;
            let top = b.floor + ((25. - radius) * 1.25).round() as i32 + noise;
            if top > crate::campaign_dungeon::surface(b.zone, b.x + x, b.y + y) {
                b.grade(x, y, top, shade(BASALT, (noise * 4) as i16));
            }
        }
    }
    route(b, super::RAIL[6], &line, 5, Road::Freight);
    // A headshunt, loading siding and both switch levers sit in sight of the gate.
    route(
        b,
        [-13, -108, 3],
        &[[-23, -109, 3], [-43, -115, 3], [-82, -115, 3]],
        4,
        Road::Freight,
    );
    route(
        b,
        super::RAIL[1],
        &[[42, -91, 3], [50, -101, 3], [62, -108, 3]],
        4,
        Road::Freight,
    );
    switch_stand(b, [-23, -101, 3]);
    switch_stand(b, [63, -101, 3]);
    buffer_stop(b, [-83, -115, 3]);

    // A steam shunter waiting on the lead; loaded and empty tubs are coupled
    // along the siding. The wheels actually sit above the two running rails.
    shunter(b, [-65, -108, 3]);
    ore_tub(b, [-58, -115, 3], true);
    ore_tub(b, [-71, -115, 3], false);
    loading_dock(b);
    turntable(b);
    // The embankment crosses lava gullies of different depths in each seed.
    // Fit both feet of every trestle bent to the real ground under its track.
    let mut from = super::RAIL[6];
    for to in line {
        bridge_piers(b, from, to);
        from = to;
    }
}

fn bridge_piers(b: &mut Builder<'_>, a: Point, end: Point) {
    let dx = (end[0] - a[0]) as f32;
    let dy = (end[1] - a[1]) as f32;
    let len = dx.hypot(dy);
    let bays = (len / 12.).ceil() as i32;
    let landing = 10_f32.min(len * 0.25);
    let offset = [
        (4. * dy / len).round() as i32,
        (-4. * dx / len).round() as i32,
    ];
    for bay in 0..bays {
        let t = (bay as f32 + 0.5) / bays as f32;
        let x = a[0] + (dx * t).round() as i32;
        let y = a[1] + (dy * t).round() as i32;
        let slope = ((len * t - landing) / (len - 2. * landing)).clamp(0., 1.);
        let cap = a[2] + ((end[2] - a[2]) as f32 * slope).round() as i32 - 3;
        let mut feet = [[0; 3]; 2];
        for (i, side) in [-1, 1].into_iter().enumerate() {
            let (xx, yy) = (x + side * offset[0], y + side * offset[1]);
            let ground = (-32..=cap)
                .rev()
                .find(|&z| !matches!(b.zone.block(b.x + xx, b.y + yy, b.floor + z)[3] & 31, 0 | 2))
                .unwrap_or(-32);
            feet[i] = [xx, yy, ground];
            if ground < cap {
                b.slab([xx, yy, ground + 1], [xx, yy, cap], PLANK);
                b.slab(
                    [xx - 1, yy - 1, ground],
                    [xx + 1, yy + 1, ground + 1],
                    Finish::Ashlar.apply(BASALT),
                );
            }
        }
        let [l, r] = feet;
        if l[2].min(r[2]) < cap {
            b.beam([l[0], l[1], cap], [r[0], r[1], cap], 0, FRAME);
        }
        if l[2].max(r[2]) < cap - 4 {
            b.beam([l[0], l[1], l[2] + 2], [r[0], r[1], cap - 1], 0, PLANK);
            b.beam([r[0], r[1], r[2] + 2], [l[0], l[1], cap - 1], 0, PLANK);
        }
    }
}

fn switch_stand(b: &mut Builder<'_>, [x, y, z]: Point) {
    b.slab([x - 2, y - 1, z - 1], [x + 2, y + 1, z], PLANK);
    b.slab([x, y, z + 1], [x + 1, y, z + 3], FRAME);
    b.beam([x, y, z + 3], [x - 2, y, z + 5], 0, RIM);
    b.put(x - 2, y, z + 6, BRASS);
    b.put(x + 1, y, z + 4, [205, 96, 62, 1]);
}

fn buffer_stop(b: &mut Builder<'_>, [x, y, z]: Point) {
    for side in [-3, 3] {
        b.beam([x + 4, y + side, z], [x, y + side, z + 3], 0, FRAME);
        b.slab([x, y + side, z], [x, y + side, z + 3], FRAME);
    }
    b.slab([x - 1, y - 4, z + 3], [x + 1, y + 4, z + 4], PLANK);
    for dy in [-3, 3] {
        b.put(x + 2, y + dy, z + 4, [176, 85, 61, 1]);
    }
}

fn axle(b: &mut Builder<'_>, [x, y, z]: Point) {
    b.slab([x, y - 3, z + 2], [x, y + 3, z + 2], FRAME);
    for s in [-3, 3] {
        // The octagonal profile at each end of an axle leaves light around
        // the wheels, including beneath the wagon frame.
        b.slab([x - 1, y + s, z + 2], [x + 1, y + s, z + 2], RIM);
        b.slab([x, y + s, z + 1], [x, y + s, z + 3], RIM);
    }
}

fn ore_tub(b: &mut Builder<'_>, [x, y, z]: Point, loaded: bool) {
    for dx in [-3, 3] {
        axle(b, [x + dx, y, z]);
    }
    b.slab([x - 5, y - 2, z + 3], [x + 5, y + 2, z + 3], FRAME);
    b.slab([x - 4, y - 2, z + 4], [x + 4, y + 2, z + 4], PLANK);
    for s in [-1, 1] {
        b.slab([x - 5, y + 3 * s, z + 5], [x + 5, y + 3 * s, z + 7], PLANK);
        b.slab([x + 5 * s, y - 3, z + 5], [x + 5 * s, y + 3, z + 7], PLANK);
        for dx in [-4, 0, 4] {
            b.slab(
                [x + dx, y + 3 * s, z + 5],
                [x + dx, y + 3 * s, z + 7],
                FRAME,
            );
        }
    }
    if loaded {
        for dx in -4i32..=4 {
            for dy in -2i32..=2 {
                let high = 8 - (dx.abs() / 2 + dy.abs()).min(3);
                b.slab(
                    [x + dx, y + dy, z + 5],
                    [x + dx, y + dy, z + high],
                    shade(COAL, 3 * (dx - dy).rem_euclid(4) as i16),
                );
            }
        }
    }
    b.slab([x - 7, y, z + 3], [x - 5, y, z + 3], FRAME);
}

fn shunter(b: &mut Builder<'_>, [x, y, z]: Point) {
    for dx in [-6, 0, 6] {
        axle(b, [x + dx, y, z]);
    }
    b.slab([x - 9, y - 2, z + 3], [x + 9, y + 2, z + 4], FRAME);
    for dy in [-4, 4] {
        b.slab([x - 6, y + dy, z + 2], [x + 6, y + dy, z + 2], RUST);
    }
    // Long horizontal boiler, domed ends, burnished hoops and tapered stack.
    for dx in -3i32..=8 {
        for dy in -3i32..=3 {
            for dz in -3i32..=3 {
                if dy * dy + dz * dz <= if dx == 8 { 5 } else { 10 } {
                    b.put(
                        x + dx,
                        y + dy,
                        z + 7 + dz,
                        if dx == 1 || dx == 6 { BRASS } else { PAINT },
                    );
                }
            }
        }
    }
    b.slab([x + 4, y - 1, z + 10], [x + 5, y + 1, z + 12], FRAME);
    b.slab([x + 3, y - 2, z + 13], [x + 6, y + 2, z + 13], RIM);
    b.slab([x - 2, y - 1, z + 10], [x, y + 1, z + 10], BRASS);
    b.put(x - 1, y, z + 11, BRASS);
    // Four cab pillars frame genuinely open windows.
    b.slab([x - 9, y - 3, z + 5], [x - 4, y + 3, z + 6], PAINT);
    for dx in [-9, -4] {
        for dy in [-3, 3] {
            b.slab([x + dx, y + dy, z + 7], [x + dx, y + dy, z + 10], PAINT);
        }
    }
    b.slab([x - 10, y - 4, z + 11], [x - 3, y + 4, z + 11], FRAME);
    b.slab([x - 9, y - 3, z + 12], [x - 4, y + 3, z + 12], RIM);
    b.put(x + 9, y, z + 7, b.t.light);
}

fn loading_dock(b: &mut Builder<'_>) {
    b.slab([-87, -101, 0], [-70, -96, 2], BASALT);
    b.slab([-87, -101, 3], [-70, -96, 3], PLANK);
    for x in [-87, -71] {
        b.slab([x, -99, 4], [x + 1, -98, 13], PLANK);
        b.beam([x, -99, 10], [x + 3, -99, 13], 0, PLANK);
    }
    b.slab([-87, -99, 13], [-70, -98, 14], FRAME);
    b.slab([-80, -105, 14], [-79, -98, 15], FRAME);
    b.slab([-80, -104, 9], [-80, -104, 13], RIM);
    b.beam([-80, -104, 9], [-78, -104, 7], 0, FRAME);
    b.put(-77, -104, 8, FRAME);
    for x in [-85, -81, -77] {
        b.slab([x, -97, 4], [x + 2, -96, 5], PLANK);
        b.put(x + 1, -97, 5, FRAME);
    }
}

fn turntable(b: &mut Builder<'_>) {
    // A pivot bridge above an actual circular inspection pit. A handrail and
    // operator's cabin distinguish it from the sawtooth-roofed engine shed.
    let [cx, cy, z] = [90, 69, 18];
    for dx in -15i32..=15 {
        for dy in -15i32..=15 {
            let r = dx * dx + dy * dy;
            if r > 225 {
                continue;
            }
            let (x, y) = (cx + dx, cy + dy);
            let rim = r >= 196;
            b.grade(
                x,
                y,
                b.floor + if rim { z - 1 } else { z - 5 },
                if rim { RIM } else { BASALT },
            );
            if dx.abs() <= 5 {
                b.put(x, y, z - 1, PLANK);
                if dx.abs() == 4 || dy % 5 == 0 {
                    b.put(x, y, z - 2, FRAME);
                }
            }
            if r <= 6 {
                b.slab([x, y, z - 4], [x, y, z - 2], RIM);
            }
            if dx.abs() == 3 {
                b.put(x, y, z, STEEL);
            }
            if dx.abs() == 5 && dy % 4 == 0 && dy.abs() < 12 {
                b.slab([x, y, z], [x, y, z + 3], FRAME);
            }
        }
    }
    for side in [-5, 5] {
        b.slab(
            [cx + side, cy - 11, z + 3],
            [cx + side, cy + 11, z + 3],
            RIM,
        );
    }
    b.slab([cx + 6, cy + 3, z - 3], [cx + 10, cy + 8, z - 1], BASALT);
    for dx in [6, 10] {
        for dy in [3, 8] {
            b.slab([cx + dx, cy + dy, z], [cx + dx, cy + dy, z + 5], PLANK);
        }
    }
    b.slab([cx + 5, cy + 2, z + 6], [cx + 11, cy + 9, z + 6], FRAME);
    b.slab([cx + 6, cy + 4, z], [cx + 8, cy + 7, z + 2], PAINT);
    way(b, [90, 83, 18], [90, 99, 18], 4, Road::Freight);
    for s in [-3, 3] {
        b.slab([90 + s, 99, 18], [90 + s, 99, 21], FRAME);
    }
    b.slab([85, 99, 21], [95, 99, 21], PLANK);
}

/// Build the rail cross-section after encounter courts and walkways have
/// settled their floors. At crossing points the timber decking sits flush
/// with the railhead; between crossings, feet can walk down into the ballast.
pub(in crate::campaign_dungeon) fn cut_track_beds(b: &mut Builder<'_>, halls: &[Hall]) {
    let mut crossing = vec![false; 65536];
    let mut reserve = |x: i32, y: i32, r: i32| {
        for xx in x - r..=x + r {
            for yy in y - r..=y + r {
                if (-128..128).contains(&xx) && (-128..128).contains(&yy) {
                    crossing[((xx + 128) + 256 * (yy + 128)) as usize] = true;
                }
            }
        }
    };
    for (room, h) in halls.iter().enumerate() {
        let [cx, cy, _] = h.center;
        reserve(cx, cy, 2);
        if room + 1 == halls.len() {
            reserve(cx, cy, 21);
            continue;
        }
        for m in 0..guard_count(5, 1, room) {
            let [dx, dy] = layout_guard_offset(5, 1, 1, room, m);
            let route = patrol_circuit(5, 1, 1, room, m).unwrap_or([[0, 0]; 4]);
            for leg in 0..4 {
                let aa = route[leg];
                let bb = route[(leg + 1) % 4];
                let len = (aa[0] - bb[0]).abs().max((aa[1] - bb[1]).abs()).max(1);
                for k in 0..=len {
                    reserve(
                        cx + dx + aa[0] + (bb[0] - aa[0]) * k / len,
                        cy + dy + aa[1] + (bb[1] - aa[1]) * k / len,
                        3,
                    );
                }
            }
        }
    }
    // The wide entrance and warehouse yards can reach the freight main line.
    // Relay its straight run after grading; the crossing below then boards it flush.
    for x in -80..=68 {
        for dy in -4..=4 {
            let y = -108 + dy;
            let rail = lay_track(b, [x, y, 3], dy as f32, x);
            b.put(x, y, 3, rail);
        }
    }
    for y in -120..=110 {
        for x in -113..=117 {
            let wx = b.x + x;
            let wy = b.y + y;
            let level = crossing[((x + 128) + 256 * (y + 128)) as usize];
            for z in 0..=20 {
                let base = b.zone.block(wx, wy, b.floor + z);
                if base != TIE && base != BALLAST {
                    continue;
                }
                if b.zone.block(wx, wy, b.floor + z + 1)[3] & 31 != 0 {
                    continue;
                }
                if level {
                    if base == BALLAST {
                        b.put(x, y, z, shade(PLANK, (y.rem_euclid(4) * 2) as i16));
                    }
                    continue;
                }
                b.put(x, y, z, AIR_BLOCK);
                if base == TIE {
                    b.put(x, y, z - 1, TIE);
                } else {
                    b.put(x, y, z - 1, AIR_BLOCK);
                    let aggregate =
                        (x.wrapping_mul(7919) ^ y.wrapping_mul(2363)).rem_euclid(15) as i16;
                    b.put(x, y, z - 2, shade(BALLAST, aggregate - 7));
                }
                break;
            }
        }
    }
    // The signed entrance corridor is cut through the track loop earlier in
    // generation. Lay its level crossing last so the approach cannot slice the
    // steel rails in two, and step the road down to the local ground at each end.
    for y in -119..=-98 {
        let z = match y {
            -119..=-117 => 0,
            -116 => 1,
            -115 | -101 => 2,
            -100..=-98 => 1,
            _ => 3,
        };
        for x in -8..=5 {
            let cap = if (y + 108i32).abs() == 3 {
                STEEL
            } else {
                shade(PLANK, ((x + 9) % 3 * 3) as i16)
            };
            b.grade(x, y, b.floor + z, cap);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{World, campaign::chapters};

    #[test]
    fn seed_zero_freight_track_has_clearance_and_a_level_public_crossing() {
        let mut world = World::new(0);
        let railway = chapters(0)[5].dungeons[1];
        assert_eq!(railway.variant, 1);
        let [x, y] = railway.zone;
        let [cx, cy] = railway.center();
        world.generate_zone(x, y);
        let zone = world.zone(x, y).unwrap();
        let base = zone
            .campaign_site
            .as_ref()
            .unwrap()
            .room_bounds(0)
            .unwrap()
            .0[2]
            - 1;
        let block = |x, y, z| zone.block(cx + x, cy + y, base + z);
        let air = |x, y, z| block(x, y, z)[3] & 31 == 0;

        // Both rails run continuously. They stand on the cross-ties four
        // stations apart, with daylight above the ballast between each tie.
        for x in 12..32 {
            for y in [-111, -105] {
                assert_eq!(block(x, y, 3), STEEL);
                if x % 4 == 0 {
                    assert_eq!(block(x, y, 2), TIE);
                } else {
                    assert!(air(x, y, 2));
                }
            }
            assert!(air(x, -108, 3));
            if x % 4 == 0 {
                assert_eq!(block(x, -108, 2), TIE);
            } else {
                assert!(air(x, -108, 2));
            }
            assert!(!air(x, -108, 1));
        }
        for x in [-6, 0, 4] {
            let mut previous: i32 = 0;
            for y in -118..=-98 {
                let top = (0..=3).rev().find(|&z| !air(x, y, z)).unwrap();
                assert!((top - previous).abs() <= 1, "step at {x}, {y}");
                assert!((top + 1..=top + 3).all(|z| air(x, y, z)));
                if y == -105 || y == -111 {
                    assert_eq!(block(x, y, top), STEEL);
                }
                previous = top;
            }
        }

        // Both feet of the elevated eastern track carry their crossbeam all
        // the way to the ground; there is clearance between the two posts.
        for x in [108, 116] {
            assert_eq!(block(x, -23, 1), Finish::Ashlar.apply(BASALT));
            assert_eq!(block(x, -23, 4), PLANK);
            assert_eq!(block(x, -23, 8), FRAME);
            assert!((-1..=9).all(|z| !air(x, -23, z)));
        }
        assert!(air(112, -23, 3));

        // The locomotive's front driving wheel actually meets the lead rail.
        assert_eq!(block(-59, -105, 3), STEEL);
        assert_eq!(block(-59, -105, 4), RIM);
        assert!(air(-71, -115, 8)); // Empty tub.
        assert_eq!(block(-58, -115, 10), COAL); // Loaded tub.

        // There is a proper inspection pit beneath the rotating deck and on
        // both sides, with a physical center bearing to carry the bridge.
        assert_eq!(block(93, 69, 18), STEEL);
        assert_eq!(block(93, 69, 17), PLANK);
        assert!(air(93, 69, 15));
        assert_eq!(block(90, 69, 15), RIM);
        for x in [81, 99] {
            assert_eq!(block(x, 69, 13), BASALT);
            assert!((14..=17).all(|z| air(x, 69, z)));
        }
    }
}
