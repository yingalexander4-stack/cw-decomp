//! Briarback, a forest crab living in the stump of a fruit tree. Faces +Y.
use crate::{
    appearance::Appearance,
    dragon::sculpt,
    model::{EMPTY, Model},
};

pub const ENTITY: i32 = 0xf1;
pub const UNIT: f32 = 0.105;
pub const SIZE: [f32; 3] = [2.7, 2.5, 32. * UNIT];

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u16)]
pub enum Part {
    Shell = crate::necromancer::Part::Gem as u16 + 1,
    Stump,
    Eye,
    Arm,
    Pincer,
    Finger,
    Leg,
    Pod,
    Leaf,
}
pub fn appearance() -> Appearance {
    Appearance {
        scale: SIZE,
        head_model: Part::Eye as u16,
        body_model: Part::Shell as u16,
        foot_model: Part::Leg as u16,
        hand_model: Part::Pincer as u16,
        ..Appearance::NEW
    }
}

type Color = [u8; 3];
const BARK: Color = [101, 56, 39];
const RIDGE: Color = [152, 86, 49];
const CUT: Color = [253, 185, 92];
const GOLD: Color = [255, 211, 82];
const MOSS: Color = [72, 143, 66];
const LIME: Color = [164, 214, 69];
const PINE: Color = [33, 89, 64];
const INK: Color = [36, 30, 46];
const SHELL: Color = [191, 64, 41];
const RIM: Color = [246, 119, 49];
const JOINT: Color = [103, 37, 44];
const IVORY: Color = [255, 231, 168];

pub fn install_models(table: &mut Vec<Model>) {
    if table.len() <= Part::Leaf as usize {
        table.resize_with(Part::Leaf as usize + 1, Model::default);
    }
    table[Part::Shell as usize] = sculpt([23, 19, 11], |x, y, z| {
        let a = (x - 11).abs();
        let b = (y - 9).abs();
        let edge = a.max(b + 2).max(a + b - 4);
        if edge > 11 - (z - 5).abs() / 2 {
            return EMPTY;
        }
        if y >= 15 && z == 4 && a <= 3 {
            return INK;
        }
        if y >= 15 && z == 3 && a == 3 {
            return IVORY;
        }
        if z < 3 {
            return if z == 2 { CUT } else { JOINT };
        }
        if z == 6 {
            return RIM;
        }
        if z >= 8 {
            return if (x + 2 * y) % 7 < 2 { LIME } else { MOSS };
        }
        if a == 9 && z == 5 { GOLD } else { SHELL }
    });
    // Bark flutes, a ragged lip, golden rings around a hollow, and hanging moss.
    table[Part::Stump as usize] = sculpt([21, 19, 15], |x, y, z| {
        let a = (x - 10).abs();
        let b = (y - 9).abs();
        let r = a.max(b + 1).max((a + b) * 3 / 4);
        let grain = (a + 3 * b + z / 6) % 5;
        let top = 12 + (9 - y) / 4 + if a >= 6 { 1 } else { 0 };
        let radius = 8 + (5 - z).max(0) / 2 + (grain == 0) as i32;
        if r > radius || z > top || (r < 4 && z > 6) {
            return EMPTY;
        }
        if z == top {
            return if r < 5 || r == 7 { RIDGE } else { CUT };
        }
        if z >= top - 2 - (a + 2 * y) % 4 && r >= 7 {
            return if z == top - 1 {
                LIME
            } else if grain < 2 {
                PINE
            } else {
                MOSS
            };
        }
        if r < 5 {
            return INK;
        }
        if grain < 2 { RIDGE } else { BARK }
    });
    table[Part::Eye as usize] = sculpt([5, 5, 10], |x, y, z| {
        // The root of the stalk reaches back into the shell. The eye itself
        // sits above the carapace even when the body compresses.
        if z < 5 {
            return if x == 0 || x == 4 || y < z / 3 || y > 2 + z / 3 {
                EMPTY
            } else {
                JOINT
            };
        }
        let z = z - 2;
        if (x - 2).abs() + (y - 2).abs() + (z - 5).abs() > 5 {
            return EMPTY;
        }
        if y == 4 && (1..=3).contains(&x) && (4..=6).contains(&z) {
            return if x == 1 && z == 6 {
                [255; 3]
            } else if x == 2 && z <= 5 {
                INK
            } else {
                [68, 255, 213]
            };
        }
        if z == 7 { RIM } else { INK }
    });
    table[Part::Arm as usize] = sculpt([5, 10, 5], |x, y, z| {
        if (x - 2).abs() + (z - 2).abs() > 3 {
            EMPTY
        } else if y == 3 || y == 8 {
            RIM
        } else if y < 3 {
            JOINT
        } else {
            SHELL
        }
    });
    // The fixed tine and mobile finger share a pivot at the back of each claw.
    table[Part::Pincer as usize] = sculpt([9, 13, 8], |x, y, z| {
        let h = (z - 4).abs();
        if y >= 7 {
            if (x - (6 - (y - 8) / 2)).abs() + h > 3 - (y - 7) / 2 {
                return EMPTY;
            }
            return if y >= 10 { IVORY } else { RIM };
        }
        if (x - 4).abs() + h > 6 || (y == 0 && h > 2) {
            return EMPTY;
        }
        if z == 7 || (x == 8 && y % 3 == 0) {
            RIM
        } else if z < 2 {
            JOINT
        } else {
            SHELL
        }
    });
    table[Part::Finger as usize] = sculpt([5, 9, 5], |x, y, z| {
        if (x - 1 - y / 4).abs() + (z - 2).abs() > 2 {
            EMPTY
        } else if y >= 6 {
            IVORY
        } else {
            RIM
        }
    });
    table[Part::Leg as usize] = sculpt([10, 4, 10], |x, y, z| {
        let height = if x <= 5 { 6 + x / 2 } else { 8 - (x - 5) * 2 };
        if (height - z).abs() > if x < 6 { 1 } else { 2 } || (x == 9 && y == 0) {
            EMPTY
        } else if z < 3 {
            IVORY
        } else if x < 3 {
            JOINT
        } else if z >= 8 {
            RIM
        } else {
            SHELL
        }
    });
    table[Part::Pod as usize] = sculpt([6, 6, 7], |x, y, z| {
        if (2 * x - 5).abs() + (2 * y - 5).abs() + 2 * (z - 3).abs() > 9 {
            EMPTY
        } else if z >= 5 {
            LIME
        } else if z <= 1 {
            RIM
        } else if y >= 4 && x < 3 {
            IVORY
        } else {
            GOLD
        }
    });
    table[Part::Leaf as usize] = sculpt([10, 7, 4], |x, y, z| {
        let b = (y - 3).abs();
        if b > 3 - (x - 5).abs() / 2 || z != (x / 3 - b / 2).max(0) {
            EMPTY
        } else if b == 0 {
            LIME
        } else if x < 3 {
            PINE
        } else {
            MOSS
        }
    });
}
