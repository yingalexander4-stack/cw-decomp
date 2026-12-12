//! Four original practice creatures. Local coordinates are in voxels, facing +Y.
use crate::{
    appearance::Appearance,
    dragon::sculpt,
    model::{EMPTY, Model},
};
pub const CINDERHORN: i32 = 0xf2;
pub const GLASSWING: i32 = 0xf3;
pub const MIREGULP: i32 = 0xf4;
pub const BELLWARDEN: i32 = 0xf5;
pub const UNIT: f32 = 0.105;

#[derive(Clone, Copy)]
pub struct Species {
    pub name: &'static str,
    pub size: [f32; 3],
    pub hp: f32,
    pub body: Part,
}
impl Species {
    pub fn appearance(self) -> Appearance {
        Appearance {
            scale: self.size,
            body_model: self.body as u16,
            ..Appearance::NEW
        }
    }
}
pub fn species(kind: i32) -> Option<Species> {
    use Part::*;
    let (name, size, hp, body) = match kind {
        CINDERHORN => ("Cinderhorn", [2.1, 2.6, 2.52], 400., Fleece),
        GLASSWING => ("Glasswing", [1.7, 1.6, 2.73], 315., Thorax),
        MIREGULP => ("Miregulp", [2.5, 2.3, 2.1], 410., Belly),
        BELLWARDEN => ("Bellwarden", [2.4, 2.1, 3.36], 485., Bell),
        _ => return None,
    };
    Some(Species { name, size, hp, body })
}

#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Fleece = crate::briarback::Part::Leaf as u16 + 1,
    RamHead,
    Horn,
    Hoof,
    Flame,
    Thorax,
    Mask,
    Forewing,
    Hindwing,
    Feeler,
    Belly,
    Jaw,
    Chin,
    Eye,
    Haunch,
    Toe,
    Tongue,
    Bell,
    Crown,
    Visor,
    Gauntlet,
    Chain,
    Clapper,
}

type Color = [u8; 3];
const COAL: Color = [42, 32, 48];
const INK: Color = [23, 21, 39];
const CREAM: Color = [255, 232, 181];
const GOLD: Color = [255, 185, 59];
const FIRE: Color = [247, 75, 28];
const RUBY: Color = [153, 43, 54];
const AQUA: Color = [86, 246, 241];
const TEAL: Color = [24, 138, 153];
const INDIGO: Color = [57, 49, 102];
const LILAC: Color = [186, 148, 255];
const MINT: Color = [157, 227, 93];
const MOSS: Color = [64, 148, 78];
const JADE: Color = [31, 88, 68];
const PINK: Color = [250, 99, 122];
const BRONZE: Color = [169, 91, 50];
const COPPER: Color = [220, 132, 57];
const PATINA: Color = [39, 112, 111];

fn oval(x: i32, y: i32, z: i32, rx: i32, ry: i32, rz: i32) -> bool {
    (x as f32 / rx as f32).powi(2) + (y as f32 / ry as f32).powi(2) + (z as f32 / rz as f32).powi(2) <= 1.
}

pub fn install_models(table: &mut Vec<Model>) {
    use Part::*;
    if table.len() <= Clapper as usize {
        table.resize_with(Clapper as usize + 1, Model::default);
    }
    let mut add = |id: Part, m| table[id as usize] = m;
    // Charcoal wool broken into hot, angular plates. Spiral horns curl forward.
    add(
        Fleece,
        sculpt([17, 23, 16], |x, y, z| {
            let a = (x - 8).abs();
            let b = (y - 11).abs();
            if a + b > 15 || a + (z - 7).abs() > 12 || b + (z - 7).abs() > 16 {
                return EMPTY;
            }
            let plate = (a / 3 + y / 4 + z / 4) % 3;
            if z > 9 && (a == 2 || a == 6) && y % 7 < 4 {
                FIRE
            } else if z < 4 || plate == 0 {
                COAL
            } else if plate == 1 {
                [87, 53, 61]
            } else {
                [112, 65, 59]
            }
        }),
    );
    add(
        RamHead,
        sculpt([13, 13, 13], |x, y, z| {
            let a = (x - 6).abs();
            if y >= 9 {
                if z > 5 || a > 4 {
                    return EMPTY;
                }
                return if z == 4 && a == 2 {
                    INK
                } else if z == 0 {
                    COAL
                } else {
                    [119, 75, 62]
                };
            }
            if a + (z - 6).abs() > 10 {
                return EMPTY;
            }
            if y >= 7 && (2..=4).contains(&a) && (6..=8).contains(&z) {
                return if z == 8 && a == 2 {
                    COAL
                } else if a == 3 && z == 6 {
                    INK
                } else if a == 4 && z == 8 {
                    CREAM
                } else {
                    GOLD
                };
            }
            if a <= 1 && z > 6 || z >= 11 && a <= 3 {
                return CREAM;
            }
            if a >= 5 && z > 8 { RUBY } else { COAL }
        }),
    );
    add(
        Horn,
        sculpt([5, 15, 15], |x, y, z| {
            let u = y - 7;
            let v = z - 7;
            let r = u * u + v * v;
            let edge = (x - 2).abs();
            if u >= 1 && v <= 1 && v >= -2 && y < 12 && edge <= 1 {
                return GOLD;
            }
            if r > 52 - edge * 6 || r < 12 + edge * 4 || (v < 0 && u < -2 && v > -5) {
                return EMPTY;
            }
            if v < -3 && u >= 0 {
                FIRE
            } else if (u.abs() + 2 * v.abs()) % 5 == 0 {
                COPPER
            } else if edge == 2 {
                GOLD
            } else {
                CREAM
            }
        }),
    );
    add(
        Hoof,
        sculpt([5, 6, 10], |x, y, z| {
            if z <= 2 {
                if x == 2 && y == 5 { EMPTY } else { INK }
            } else if z == 3 {
                FIRE
            } else if y == 5 {
                EMPTY
            } else {
                COAL
            }
        }),
    );
    add(
        Flame,
        sculpt([5, 8, 9], |x, y, z| {
            let a = (x - 2).abs() + (y - 5 + z / 3).abs();
            if a > 3 - z / 3 {
                EMPTY
            } else if z < 4 && a < 2 {
                GOLD
            } else if z >= 6 {
                RUBY
            } else {
                FIRE
            }
        }),
    );

    // Stained-glass panes bounded by dark veins and a pair of large eyespots.
    add(
        Thorax,
        sculpt([9, 11, 15], |x, y, z| {
            if !oval(x - 4, y - 5, z - 7, 4, 5, 7) {
                EMPTY
            } else if z % 4 == 2 {
                TEAL
            } else if y > 7 {
                LILAC
            } else {
                INDIGO
            }
        }),
    );
    add(
        Mask,
        sculpt([13, 9, 10], |x, y, z| {
            let a = (x - 6).abs();
            if a + (z - 5).abs() > 9 || y < 1 && a > 4 {
                return EMPTY;
            }
            if a >= 2 && a <= 5 && (3..=6).contains(&z) && y >= 7 {
                if a == 4 && z == 6 {
                    CREAM
                } else if a == 3 {
                    INK
                } else {
                    AQUA
                }
            } else if z == 0 || (a == 0 && z < 3) {
                INDIGO
            } else {
                [227, 208, 254]
            }
        }),
    );
    for (id, n) in [(Forewing, 23), (Hindwing, 15)] {
        add(
            id,
            sculpt([n, 2, 18], |x, _, z| {
                let mid = if n == 23 { 4 + x * 2 / 5 } else { 11 - x / 3 };
                let edge = 7.min(x / 2 + 2).min(n - x + 1);
                let d = (z - mid).abs();
                if d > edge {
                    return EMPTY;
                }
                let spot = (x - n + 7).pow(2) + (z - mid).pow(2);
                if spot <= 3 {
                    CREAM
                } else if spot <= 10 {
                    INDIGO
                } else if spot <= 16 {
                    LILAC
                } else if d == edge || x == n - 1 || z == mid - 3 || x == 7 {
                    INDIGO
                } else if z > mid {
                    AQUA
                } else if d > 3 {
                    [115, 91, 192]
                } else {
                    TEAL
                }
            }),
        );
    }
    add(
        Feeler,
        sculpt([5, 2, 9], |x, _, z| {
            if z >= 6 && x >= 2 {
                GOLD
            } else if x == z / 2 {
                INDIGO
            } else {
                EMPTY
            }
        }),
    );

    // Round belly, separate upper and lower jaws, expandable throat and webbed feet.
    add(
        Belly,
        sculpt([23, 20, 14], |x, y, z| {
            if !oval(x - 11, y - 10, z - 6, 11, 10, 7) {
                return EMPTY;
            }
            if y >= 14 && z >= 4 && (x - 11).abs() <= 8 {
                return if z > 9 { INK } else { [110, 34, 56] };
            }
            if z < 5 {
                CREAM
            } else if z >= 9 && (x / 3 + 2 * (y / 3)) % 4 == 0 {
                JADE
            } else if z >= 10 {
                MINT
            } else {
                MOSS
            }
        }),
    );
    add(
        Jaw,
        sculpt([21, 12, 6], |x, y, z| {
            let a = (x - 10).abs();
            if a + y > 18 || z > 3 && y >= 10 {
                return EMPTY;
            }
            if z == 0 && a == 6 {
                CREAM
            } else if z == 0 {
                INK
            } else if z == 2 && a == 3 && y >= 10 {
                JADE
            } else if z >= 4 {
                MINT
            } else {
                MOSS
            }
        }),
    );
    add(
        Chin,
        sculpt([19, 11, 6], |x, y, z| {
            if !oval(x - 9, y - 5, z - 4, 9, 6, 5) {
                EMPTY
            } else if z >= 5 {
                PINK
            } else if z <= 1 {
                GOLD
            } else {
                CREAM
            }
        }),
    );
    add(
        Eye,
        sculpt([7, 6, 7], |x, y, z| {
            if (x - 3).abs() + (z - 3).abs() > 5 {
                return EMPTY;
            }
            if y >= 4 && (1..=5).contains(&x) && (1..=5).contains(&z) {
                if z == 4 && x == 2 {
                    CREAM
                } else if z == 3 {
                    INK
                } else {
                    GOLD
                }
            } else {
                MINT
            }
        }),
    );
    add(
        Haunch,
        sculpt([8, 11, 9], |x, y, z| {
            if !oval(x - 4, y - 5, z - 4, 4, 5, 4) {
                EMPTY
            } else if z < 3 {
                JADE
            } else if y <= 3 {
                MINT
            } else {
                MOSS
            }
        }),
    );
    add(
        Toe,
        sculpt([7, 9, 3], |x, y, z| {
            if y > 4 && x % 3 != 0 || z == 2 && y > 5 {
                EMPTY
            } else if y >= 7 {
                GOLD
            } else {
                MOSS
            }
        }),
    );
    add(
        Tongue,
        sculpt([3, 10, 3], |x, y, z| {
            if y < 8 && x != 1 && z != 1 {
                EMPTY
            } else if z == 2 {
                [255, 166, 139]
            } else {
                PINK
            }
        }),
    );

    // A floating oxidised bell with a suspended chime, mask and two stone fists.
    add(
        Bell,
        sculpt([21, 21, 17], |x, y, z| {
            let a = (x - 10).abs();
            let b = (y - 10).abs();
            let r = a.max(b).max((a + b) * 3 / 4);
            let radius = if z < 3 { 10 } else { 9 - z / 5 };
            if r > radius || r < radius - 2 && z < 14 {
                return EMPTY;
            }
            if matches!(z, 1 | 5 | 13 | 16) {
                GOLD
            } else if z == 0 || z == 3 || z == 12 {
                BRONZE
            } else if (a + b + z) % 8 == 0 && z < 11 {
                PATINA
            } else {
                COPPER
            }
        }),
    );
    add(
        Crown,
        sculpt([17, 15, 8], |x, y, z| {
            let a = (x - 8).abs();
            let b = (y - 7).abs();
            if a + b > 12 || z >= 4 && a < 6 && b < 5 || z > 4 && (a + b) % 4 >= 2 {
                EMPTY
            } else if z == 1 || z >= 5 {
                GOLD
            } else {
                PATINA
            }
        }),
    );
    add(
        Visor,
        sculpt([13, 5, 7], |x, _, z| {
            let a = (x - 6).abs();
            if z == 0 && a > 4 {
                EMPTY
            } else if z >= 5 || a == 6 {
                BRONZE
            } else if z == 3 && a > 0 && a <= 4 {
                AQUA
            } else {
                INK
            }
        }),
    );
    add(
        Gauntlet,
        sculpt([10, 11, 12], |x, y, z| {
            if y > 8 && matches!(x, 3 | 6) && z < 7 {
                EMPTY
            } else if z == 8 || z >= 10 {
                GOLD
            } else if z == 0 || z == 7 || x == 0 {
                INDIGO
            } else if y >= 9 && z <= 5 {
                [110, 141, 154]
            } else {
                PATINA
            }
        }),
    );
    add(
        Chain,
        sculpt([4, 4, 9], |x, y, z| {
            if z % 3 == 0 {
                GOLD
            } else if (1..=2).contains(&x) && (1..=2).contains(&y) {
                BRONZE
            } else {
                EMPTY
            }
        }),
    );
    add(
        Clapper,
        sculpt([7, 7, 7], |x, y, z| {
            if !oval(x - 3, y - 3, z - 3, 3, 3, 3) {
                EMPTY
            } else if z == 3 {
                CREAM
            } else {
                AQUA
            }
        }),
    );
}
