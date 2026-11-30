//! A south entrance needs a dry bank reachable on foot beyond the actual boundary.
//! Keep the last part natural: the road builder can grade the entrance, but should
//! never end its work in a lake, against a cliff, or halfway across a shoal.
use crate::{World, campaign::Dungeon, generate::natural_surfaces};

pub(super) fn driveway(
    world: &World,
    dungeon: Dungeon,
    zone: [i32; 2],
    extent: [i32; 2],
) -> Option<Vec<[i32; 3]>> {
    let [cx, cy] = zone.map(|n| n * 256 + 128);
    let settlement =
        crate::campaign_dungeon::village(dungeon.chapter, dungeon.slot, dungeon.variant);
    let gate = if settlement {
        -extent[1]
    } else {
        -extent[1] - 2
    };
    let coastal = dungeon.chapter == 4;
    let mut best = None;
    // Angle towards an existing bank when a straight road would end in the water.
    for (bend, depth) in [
        (0_i32, 56),
        (-16, 56),
        (16, 56),
        (-32, 48),
        (32, 48),
        (-48, 40),
        (48, 40),
        (-56, 24),
        (56, 24),
        (-63, 8),
        (63, 8),
    ] {
        let mut way = Vec::with_capacity(8);
        let mut previous = None::<i32>;
        let mut cost = bend.abs() / 4;
        for i in 0_i32..=7 {
            let x = bend * i / 7;
            let y = gate - i * depth / 7;
            let mut elevation = 0;
            let mut allowed = true;
            for sideways in [-3, 0, 3] {
                let Some((bed, water)) = natural_surfaces(world, cx + x + sideways, cy + y) else {
                    return None;
                };
                // A coastal gate can have a short boarding apron. Terminate on substantial land.
                if water.is_some() && (!coastal || i >= 4) {
                    allowed = false;
                    break;
                }
                let floor = bed.max(water.unwrap_or(bed));
                if sideways == 0 {
                    elevation = floor;
                }
                if water.is_some() {
                    cost += 8;
                }
            }
            if !allowed {
                break;
            }
            if let Some(last) = previous {
                if (elevation - last).abs() > 5 {
                    break;
                }
                cost += (elevation - last).abs();
            }
            if i >= 5 {
                // The final 16 blocks connect to untouched ground on three parallel
                // lanes. Across each two-block step a walking character may rise one.
                let mut comfortable = true;
                for dx in [-3, 0, 3] {
                    let mut last = elevation;
                    for dy in [0, -2, -4, -6, -8] {
                        let Some((h, None)) = natural_surfaces(world, cx + x + dx, cy + y + dy)
                        else {
                            comfortable = false;
                            break;
                        };
                        if (h - last).abs() > 2 {
                            comfortable = false;
                            break;
                        }
                        last = h;
                    }
                }
                if !comfortable {
                    break;
                }
            }
            way.push([x, y, elevation]);
            previous = Some(elevation);
        }
        if way.len() == 8 && best.as_ref().is_none_or(|(score, _)| cost < *score) {
            best = Some((cost, way));
        }
        if best.as_ref().is_some_and(|(score, _)| *score == 0) {
            break;
        }
    }
    best.map(|(_, way)| way)
}

/// Inland gates need a bank wider than the driveway. The native terrace pass
/// cuts rivers *after* the raw height-field survey, even far above sea level.
/// Keep the gate, its two verges, and the land beyond its last tread out of
/// that channel. For a fitted castle, cover the wings of the building too.
pub(super) fn dry_setting(
    world: &World,
    dungeon: Dungeon,
    zone: [i32; 2],
    [w, h]: [i32; 2],
) -> bool {
    let [cx, cy] = zone.map(|z| z * 256 + 128);
    let dry = |dx: i32, dy: i32| {
        let (x, y) = (cx + dx, cy + dy);
        // The river cutter acts at factor <= 0.02. A small margin keeps its
        // winding shore outside the spaces between the survey samples.
        world.height_factor_a(x, y) > 0.028
            && natural_surfaces(world, x, y).is_some_and(|(_, water)| water.is_none())
    };
    for y in (-h - 90..=-h + 18).step_by(9) {
        for x in (-72..=72).step_by(12) {
            if !dry(x, y) {
                return false;
            }
        }
    }
    if dungeon.chapter == 0 && dungeon.slot == 2 && dungeon.variant != 1 {
        // The Bridge Castle is built on quays. Royal, hill and abbey keeps
        // stand on continuous land with a strip of natural bank outside.
        for y in (-h - 20..=h + 20).step_by(16) {
            for x in (-w - 20..=w + 20).step_by(16) {
                if !dry(x, y) {
                    return false;
                }
            }
        }
        return castle_floor(world, zone, [w, h])
            .is_some_and(|(floor, gate)| floor.abs_diff(gate) <= 8);
    }
    true
}

/// A stone castle sits near the median of its natural hillslope. Its overall
/// floor is biased towards the front court, while keeping most of the uphill
/// wing within a few blocks of the original ground.
pub(super) fn castle_floor(world: &World, zone: [i32; 2], [w, h]: [i32; 2]) -> Option<(i32, i32)> {
    let [cx, cy] = zone.map(|z| z * 256 + 128);
    let mut levels = [0; 25];
    for (i, z) in levels.iter_mut().enumerate() {
        let x = cx + (i as i32 % 5 - 2) * w / 2;
        let y = cy + (i as i32 / 5 - 2) * h / 2;
        *z = natural_surfaces(world, x, y)?.0;
    }
    levels.sort_unstable();
    let gate = natural_surfaces(world, cx, cy - h - 2)?.0;
    Some((levels[12].min(gate + 5).max(levels[20] - 5).max(2), gate))
}
