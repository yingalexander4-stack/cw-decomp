//! Ordinary chamber guards. Their IDs never occupy one of the sentry rows
//! whose defeat opens the chamber, even when replaying a future dungeon.
use super::{Builder, GROUP, furnishings::clear_volume};

const BASE: i64 = GROUP + 0x8000;
pub(super) const SLOTS: usize = 3;

/// A solitary watch or animal den plays differently from a captain's command
/// room. Villages already have street patrols around their central defenders.
pub fn count(chapter: usize, slot: usize, variant: usize) -> usize {
    const HOUSEHOLDS: [[usize; 4]; 18] = [
        [0, 0, 0, 0], // the introductory watch
        [2, 0, 0, 2], // fort gate and siege camp officers
        [2, 2, 0, 3], // castle guard or abbey retainers
        [0, 0, 1, 2], // merchants and monastery watch
        [2, 0, 0, 2], // tomb guardian and brood queen
        [2, 3, 2, 0], // royal tombs
        [1, 0, 0, 0], // mountain garrison
        [2, 2, 0, 2], // hearth guards and jailers
        [2, 2, 3, 0], // glacier strongholds
        [1, 0, 0, 0], // canopy wardens
        [2, 0, 2, 0], // temple guards
        [2, 0, 0, 3], // palace or citadel court
        [0, 1, 0, 0], // dock watch
        [2, 0, 2, 2], // the captain's remaining crew
        [2, 0, 0, 2], // tidal court and drowned sanctuary
        [1, 0, 0, 0], // ash watch
        [0, 2, 0, 1], // freight or kiln foremen
        [3, 2, 0, 2], // citadel guard or cathedral attendants
    ];
    HOUSEHOLDS[chapter * 3 + slot][variant]
}

pub(super) fn id(chapter: usize, slot: usize, index: usize) -> i64 {
    BASE + ((chapter * 3 + slot) * SLOTS + index) as i64
}

pub(super) fn member(id: i64) -> Option<(usize, usize)> {
    if !(BASE..BASE + (18 * SLOTS) as i64).contains(&id) {
        return None;
    }
    let offset = (id - BASE) as usize;
    Some((offset / SLOTS, offset % SLOTS))
}

/// Find a clear post on the finished floor, after terrain draping, furnishing
/// and the stairs have been installed. Each guard has a separate side of the
/// room. The full-size hull fits even when this seed chooses a broad species.
pub(super) fn post(b: &Builder<'_>, [cx, cy, floor]: [i32; 3], index: usize) -> Option<[i32; 2]> {
    let [x, y]: [i32; 2] = [[-7, -4], [7, -4], [0, 8]][index];
    for radius in 0i32..=3 {
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                if dx.abs().max(dy.abs()) != radius {
                    continue;
                }
                let offset = [x + dx, y + dy];
                if clear_volume(
                    b,
                    [cx + offset[0], cy + offset[1], floor + 1],
                    [3.6, 3.6, 5.4],
                    0,
                ) {
                    return Some(offset);
                }
            }
        }
    }
    None
}
