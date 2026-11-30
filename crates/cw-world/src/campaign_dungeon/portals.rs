//! Give broad openings a visible lintel or arch at the occupied buildings.
//! The clear rectangle underneath is wide enough to turn the camera inside it.
use super::{Builder, halls};
use crate::surface::Finish;

pub(super) fn frame_passages(
    b: &mut Builder<'_>,
    halls: &[halls::Hall],
    site: usize,
    variant: usize,
) {
    // These are masonry halls, temples and northern longhouses. Ships have
    // their own deck beams, and the grassland castles own their full gatehouses.
    let finish = match (site, variant) {
        (4, 0) | (8, _) | (14, 2) => Finish::Ashlar,
        (5 | 11, _) | (10, 0 | 2) => Finish::Sandstone,
        (7, 0) => Finish::Planks,
        (17, 0 | 1) => Finish::Iron,
        (17, 3) => Finish::Obsidian,
        _ => return,
    };
    let half = halls::door_radius(site, variant);
    for (room, hall) in halls[..halls.len() - 1].iter().enumerate() {
        if !halls::enclosed(site, variant, room) {
            continue;
        }
        let [cx, cy, floor] = hall.center;
        for (face, [nx, ny]) in [[1, 0], [0, 1], [-1, 0], [0, -1]].into_iter().enumerate() {
            if !hall.doors[face] {
                continue;
            }
            let r = hall.radii[face % 2];
            for u in -half - 1..=half + 1 {
                let x = cx + nx * r + ny * u;
                let y = cy + ny * r + nx * u;
                let jamb = u.abs() == half + 1;
                let rise = match finish {
                    Finish::Planks | Finish::Iron => 0,
                    Finish::Obsidian => (half - u.abs()).max(0) / 2,
                    _ => 2 - 2 * u.pow(2) / (half + 1).pow(2),
                };
                let crown = 10 + rise;
                if halls.iter().any(|h| {
                    h.center[2] > floor
                        && h.center[2] <= floor + crown + 6
                        && (x - h.center[0]).abs() <= h.radii[0] + 1
                        && (y - h.center[1]).abs() <= h.radii[1] + 1
                }) {
                    continue;
                }
                let bottom = if jamb { 1 } else { crown };
                for z in bottom..=crown + 1 {
                    let at = b.zone.block(b.x + x, b.y + y, b.floor + floor + z);
                    if matches!(at[3] & 31, 0 | 1 | 24..=28) {
                        let trim = if z == crown || (jamb && (z == 1 || z == 9)) {
                            b.t.trim
                        } else {
                            b.t.wall
                        };
                        b.put(x, y, floor + z, finish.apply(trim));
                    }
                }
            }
        }
    }
}
