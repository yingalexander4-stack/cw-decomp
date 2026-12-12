//! Hand-sculpted parts of the playable red dragon. +Y points towards the snout.
//! Model IDs follow the Alpha table, so old characters and wild dragons keep their models.

use crate::appearance::Appearance;
use crate::model::{EMPTY, MODEL_COUNT, Model};

pub const RACE: i32 = 9;
pub const ENTITY: i32 = 0xf0;
pub const STANDING_HEIGHT: f32 = crate::appearance::HUMANOID_SIZE[2];
pub const BLOCKS_PER_VOXEL: f32 = 0.060;

#[repr(u16)]
#[derive(Clone, Copy)]
pub enum Part {
    Body = MODEL_COUNT as u16,
    Neck,
    Head,
    Jaw,
    Leg,
    Wing,
    Tail,
    TailTip,
    UpperLimb,
    Claw,
    Foot,
}

pub fn appearance() -> Appearance {
    Appearance {
        scale: crate::appearance::HUMANOID_SIZE,
        head_model: Part::Head as u16,
        body_model: Part::Body as u16,
        hand_model: Part::Claw as u16,
        foot_model: Part::Foot as u16,
        wing_model: Part::Wing as u16,
        tail_model: Part::Tail as u16,
        ..Appearance::NEW
    }
}

type Color = [u8; 3];
const GARNET: Color = [111, 29, 42];
const SCARLET: Color = [189, 48, 43];
const VERMILION: Color = [221, 73, 47];
const PLATE: Color = [227, 144, 78];
const OXBLOOD: Color = [69, 25, 38];
const HORN: Color = [231, 199, 146];
const IVORY: Color = [255, 233, 182];
const AMBER: Color = [255, 184, 52];

/// Populate only the appended slots. The dragon also works in asset-independent previews.
pub fn install_models(table: &mut Vec<Model>) {
    let count = Part::Foot as usize + 1;
    if table.len() < count {
        table.resize_with(count, Model::default);
    }
    for (part, model) in [
        (Part::Body, body()),
        (Part::Neck, neck()),
        (Part::Head, head()),
        (Part::Jaw, jaw()),
        (Part::Leg, leg()),
        (Part::Wing, wing()),
        (Part::Tail, tail(false)),
        (Part::TailTip, tail(true)),
        (Part::UpperLimb, upper_limb()),
        (Part::Claw, claw()),
        (Part::Foot, foot()),
    ] {
        table[part as usize] = model;
    }
}

pub(crate) fn sculpt(size: [i32; 3], color: impl Fn(i32, i32, i32) -> Color) -> Model {
    let [width, depth, height] = size;
    let mut voxels = Vec::with_capacity((width * depth * height) as usize);
    for z in 0..height {
        for y in 0..depth {
            for x in 0..width {
                voxels.push(color(x, y, z));
            }
        }
    }
    Model::new(size, voxels, true)
}

fn body() -> Model {
    sculpt([13, 20, 15], |x, y, z| {
        let side = (x - 6).abs();
        let chest = (side as f32 / 6.6).powi(2) + ((y as f32 - 10.0) / 10.4).powi(2);
        let skin = chest + ((z as f32 - 5.5) / 5.8).powi(2) <= 1.0;
        if skin {
            if z <= 3 && side <= 4 {
                if y % 4 == 0 { GARNET } else { PLATE }
            } else if z > 5 && (y + side / 2) % 5 == 0 {
                VERMILION
            } else if z < 5 {
                GARNET
            } else {
                SCARLET
            }
        } else if side <= 1 && (3..=16).contains(&y) && z >= 9 && z <= 14 - (y % 5) {
            if z >= 12 { PLATE } else { GARNET }
        } else {
            EMPTY
        }
    })
}

fn neck() -> Model {
    sculpt([9, 11, 13], |x, y, z| {
        let side = (x - 4).abs();
        let mid = 4 + y / 2;
        let radius = if y > 4 { 3 } else { 4 };
        if side <= radius && (z - mid).abs() + side / 2 <= radius {
            if z < mid - 1 {
                PLATE
            } else if side == 0 && z > mid {
                VERMILION
            } else {
                SCARLET
            }
        } else {
            EMPTY
        }
    })
}

fn head() -> Model {
    sculpt([15, 17, 17], |x, y, z| {
        let side = (x - 7).abs();
        // Paired horns sweep back and out from the brow, with pale tips.
        if (8..=16).contains(&z) {
            let rise = z - 8;
            let radius = if rise < 5 || rise == 7 { 1 } else { 0 };
            if (side - (4 + rise / 4)).abs() <= radius && (y - (5 - rise / 2)).abs() <= 1 {
                return if rise < 2 {
                    OXBLOOD
                } else if rise < 6 {
                    HORN
                } else {
                    IVORY
                };
            }
        }
        // The brow overhangs the eyes. The nostrils sit on the top plane of the snout.
        if side == 5 && (7..=10).contains(&y) && (6..=7).contains(&z) {
            return if y == 9 { OXBLOOD } else { AMBER };
        }
        if side <= 5 && (3..=10).contains(&y) && (4..=9).contains(&z) && side + (z - 7).abs() / 2 <= 6 {
            return if z >= 8 && (side > 2 || y == 4) { VERMILION } else { SCARLET };
        }
        if side <= 4 && (9..=16).contains(&y) && (4..=7).contains(&z) && !(side == 4 && y >= 15) {
            return if side == 2 && y >= 14 && z == 7 {
                OXBLOOD
            } else if z == 4 {
                GARNET
            } else {
                SCARLET
            };
        }
        if side == 3 && matches!(y, 11 | 15) && z == 3 { IVORY } else { EMPTY }
    })
}

fn jaw() -> Model {
    sculpt([9, 11, 3], |x, y, z| {
        let side = (x - 4).abs();
        if side > 3 || (y >= 9 && side == 3) || (z == 0 && side == 3) {
            return EMPTY;
        }
        if z == 2 && side <= 2 {
            [154, 63, 66]
        } else if z == 0 {
            PLATE
        } else {
            GARNET
        }
    })
}

fn upper_limb() -> Model {
    sculpt([6, 6, 8], |x, y, z| {
        let width = (2 * x - 5).abs();
        let depth = (2 * y - 5).abs();
        if width + depth > if z >= 4 { 8 } else { 6 } { return EMPTY; }
        if z >= 5 && y <= 2 { VERMILION } else if z <= 1 { GARNET } else { SCARLET }
    })
}

fn claw() -> Model {
    sculpt([5, 6, 7], |x, y, z| {
        if z <= 2 {
            if x % 2 == 0 && y == 4 - z / 2 { IVORY } else if x % 2 == 0 && y == 3 { GARNET } else { EMPTY }
        } else if (x - 2).abs() + (y - 2).abs() <= 3 {
            if z >= 5 { VERMILION } else { GARNET }
        } else { EMPTY }
    })
}

fn leg() -> Model {
    sculpt([5, 5, 7], |x, y, z| {
        if (x - 2).abs() + (y - 2).abs() > if z > 3 { 3 } else { 2 } { return EMPTY; }
        if y < 2 || z == 1 { GARNET } else { SCARLET }
    })
}

fn foot() -> Model {
    sculpt([5, 8, 4], |x, y, z| {
        if y > 4 && z >= 2 || z == 3 && ((x - 2).abs() + (y - 2).abs() > 2) { return EMPTY; }
        if y >= 5 && x % 2 != 0 { return EMPTY; }
        if y >= 6 { HORN } else if z <= 1 { GARNET } else { SCARLET }
    })
}

fn tail(tip: bool) -> Model {
    sculpt([9, 15, 10], |x, y, z| {
        let side = (x - 4).abs();
        let radius = if tip { 1 + y / 9 } else { 2 + y / 7 };
        let mid = if tip { 3 + (14 - y) / 6 } else { 4 };
        if side + (z - mid).abs() <= radius {
            if z < mid { PLATE } else { SCARLET }
        } else if side == 0 && z > mid && z <= mid + radius + 2 && y % 5 <= 2 {
            if tip { VERMILION } else { GARNET }
        } else {
            EMPTY
        }
    })
}

fn wing() -> Model {
    // For each rib station, the trailing and leading edge of one outstretched wing.
    // The three scallops cut into the sail between its projecting fingers.
    const EDGES: [(i32, i32); 25] = [
        (12, 15),
        (10, 16),
        (8, 17),
        (5, 18),
        (3, 19),
        (5, 20),
        (6, 21),
        (6, 21),
        (5, 22),
        (3, 22),
        (1, 22),
        (0, 22),
        (3, 22),
        (5, 21),
        (6, 20),
        (6, 19),
        (5, 18),
        (3, 17),
        (2, 16),
        (5, 15),
        (7, 14),
        (8, 13),
        (9, 12),
        (9, 11),
        (9, 10),
    ];
    sculpt([25, 23, 8], |x, y, z| {
        let (back, front) = EDGES[x as usize];
        if !(back..=front).contains(&y) {
            return EMPTY;
        }
        let wrist = 6 - (x - 10).abs() / 3;
        let height = (wrist - (front - y) / 6).max(0);
        let finger = [(4, 3), (11, 0), (18, 2), (24, 9)].iter().any(|&(tip_x, tip_y)| {
            // Veins fan out from the wrist at (10, 22) to each fingertip.
            ((x - 10) * (22 - tip_y) - (tip_x - 10) * (22 - y)).abs() <= 13
        });
        let spar = y >= front - 1;
        if z != height && z != height - 1 && !(z == height + 1 && (spar || finger)) {
            return EMPTY;
        }
        if spar {
            if z > height { VERMILION } else { SCARLET }
        } else if finger {
            GARNET
        } else if y <= back + 1 {
            OXBLOOD
        } else if (x + y / 3) % 7 <= 1 {
            [169, 57, 57]
        } else {
            [147, 44, 55]
        }
    })
}
