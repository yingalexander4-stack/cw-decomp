//! Furnish the edges of an encounter according to what the room or work site is used for.
//! The centre and door approaches belong to the patrols and the party.
mod hall_bays;
mod castle;
mod landmarks;
mod scenes;

pub(super) fn decoration_alignment(room: usize, variant: usize, site: usize, map_x: i32) -> usize {
    (room + variant + site + (map_x >> 8).rem_euclid(4) as usize) % 4
}

/// Horizontal centre of a tapestry or glazed panel, measured clockwise around
/// this face. The mason leaves a flat backing for the weaver or tile setter.
pub(super) fn panel_center(
    site: usize,
    room: usize,
    span: i32,
    alignment: usize,
    side: usize,
) -> Option<i32> {
    let opposite = (side + 4 - alignment) % 4;
    if opposite == 0 || opposite == 2 && !matches!(site, 0 | 13) {
        let sign = if (room + opposite / 2) % 2 == 0 { 1 } else { -1 };
        Some((span - 7) * sign)
    } else {
        None
    }
}

use super::{Builder, halls::RoomShape};
use crate::surface::Block;
use crate::zone::Static;

#[derive(Clone, Copy)]
enum Object {
    // Original Alpha static kind and collision box in blocks, also used by drawStatic.
    Native(u32, [f32; 3]),
    // Assets the Alpha static table doesn't contain. Their voxels are also their collision.
    Built(Joinery),
}

#[derive(Clone, Copy)]
enum Joinery {
    Throne,
    Sarcophagus,
    Rack,
    Cart,
    Vat,
    Chart,
    Relief,
    Tableau(scenes::Tableau),
    Bay(hall_bays::Fitting),
    Landmark(landmarks::Feature),
    Castle(castle::Fitting),
}

const BED: Object = Object::Native(0x13, [2., 3., 1.]);
const NIGHTSTAND: Object = Object::Native(0x14, [1., 1., 1.]);
const STOOL: Object = Object::Native(0x10, [1., 1., 0.5]);
const BENCH: Object = Object::Native(0x12, [3., 1., 0.4]);
const TABLE: Object = Object::Native(0x0c, [3., 3., 1.]);
const DESK: Object = Object::Native(0x1e, [3., 1., 1.]);
const CUPBOARD: Object = Object::Native(0x1d, [2.5, 1., 3.]);
const SHELF: Object = Object::Native(0x20, [2., 1., 1.57]);
const BARREL: Object = Object::Native(0x18, [2., 2., 2.]);
const CRATE: Object = Object::Native(0x19, [1.8; 3]);
const OPEN_CRATE: Object = Object::Native(0x1a, [2.1, 2.1, 1.05]);
const SACK: Object = Object::Native(0x1b, [1.5, 1.5, 1.4]);
const FLOWER_VASE: Object = Object::Native(0x3b, [1.4, 1.4, 1.8]);
const FLOWERS: Object = Object::Native(0x2f, [3., 1., 1.2]);
const MARKET: Object = Object::Native(0x15, [3.5, 2., 3.]);
const MAT: Object = Object::Native(0x45, [2., 3., 0.1]);
const ANVIL: Object = Object::Native(0x48, [1.; 3]);
const FURNACE: Object = Object::Native(0x47, [3., 3., 6.]);
const WORKBENCH: Object = Object::Native(0x4c, [1.8, 1.8, 1.2]);
const SAW: Object = Object::Native(0x4b, [1.5, 1.5, 1.]);
const LOOM: Object = Object::Native(0x4a, [2., 1.5, 2.]);
const WHEEL: Object = Object::Native(0x49, [1.5, 1.5, 1.]);

#[derive(Clone, Copy)]
enum Group {
    Bunks,
    Scrivener,
    Charts,
    Dining,
    Pantry,
    Stores,
    Casks,
    Stocks,
    Sawmill,
    Forge,
    Armory,
    RoadCamp,
    Yard,
    Market,
    Garden,
    Weaving,
    Votive,
    Sepulchre,
    Audience,
    Excavation,
    Refinery,
    Survey,
}

impl Group {
    /// Pieces in the same work station belong together: e.g. the forge has an
    /// anvil and a crate for stock, a sleeping bay has two beds and a shared table.
    /// Offsets run along the wall, then inward from it.
    fn pieces(self) -> &'static [(Object, i32, i32)] {
        use Group::*;
        match self {
            Bunks => &[(BED, -2, 0), (NIGHTSTAND, 0, 0), (BED, 2, 0)],
            Scrivener => &[(DESK, -1, 0), (STOOL, -1, 2), (SHELF, 2, 0)],
            Charts => &[
                (Object::Built(Joinery::Chart), 0, 0),
                (STOOL, 0, 3),
                (CUPBOARD, 5, 0),
            ],
            Dining => &[(TABLE, -1, 1), (BENCH, -1, -1), (BENCH, -1, 4)],
            Pantry => &[(CUPBOARD, -2, 0), (BARREL, 1, 0), (SACK, 3, 1)],
            Stores => &[(OPEN_CRATE, -2, 0), (CRATE, 1, 0), (SACK, 2, 2)],
            Casks => &[(BARREL, -2, 0), (BARREL, 1, 0), (BARREL, -1, 2)],
            Stocks => &[(SHELF, -2, 0), (SHELF, 1, 0), (OPEN_CRATE, 4, 0)],
            Sawmill => &[
                (Object::Built(Joinery::Rack), -2, 0),
                (SAW, 3, 0),
                (WORKBENCH, 5, 2),
            ],
            Forge => &[(FURNACE, -2, 0), (ANVIL, 1, 1), (OPEN_CRATE, 3, 0)],
            Armory => &[
                (Object::Built(Joinery::Rack), 0, 0),
                (WORKBENCH, 4, 0),
                (OPEN_CRATE, 4, 2),
            ],
            RoadCamp => &[(MAT, -2, 0), (MAT, 2, 0), (SACK, 0, -1)],
            Yard => &[(WORKBENCH, -2, 0), (BARREL, 0, 0), (OPEN_CRATE, 3, 0)],
            Market => &[(MARKET, -1, 0), (SACK, 2, 0), (OPEN_CRATE, 3, 2)],
            Garden => &[(FLOWERS, -2, 0), (BENCH, 2, 0), (FLOWER_VASE, 4, 1)],
            Weaving => &[(LOOM, -2, 0), (WHEEL, 1, 0), (SACK, 3, 1)],
            Votive => &[
                (Object::Built(Joinery::Relief), -3, 0),
                (Object::Native(0x0d, [3., 2., 1.]), 0, 0),
                (Object::Built(Joinery::Relief), 3, 0),
            ],
            Sepulchre => &[
                (Object::Built(Joinery::Sarcophagus), 0, 0),
                (Object::Built(Joinery::Relief), -4, 0),
                (Object::Built(Joinery::Relief), 4, 0),
            ],
            Audience => &[
                (Object::Built(Joinery::Throne), 0, 0),
                (Object::Built(Joinery::Relief), -4, 0),
                (Object::Built(Joinery::Relief), 4, 0),
            ],
            Excavation => &[
                (Object::Built(Joinery::Cart), 0, 0),
                (WORKBENCH, -4, 0),
                (CRATE, 4, 0),
            ],
            Refinery => &[
                (Object::Built(Joinery::Vat), 0, 0),
                (BARREL, -4, 0),
                (OPEN_CRATE, 4, 0),
            ],
            Survey => &[
                (Object::Built(Joinery::Chart), 0, 0),
                (OPEN_CRATE, -4, 0),
                (STOOL, 2, 2),
            ],
        }
    }
}

fn activity(site: usize, variant: usize, room: usize, enclosed: bool, boss: bool) -> [Group; 3] {
    use Group::*;
    if site == 2 && boss {
        return match variant {
            1 => [Charts, Audience, Stocks],
            3 => [Votive, Audience, Scrivener],
            _ => [Audience, Armory, Scrivener],
        };
    }
    if site == 2 {
        return castle::ward(variant, room).groups();
    }
    if super::village(site / 3, site % 3, variant) {
        return match (site, boss) {
            (4, true) => [Sepulchre, Votive, Stocks],
            (9 | 11, true) => [Audience, Weaving, Market],
            (12, true) => [Charts, Market, Casks],
            (15, true) => [Forge, Audience, Survey],
            (_, true) => [Audience, Market, Stores],
            (12, false) => match room % 3 {
                0 => [Casks, Market, Stores],
                1 => [Weaving, Survey, Yard], // nets and tide charts
                _ => [Sawmill, Stocks, Casks],
            },
            (11, false) => match room % 3 {
                0 => [Market, Weaving, Garden],
                1 => [Dining, Pantry, Stocks],
                _ => [Casks, Yard, Votive],
            },
            (9, false) => match room % 3 {
                0 => [Market, Weaving, Garden],
                1 => [Weaving, Casks, Yard],
                _ => [Yard, Sawmill, Stores],
            },
            (1, false) => [Sawmill, Yard, Stores],
            (4, false) => [Votive, Sepulchre, Survey],
            (6, false) => [Market, Armory, RoadCamp],
            (15, false) => [Forge, Refinery, Market],
            _ => [Market, Garden, Weaving],
        };
    }
    if variant == 3 {
        let local: &[Group] = match site {
            0 => &[Sawmill, Stores, Bunks, Charts], // windmill and watch
            1 => &[Sawmill, Forge, Armory, Yard, RoadCamp], // siege train
            2 | 3 | 17 => &[Votive, Scrivener, Dining, Stocks, Audience],
            4 => &[Excavation, Stores, Stocks, Votive], // insectoid warrens
            5 => &[Sepulchre, Survey, Votive, Excavation],
            6 => &[Sawmill, Casks, RoadCamp, Bunks], // driftwood camp
            7 => &[Armory, Bunks, Stocks, Pantry],   // gaol
            8 => &[Charts, Survey, Scrivener, Stocks], // observatory library
            9 => &[Yard, Sawmill, Casks, Survey],    // flood gates
            10 => &[Survey, Stores, Weaving, Garden], // aviaries & ropewalks
            11 => &[Armory, Garden, Pantry, Audience],
            12 => &[Yard, Market, Casks, Survey, Stocks], // divers and pearl factors
            13 => &[Casks, Armory, Charts, Sawmill, Pantry, Stores],
            14 => &[Votive, Sepulchre, Stocks, Charts],
            15 => &[Casks, Garden, Pantry, Scrivener], // baths
            16 => &[Forge, Refinery, Stocks, Stores, Market], // glass kilns
            _ => unreachable!(),
        };
        let start = if boss {
            local.len() - 1
        } else {
            room % local.len()
        };
        return [
            local[start],
            local[(start + 1) % local.len()],
            local[(start + 2) % local.len()],
        ];
    }
    if boss {
        return match site {
            0 | 6 | 12 => [Charts, Armory, Scrivener], // watch captain's quarters
            1 | 9 => [Armory, Audience, Stores],
            2 | 8 | 11 | 14 | 17 => [Audience, Votive, Scrivener],
            3 => [Audience, Market, Garden],
            4 | 5 | 10 => [Sepulchre, Votive, Votive],
            7 => [Audience, Dining, Armory],
            13 => [Charts, Scrivener, Casks], // captain's great cabin
            15 => [Audience, Armory, Votive],
            _ => [Forge, Survey, Refinery],
        };
    }
    let circuit: &[Group] = match (site, variant, enclosed) {
        (1, 2, false) | (4, 1, false) | (16, 0..=1, false) => &[Excavation, Yard, Survey, Stores],
        (16, 2, false) => &[Refinery, Casks, Survey, Yard],
        (0 | 6, _, false) => &[Survey, RoadCamp, Armory, Yard],
        (1 | 9, _, false) => &[Sawmill, Stores, RoadCamp, Yard],
        (3, 1, false) => &[Garden, Yard, Market, Casks],
        (3 | 11, _, false) => &[Market, Garden, Weaving, Casks],
        (4 | 5 | 10, _, false) => &[Survey, Votive, Stores, Excavation],
        (12 | 13, _, false) => &[Casks, Survey, Yard, Weaving],
        (15 | 17, _, false) => &[Survey, Armory, Casks, Yard],
        (_, _, false) => &[Garden, Armory, Stores, Yard],
        (0 | 6 | 12, _, true) => &[Charts, Bunks, Armory, Pantry, Scrivener, Stores],
        (1 | 9, _, true) => &[Armory, Bunks, Dining, Sawmill, Stores, Pantry],
        (2 | 8, _, true) => &[Armory, Dining, Bunks, Scrivener, Pantry, Weaving, Forge],
        (3 | 11, _, true) => &[Market, Stocks, Weaving, Dining, Pantry, Scrivener],
        (4 | 5 | 10, _, true) => &[Votive, Sepulchre, Scrivener, Stocks, Votive, Survey],
        (7, _, true) => &[Dining, Pantry, Bunks, Weaving, Armory, Stocks],
        (13, _, true) => &[Casks, Bunks, Charts, Pantry, Weaving, Stores],
        (14, _, true) => &[Votive, Charts, Garden, Stocks, Dining, Scrivener],
        (16, 2, true) => &[Refinery, Forge, Casks, Stores, Survey],
        (16, _, true) => &[Excavation, Forge, Survey, Stores, Yard],
        _ => &[Armory, Forge, Dining, Scrivener, Stores, Bunks],
    };
    let start = (room + variant) % circuit.len();
    [
        circuit[start],
        circuit[(start + 1) % circuit.len()],
        circuit[(start + 2) % circuit.len()],
    ]
}

impl Object {
    fn size(self) -> [f32; 3] {
        match self {
            Self::Native(_, size) => size,
            Self::Built(Joinery::Tableau(v)) => v.size(),
            Self::Built(Joinery::Castle(v)) => v.size(),
            Self::Built(Joinery::Bay(v)) => v.size(),
            Self::Built(Joinery::Landmark(landmarks::Feature::Drum)) => [9., 3., 6.],
            Self::Built(Joinery::Landmark(_)) => [11., 3., 6.],
            Self::Built(Joinery::Relief) => [1., 1., 3.],
            Self::Built(Joinery::Throne) => [3., 3., 5.],
            Self::Built(Joinery::Chart | Joinery::Sarcophagus | Joinery::Cart) => [5., 3., 3.],
            Self::Built(Joinery::Rack) => [5., 1., 4.],
            Self::Built(Joinery::Vat) => [3., 3., 4.],
        }
    }
}

fn rot(x: i32, y: i32, yaw: i32) -> [i32; 2] {
    match yaw.rem_euclid(4) {
        0 => [x, y],
        1 => [-y, x],
        2 => [-x, -y],
        _ => [y, -x],
    }
}

const WOOD: Block = [113, 74, 43, 1];
const PLANK: Block = [160, 115, 65, 1];
const IRON: Block = [68, 71, 74, 1];
const BRASS: Block = [186, 145, 65, 1];

fn joinery(b: &mut Builder<'_>, form: Joinery, [x, y, z]: [i32; 3], yaw: i32, site: usize) {
    let stone = b.t.trim;
    let cloth = b.t.accent;
    let mut box_at = |ax, ay, az, bx, by, bz, color| {
        let [x1, y1] = rot(ax, ay, yaw);
        let [x2, y2] = rot(bx, by, yaw);
        b.slab(
            [x + x1.min(x2), y + y1.min(y2), z + az],
            [x + x1.max(x2), y + y1.max(y2), z + bz],
            color,
        );
    };
    match form {
        Joinery::Bay(v) => v.build(&mut box_at, stone, cloth),
        Joinery::Tableau(v) => scenes::assemble(v, &mut box_at, site, stone, cloth),
        Joinery::Landmark(v) => landmarks::build(v, &mut box_at, stone, cloth),
        Joinery::Castle(v) => castle::build(v, &mut box_at, stone, cloth),
        Joinery::Relief => {
            box_at(0, 0, 0, 0, 0, 0, stone);
            box_at(0, 0, 1, 0, 0, 1, BRASS);
            box_at(0, 0, 2, 0, 0, 2, cloth);
        }
        Joinery::Chart => {
            for xx in [-2, 2] {
                for yy in [-1, 1] {
                    box_at(xx, yy, 0, xx, yy, 0, WOOD);
                }
            }
            box_at(-2, -1, 1, 2, 1, 1, PLANK);
            box_at(-1, 0, 2, 1, 1, 2, [225, 208, 159, 1]);
            box_at(0, 0, 2, 0, 1, 2, [110, 155, 165, 1]);
            box_at(2, -1, 2, 2, -1, 2, BRASS);
        }
        Joinery::Sarcophagus => {
            box_at(-2, -1, 0, 2, 1, 0, stone);
            box_at(-1, -1, 1, 1, 1, 1, stone);
            box_at(-2, -1, 2, 2, 1, 2, stone);
            box_at(-1, 0, 2, 1, 0, 2, BRASS);
        }
        Joinery::Throne => {
            box_at(-1, -1, 0, 1, 1, 0, stone);
            box_at(-1, -1, 1, 1, 1, 1, cloth);
            box_at(-1, 0, 2, -1, 1, 2, BRASS);
            box_at(1, 0, 2, 1, 1, 2, BRASS);
            box_at(-1, -1, 2, 1, -1, 4, stone);
            box_at(0, -1, 2, 0, -1, 4, cloth);
        }
        Joinery::Rack => {
            for xx in [-2, 2] {
                box_at(xx, 0, 0, xx, 0, 3, WOOD);
            }
            box_at(-2, 0, 1, 2, 0, 1, PLANK);
            for xx in [-1, 1] {
                box_at(xx, 0, 0, xx, 0, 2, WOOD);
                box_at(xx, 0, 3, xx, 0, 3, IRON);
            }
        }
        Joinery::Cart => {
            for xx in [-1, 1] {
                for yy in [-1, 1] {
                    box_at(xx, yy, 0, xx, yy, 0, IRON);
                }
            }
            box_at(-2, -1, 1, 2, 1, 1, WOOD);
            for yy in [-1, 1] {
                box_at(-2, yy, 2, 2, yy, 2, PLANK);
            }
            for xx in [-2, 2] {
                box_at(xx, 0, 2, xx, 0, 2, PLANK);
            }
            box_at(-1, 0, 2, 1, 0, 2, [112, 106, 99, 1]);
        }
        Joinery::Vat => {
            box_at(-1, -1, 0, 1, 1, 2, IRON);
            for xx in [-1, 1] {
                box_at(xx, -1, 3, xx, 1, 3, BRASS);
            }
            for yy in [-1, 1] {
                box_at(0, yy, 3, 0, yy, 3, BRASS);
            }
            box_at(
                0,
                0,
                3,
                0,
                0,
                3,
                if site == 16 { [207, 170, 45, 1] } else { stone },
            );
        }
    }
}

fn half_size(size: [f32; 3], rotation: i32) -> [f32; 2] {
    if rotation % 2 == 0 {
        [size[0] / 2., size[1] / 2.]
    } else {
        [size[1] / 2., size[0] / 2.]
    }
}

struct FurnishingSpace {
    shape: RoomShape,
    center: [i32; 3],
    radii: [i32; 2],
    patrols: Vec<([i32; 3], [i32; 2])>,
    door_radius: i32,
    gallery_doors: [bool; 4],
    branch: Option<super::treasury::Branch>,
}

/// Check the entire support and body before placing an object, including native
/// static hitboxes. Furniture may sit beside a staircase or on a gallery over another room.
fn fits(
    b: &Builder<'_>,
    pos: [i32; 3],
    obj: Object,
    yaw: i32,
    space: &FurnishingSpace,
) -> bool {
    let [rx, ry] = half_size(obj.size(), yaw).map(|h| (h + 0.499).floor() as i32);
    if space.branch.is_some_and(|wing| wing.reserves([pos[0], pos[1]], [rx, ry])) {
        return false;
    }
    let [dx, dy] = [pos[0] - space.center[0], pos[1] - space.center[1]];
    // The approach is a full-width continuation of the gallery. A prop on an
    // adjoining wall (or a concave return) can intrude into that approach too.
    let approaches = [(dx, dy, ry), (dy, dx, rx), (-dx, dy, ry), (-dy, dx, rx)];
    for (side, (forward, tangent, across)) in approaches.into_iter().enumerate() {
        if space.gallery_doors[side]
            && forward >= 0
            && tangent.abs() <= space.door_radius + across + 1
        {
            return false;
        }
    }
    // In an open rotunda a corner outside the floor may still be solid native
    // ground. Keep every corner of the fitting on the room's side of the wall.
    if space.shape != RoomShape::Rectangle
        && [dx - rx, dx + rx].into_iter().any(|x| {
            [dy - ry, dy + ry].into_iter().any(|y| !space.shape.interior(space.radii, x, y))
        })
    {
        return false;
    }
    !space.patrols.iter().any(|&([x, y, z], [w, d])| {
        (z + 1 - pos[2]).abs() < 6 && (pos[0] - x).abs() <= w + rx && (pos[1] - y).abs() <= d + ry
    }) && physically_fits(b, pos, obj, yaw)
}

fn physically_fits(b: &Builder<'_>, [x, y, z]: [i32; 3], obj: Object, yaw: i32) -> bool {
    clear_volume(b, [x, y, z], obj.size(), yaw)
}

pub(super) fn clear_volume(b: &Builder<'_>, [x, y, z]: [i32; 3], size: [f32; 3], yaw: i32) -> bool {
    zone_fits(b.zone, [b.x + x, b.y + y, b.floor + z], size, yaw)
}

pub(super) fn zone_fits(
    zone: &crate::zone::Zone,
    [wx, wy, wz]: [i32; 3],
    size: [f32; 3],
    yaw: i32,
) -> bool {
    let [hx, hy] = half_size(size, yaw);
    let [rx, ry] = [hx, hy].map(|h| (h + 0.499).floor() as i32);
    let height = size[2].ceil() as i32;
    if !zone.contains(wx - rx, wy - ry) || !zone.contains(wx + rx, wy + ry) {
        return false;
    }
    for xx in wx - rx..=wx + rx {
        for yy in wy - ry..=wy + ry {
            if matches!(zone.block(xx, yy, wz - 1)[3] & 31, 0 | 2)
                || (wz..wz + height).any(|h| zone.block(xx, yy, h)[3] & 31 != 0)
            {
                return false;
            }
        }
    }
    let x = (i64::from(wx) << 16) + 32768;
    let y = (i64::from(wy) << 16) + 32768;
    !zone.statics.iter().any(|s| {
        let [a, c] = half_size(s.scale, s.rotation);
        s.z < (i64::from(wz) << 16) + (size[2] * 65536.) as i64
            && s.z + (s.scale[2] * 65536.) as i64 > i64::from(wz) << 16
            && s.x.abs_diff(x) < ((hx + a + 0.15) * 65536.) as u64
            && s.y.abs_diff(y) < ((hy + c + 0.15) * 65536.) as u64
    })
}

fn install(b: &mut Builder<'_>, pos: [i32; 3], obj: Object, yaw: i32, site: usize) {
    // A table or chest on a sloped market street still needs a level footprint.
    let radii = half_size(obj.size(), yaw).map(|h| (h + 0.499).floor() as i32);
    b.level_lot([pos[0], pos[1]], radii);
    match obj {
        Object::Native(kind, scale) => b.zone.statics.push(Static {
            kind,
            scale,
            rotation: yaw,
            x: (i64::from(b.x + pos[0]) << 16) + 32768,
            y: (i64::from(b.y + pos[1]) << 16) + 32768,
            z: i64::from(b.floor + pos[2]) << 16,
            ..Static::NEW
        }),
        Object::Built(form) => joinery(b, form, pos, yaw, site),
    }
}

/// Homes are outside the fighting areas, with the doorway and aisle down the middle.
pub(super) fn furnish_home(
    b: &mut Builder<'_>,
    [x, y, z]: [i32; 3],
    yaw: i32,
    site: usize,
    house: usize,
) {
    b.light_home([x, y, z]);
    let pieces: &[(Object, i32, i32)] = match (site, house % 3) {
        (_, 0) => &[
            (BED, -3, 1),
            (NIGHTSTAND, -3, 3),
            (TABLE, 3, 2),
            (STOOL, 3, -1),
        ],
        (9, 1) => &[(LOOM, -3, 1), (WHEEL, -3, -2), (SACK, 3, 3), (BED, 3, -1)],
        (_, 1) => &[
            (WORKBENCH, -3, 1),
            (SAW, -3, -2),
            (BARREL, 3, 2),
            (BED, 3, -1),
        ],
        _ => &[(BED, -3, 1), (SHELF, 3, 2), (DESK, 3, -1), (STOOL, 3, -3)],
    };
    for &(obj, dx, dy) in pieces {
        let [dx, dy] = rot(dx, dy, yaw);
        let pos = [x + dx, y + dy, z + 1];
        if physically_fits(b, pos, obj, yaw) {
            install(b, pos, obj, yaw, site);
        }
    }
}

pub(super) fn furnish(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    center: [i32; 3],
    radii: [i32; 2],
    doors: [bool; 4],
    boss: bool,
    branch: Option<super::treasury::Branch>,
) {
    let enclosed = super::halls::enclosed(site, variant, room);
    let groups = activity(site, variant, room, enclosed, boss);
    let shape = RoomShape::at(site, variant, room);
    let [cx, cy, floor] = center;
    let village = super::village(site / 3, site % 3, variant);
    let clear: Vec<_> = if village {
        // A retinue may stand across the same square as its chief. Reserve both
        // halves of the shared square before placing either district's furniture.
        let count = super::room_count(site / 3, site % 3);
        (0..count)
            .map(|r| {
                (
                    super::station(site / 3, site % 3, variant, r),
                    if r + 1 == count { [4, 4] } else { [14, 13] },
                )
            })
            .collect()
    } else if shape != RoomShape::Rectangle && !boss {
        // Preserve the open centre and every patrol's swept rectangle. At an
        // angled wall this still leaves real alcoves between the watch posts.
        let (chapter, slot) = (site / 3, site % 3);
        let mut lanes = vec![(center, [10, 9])];
        for n in 0..super::guard_count(chapter, slot, room) {
            let [dx, dy] = super::layout_guard_offset(chapter, slot, variant, room, n);
            let circuit = super::patrol_circuit(chapter, slot, variant, room, n).unwrap_or([[0, 0]; 4]);
            for i in 0..4 {
                let [ax, ay] = circuit[i];
                let [bx, by] = circuit[(i + 1) % 4];
                lanes.push((
                    [cx + dx + (ax + bx) / 2, cy + dy + (ay + by) / 2, floor],
                    [3 + (ax - bx).abs() / 2, 3 + (ay - by).abs() / 2],
                ));
            }
        }
        lanes
    } else {
        vec![(center, [14, 13])]
    };
    let (door_radius, gallery_doors) = if village || (site, variant) == (3, 2) {
        (4, [false; 4])
    } else {
        (super::halls::door_radius(site, variant), doors)
    };
    let space = FurnishingSpace {
        shape, center, radii, patrols: clear, door_radius, gallery_doors, branch,
    };
    let featured = landmarks::featured(site, variant, room);
    if featured {
        landmarks::furnish(b, site, variant, center, radii, doors, &space);
    }
    if enclosed && !boss && !village {
        hall_bays::furnish(b, site, variant, room, &space);
    }
    if site == 2 {
        castle::furnish(b, variant, room, &space);
    }
    let mut occupied = [false; 8];
    for (g, group) in groups.iter().enumerate() {
        for attempt in 0..8 {
            // Use at most one station in each half-wall bay, clear of its doorway.
            let bay = (2 * (room + variant + g) + g + attempt) % 8;
            if occupied[bay] {
                continue;
            }
            let side = bay / 2;
            let tangent = radii[1 - side % 2];
            let sign = if bay % 2 == 0 { -1 } else { 1 };
            let yaw = (side as i32 + 1) % 4;
            let mut placed = 0;
            for &(mut obj, offset, inward) in group.pieces() {
                // The native wall shelves have wood, castle, stone and sandstone models.
                if let Object::Native(0x20, scale) = obj {
                    let shelf = match site {
                        3..=5 => 0x29,
                        2 | 8 | 11 => 0x23,
                        15..=17 => 0x26,
                        _ => 0x20,
                    };
                    obj = Object::Native(shelf + (room + variant) as u32 % 3, scale);
                }
                let ax = sign * (tangent - 7).max(5) + offset;
                let normal = shape.wall_depth(radii, side, ax);
                let edge = normal - 2 - inward;
                let size = obj.size();
                if ax.abs() as f32 + size[0] / 2. > (tangent - 1) as f32
                    || edge as f32 + size[1] / 2. > (normal - 1) as f32 + 0.5
                    || doors[side] && (ax.abs() as f32 - size[0] / 2.) < space.door_radius as f32 + 1.5
                {
                    continue;
                }
                let [dx, dy] = rot(ax, -edge, yaw);
                let pos = [cx + dx, cy + dy, floor + 1];
                if !fits(b, pos, obj, yaw, &space) {
                    continue;
                }
                install(b, pos, obj, yaw, site);
                placed += 1;
            }
            if placed > 0 {
                occupied[bay] = true;
                break;
            }
        }
    }
    scenes::dress(
        b, site, variant, room, center, radii, doors, boss, &groups, &space,
    );
    if featured {
        landmarks::paving(b, site, variant, center);
    }
    if !village && !occupied.contains(&true) {
        // Curved perimeter bays can be too shallow to fit a full work station.
        // Fit the smallest piece of the room's intended activity against a
        // real wall, outside the door and the patrol's swept area.
        let obj = groups[0].pieces().iter().map(|p| p.0)
            .min_by_key(|obj| {
                let [x, y, _] = obj.size();
                (x * y * 100.) as i32
            })
            .unwrap();
        for side in 0..4 {
            let yaw = (side as i32 + 1) % 4;
            let end = radii[1 - side % 2] - 2;
            for along in -end..=end {
                if doors[side] && along.abs() <= space.door_radius + 2 {
                    continue;
                }
                let normal = shape.wall_depth(radii, side, along);
                for inward in 2..=6 {
                    let [dx, dy] = rot(along, inward - normal, yaw);
                    let pos = [cx + dx, cy + dy, floor + 1];
                    if fits(b, pos, obj, yaw, &space) {
                        install(b, pos, obj, yaw, site);
                        return;
                    }
                }
            }
        }
    }
    if village && !occupied.contains(&true) {
        // A small raised dais might support nothing at the usual eighteen-block
        // outer edge. Look farther inward for a symmetric pair of local fittings.
        let obj = match site {
            4 => Object::Built(Joinery::Relief),
            15 => ANVIL,
            12 | 13 => BARREL,
            _ => OPEN_CRATE,
        };
        let mut found = 0;
        for r in (5..radii[0].min(radii[1])).rev() {
            for k in [-r, r] {
                for d in [-4, 4] {
                    for (x, y) in [(k, d), (d, k)] {
                        let pos = [cx + x, cy + y, floor + 1];
                        if fits(b, pos, obj, 0, &space) {
                            install(b, pos, obj, 0, site);
                            found += 1;
                            if found == 2 {
                                return;
                            }
                        }
                    }
                }
            }
        }
    }
}
