//! Original voxel parts for the undead caster, appended after the dragon models.
pub const HEIGHT: f32 = crate::appearance::HUMANOID_SIZE[2] * 1.16;
#[repr(u16)]
#[derive(Clone, Copy)]
pub enum Part {
    Robe = crate::dragon::Part::Foot as u16 + 1,
    Hood,
    Hand,
    Staff,
    Gem,
}

use crate::{
    dragon::sculpt,
    model::{EMPTY, Model},
};
const TRIM: [u8; 3] = [226, 164, 69];
const BONE: [u8; 3] = [236, 220, 181];
const GEM: [u8; 3] = [218, 96, 255];
const DARK: [u8; 3] = [36, 23, 55];
const PURPLE: [u8; 3] = [94, 44, 141];
const EDGE: [u8; 3] = [153, 83, 196];

/// +Y is the face. Fluted hem, mantle and a recessed skull under a pointed cowl.
pub fn install_models(table: &mut Vec<Model>) {
    let n = Part::Gem as usize + 1;
    if table.len() < n {
        table.resize_with(n, Model::default);
    }
    table[Part::Robe as usize] = sculpt([17, 13, 21], |x, y, z| {
        let a = (x - 8).abs();
        let b = (y - 6).abs();
        let w = match z {
            0..=4 => 8,
            5..=9 => 7,
            10..=14 => 5,
            15..=17 => 7,
            18..=19 => 8,
            _ => 6,
        };
        if a > w || b > w.min(6) || a + b > w + 3 {
            return EMPTY;
        }
        if z == 1 || z == 11 || (y >= 6 && a == z - 14) {
            return TRIM;
        }
        if y >= 9 && a + (z - 16).abs() <= 1 {
            return GEM;
        }
        if z >= 17 {
            return if z == 17 { EDGE } else { PURPLE };
        }
        if y >= 8 && a == 2 {
            return EDGE;
        }
        if a < 2 && y >= 8 || (a + b) % 3 == 0 {
            DARK
        } else {
            [58, 32, 88]
        }
    });
    table[Part::Hood as usize] = sculpt([15, 14, 15], |x, y, z| {
        let a = (x - 7).abs();
        let w = 7 - (z - 10).max(0);
        if a > w || (y - 7).abs() > w || a + (y - 7).abs() > w + 4 {
            return EMPTY;
        }
        if y >= 9 && z < 11 && a + ((z - 7).max(0)) <= 5 {
            if y > 11 {
                return EMPTY;
            }
            if z > 0 && z <= 8 && a <= if z <= 3 { 3 } else { 4 } {
                if (5..=6).contains(&z) && (1..=3).contains(&a) {
                    return if z == 5 && a == 2 { GEM } else { DARK };
                }
                if (a == 0 && z == 4) || (z <= 2 && a % 2 == 1) {
                    return DARK;
                }
                return BONE;
            }
            return [20, 12, 34];
        }
        if y >= 11 && a + (z - 11).abs() <= 1 {
            return TRIM;
        }
        if y >= 12 || a == w && z > 9 {
            EDGE
        } else if z <= 1 || y < 3 {
            DARK
        } else {
            PURPLE
        }
    });
    table[Part::Hand as usize] = sculpt([5, 6, 5], |x, y, z| {
        if y <= 1 {
            return if y == 0 { PURPLE } else { TRIM };
        }
        if y >= 4 && (x % 2 == 1 || z >= 4) { EMPTY } else { BONE }
    });
    table[Part::Staff as usize] = sculpt([9, 3, 31], |x, _, z| {
        let a = (x - 4).abs();
        if z >= 24 {
            if a == (z - 24).min(4) || a == (z - 24).min(4) - 1 {
                return if z >= 29 { TRIM } else { [175, 122, 69] };
            }
            return EMPTY;
        }
        if a > 1 {
            return EMPTY;
        }
        if matches!(z, 1 | 11 | 14 | 22 | 23) {
            TRIM
        } else {
            [92, 53, 55]
        }
    });
    table[Part::Gem as usize] = sculpt([5, 5, 7], |x, y, z| {
        let d = (x - 2).abs() + (y - 2).abs() + (z - 3).abs();
        if d > 3 {
            EMPTY
        } else if y >= 3 && x <= 2 {
            [255, 192, 255]
        } else if x > 2 {
            [154, 53, 227]
        } else {
            GEM
        }
    });
}
