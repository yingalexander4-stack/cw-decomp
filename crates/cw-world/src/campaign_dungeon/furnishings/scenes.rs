//! Small working scenes and textiles, built at voxel scale so their silhouettes,
//! colors and wear are visible to a player crossing the room.
use super::*;

const LINEN: Block = [201, 179, 132, 1];
const HIDE: Block = [151, 94, 47, 1];
const SLATE: Block = [77, 88, 92, 1];
const RED: Block = [148, 58, 43, 1];
const BLUE: Block = [50, 106, 120, 1];
const LEAF: Block = [79, 121, 69, 1];
const COAL: Block = [52, 49, 48, 1];

#[derive(Clone, Copy)]
pub(super) enum Tableau {
    Cot,
    Archive,
    Hearth,
    Provisions,
    Sawhorses,
    Bellows,
    Drill,
    MarketCloth,
    Herbs,
    Stele,
    Astrolabe,
    OreBench,
    Capstan,
    Drying,
}

impl Tableau {
    pub(super) fn size(self) -> [f32; 3] {
        use Tableau::*;
        match self {
            Cot | Hearth | Capstan => [7., 3., 5.],
            Archive | MarketCloth | Drill | Drying => [7., 3., 6.],
            Provisions | Herbs | OreBench | Sawhorses => [7., 3., 4.],
            Bellows | Stele | Astrolabe => [5., 3., 6.],
        }
    }
}

/// Keep the suspension, contents and paintwork part of each object. The checker
/// tests this whole rectangular volume before any boards or posts are laid.
pub(super) fn assemble(
    scene: Tableau,
    put: &mut impl FnMut(i32, i32, i32, i32, i32, i32, Block),
    site: usize,
    stone: Block,
    cloth: Block,
) {
    use Tableau::*;
    match scene {
        Cot => {
            for x in [-3, 3] {
                put(x, -1, 0, x, 1, 0, WOOD);
                put(x, 0, 1, x, 0, 4, WOOD);
                put(x, 0, 3, x, 0, 3, LINEN);
            }
            for x in -2i32..=2 {
                let z = 1 + x.abs() / 2;
                put(x, -1, z, x, 1, z, if x == 2 { LINEN } else { cloth });
            }
        }
        Archive => {
            for x in [-3, 3] {
                put(x, -1, 0, x, 1, 5, WOOD);
            }
            for z in [0, 3] {
                put(-2, -1, z, 2, 1, z, PLANK);
                for (i, color) in [RED, SLATE, LINEN, LEAF, cloth].into_iter().enumerate() {
                    let x = i as i32 - 2;
                    if x == 1 && z == 3 {
                        continue;
                    }
                    put(x, -1, z + 1, x, 0, z + 1 + i32::from(i % 3 != 1), color);
                }
            }
        }
        Hearth => {
            put(-3, -1, 0, 3, 1, 0, stone);
            for x in [-3, 3] {
                put(x, 0, 1, x, 0, 4, IRON);
            }
            put(-3, 0, 4, 3, 0, 4, IRON);
            put(0, 0, 2, 0, 0, 3, IRON);
            put(-1, -1, 1, 1, 1, 1, COAL);
            put(-1, 0, 2, 1, 1, 2, [128, 78, 50, 1]);
            put(0, 1, 2, 0, 1, 2, [187, 104, 52, 1]);
        }
        Provisions => {
            for (cx, cy, z, color) in [(-2, 0, 0, PLANK), (1, 0, 0, WOOD), (0, 0, 2, PLANK)] {
                put(cx - 1, cy - 1, z, cx + 1, cy + 1, z + 1, color);
                put(cx, cy - 1, z, cx, cy - 1, z + 1, LINEN);
                put(cx, cy - 1, z + 1, cx, cy + 1, z + 1, LINEN);
            }
        }
        Sawhorses => {
            for x in [-2, 2] {
                put(x, -1, 0, x, -1, 1, WOOD);
                put(x, 1, 0, x, 1, 1, WOOD);
                put(x, 0, 1, x, 0, 2, PLANK);
            }
            put(-3, 0, 2, 3, 0, 2, HIDE);
            put(3, 0, 2, 3, 0, 2, LINEN);
            put(-1, 0, 3, 0, 0, 3, IRON);
        }
        Bellows => {
            for x in [-2, 2] {
                put(x, -1, 0, x, 1, 1, IRON);
            }
            put(-2, -1, 2, 0, 1, 2, PLANK);
            put(-2, -1, 3, 0, 1, 3, HIDE);
            put(-2, -1, 4, 0, 1, 4, PLANK);
            put(-2, 0, 5, 0, 0, 5, WOOD);
            put(1, 0, 3, 2, 0, 3, BRASS);
        }
        Drill => {
            for x in [-3, 3] {
                put(x, -1, 0, x, 1, 0, WOOD);
                put(x, 0, 1, x, 0, 5, WOOD);
            }
            put(-3, 0, 4, 3, 0, 4, WOOD);
            for x in [-2, 1] {
                put(x, 0, 2, x + 1, 0, 4, cloth);
                put(x, 1, 3, x, 1, 3, BRASS);
                put(x, 0, 1, x, 0, 1, IRON);
            }
        }
        MarketCloth => {
            put(-3, -1, 0, -2, 1, 0, WOOD);
            put(2, -1, 0, 3, 1, 0, WOOD);
            put(-3, 0, 1, -3, 0, 5, WOOD);
            put(3, 0, 1, 3, 0, 5, WOOD);
            put(-3, 0, 5, 3, 0, 5, PLANK);
            for x in -2i32..=2 {
                let hem = 1 + i32::from(x > 0);
                put(x, 0, hem, x, 0, 4, if x % 2 == 0 { cloth } else { LINEN });
                put(x, 0, hem, x, 0, hem, BLUE);
            }
        }
        Herbs => {
            put(-3, -1, 0, 3, 1, 0, WOOD);
            put(-2, 0, 0, 2, 0, 0, [94, 68, 46, 1]);
            for x in [-2, 0, 2] {
                put(x, 0, 1, x, 0, 2, LEAF);
                put(x, 1, 1, x, 1, 1, LEAF);
                put(x, 0, 3, x, 0, 3, if x == 0 { LINEN } else { cloth });
            }
        }
        Stele => {
            put(-2, -1, 0, 2, 1, 0, stone);
            put(-1, 0, 1, 1, 1, 3, stone);
            put(0, 0, 4, 0, 1, 5, stone);
            put(-1, 1, 3, 1, 1, 3, BRASS);
            put(0, 1, 2, 0, 1, 2, cloth);
            put(0, 1, 1, 0, 1, 1, BRASS);
        }
        Astrolabe => {
            put(-2, -1, 0, 2, 1, 0, WOOD);
            put(0, 0, 1, 0, 0, 2, SLATE);
            for (x, z) in [
                (-1, 2),
                (0, 2),
                (1, 2),
                (-2, 3),
                (2, 3),
                (-2, 4),
                (2, 4),
                (-1, 5),
                (0, 5),
                (1, 5),
            ] {
                put(x, 0, z, x, 0, z, BRASS);
            }
            put(-2, 1, 3, -1, 1, 3, SLATE);
            put(0, 1, 4, 1, 1, 4, SLATE);
            put(0, 0, 3, 0, 0, 3, cloth);
        }
        OreBench => {
            for x in [-2, 2] {
                put(x, -1, 0, x, 1, 1, WOOD);
            }
            put(-3, -1, 2, 3, 1, 2, PLANK);
            let samples = if site >= 15 {
                [BRASS, SLATE, [132, 146, 150, 1]]
            } else {
                [stone, HIDE, SLATE]
            };
            for (i, ore) in samples.into_iter().enumerate() {
                let x = i as i32 * 2 - 2;
                put(x, 0, 3, x + 1, 0, 3, ore);
            }
        }
        Capstan => {
            put(-2, -1, 0, 2, 1, 0, WOOD);
            put(-1, -1, 1, 1, 1, 1, IRON);
            put(-1, -1, 2, 1, 1, 3, HIDE);
            put(-1, -1, 2, 1, -1, 2, LINEN);
            put(-3, 0, 4, 3, 0, 4, PLANK);
            put(0, -1, 4, 0, 1, 4, BRASS);
        }
        Drying => {
            for x in [-3, 3] {
                put(x, 0, 0, x, 0, 5, WOOD);
                put(x, -1, 0, x, 1, 0, WOOD);
            }
            put(-3, 0, 5, 3, 0, 5, LINEN);
            for (x, z) in [(-2, 2), (0, 3), (2, 1)] {
                let skin = if matches!(site, 12 | 13) {
                    [158, 175, 169, 1]
                } else {
                    HIDE
                };
                put(x, 0, z, x, 0, 4, skin);
                put(
                    x,
                    0,
                    z - 1,
                    x,
                    0,
                    z - 1,
                    if matches!(site, 12 | 13) { BLUE } else { LINEN },
                );
            }
        }
    }
}

fn tableau(group: Group, site: usize, variant: usize) -> Tableau {
    use Group::*;
    match group {
        Bunks | RoadCamp => Tableau::Cot,
        Scrivener | Stocks => Tableau::Archive,
        Dining | Pantry => Tableau::Hearth,
        Stores | Casks if matches!(site, 12 | 13) => Tableau::Capstan,
        Market if matches!(site, 6 | 12) => Tableau::Drying,
        Market | Weaving => Tableau::MarketCloth,
        Stores | Casks => Tableau::Provisions,
        Sawmill | Yard => Tableau::Sawhorses,
        Forge | Refinery => Tableau::Bellows,
        Garden => Tableau::Herbs,
        Votive | Sepulchre => Tableau::Stele,
        Survey if matches!(site, 1 | 4 | 16) => Tableau::OreBench,
        Survey if (site == 6 && variant != 0) || site == 9 => Tableau::Drying,
        Charts | Survey => Tableau::Astrolabe,
        Armory | Audience => Tableau::Drill,
        Excavation => Tableau::OreBench,
    }
}

pub(super) fn dress(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    center: [i32; 3],
    radii: [i32; 2],
    doors: [bool; 4],
    boss: bool,
    groups: &[Group; 3],
    space: &FurnishingSpace,
) {
    let [cx, cy, z] = center;
    let village = super::super::village(site / 3, site % 3, variant);
    let alignment = super::decoration_alignment(room, variant, site, b.x);
    let shape = space.shape;
    let closed = super::super::halls::enclosed(site, variant, room);
    // Castle courtyards have their own grass, paving and processional lanes.
    let court = site == 2 && !super::super::castle_plan::covered(variant, room);
    if !village && !court {
        paint_floor(
            b,
            site,
            variant,
            groups[0],
            center,
            alignment as i32,
            closed,
            boss,
        );
        if closed {
            dress_walls(b, site, room, center, radii, alignment, space);
        }
    }
    // Several village stations can share a single street. Keep their busiest
    // intersection free and put the workshop pieces at the sides instead.
    let number = if village || !closed && room % 3 == 0 {
        1
    } else {
        2
    };
    for (i, &group) in groups.iter().take(number).enumerate() {
        let obj = Object::Built(Joinery::Tableau(tableau(group, site, variant)));
        'search: for bay in 0..8 {
            let bay = (alignment * 2 + 3 * i + 3 * bay) % 8;
            let side = bay / 2;
            let yaw = (side as i32 + 1) % 4;
            let span = radii[1 - side % 2];
            let sign = if bay % 2 == 0 { -1 } else { 1 };
            for along in [span - 7, span - 5, span - 10, span - 13] {
                if doors[side] && along < space.door_radius + 4 {
                    continue;
                }
                let normal = shape.wall_depth(radii, side, sign * along);
                for inward in [3, 2, 4] {
                    let [dx, dy] = rot(sign * along, -normal + inward, yaw);
                    let p = [cx + dx, cy + dy, z + 1];
                    if fits(b, p, obj, yaw, space) {
                        install(b, p, obj, yaw, site);
                        break 'search;
                    }
                }
            }
        }
    }
}

/// Tint an existing face without filling a window, blocking a door or changing
/// a voxel's collision, lighting kind or flood-prevention flag.
pub(super) fn face(b: &mut Builder<'_>, [x, y, z]: [i32; 3], color: Block) {
    let old = b.zone.block(b.x + x, b.y + y, b.floor + z);
    if matches!(old[3] & 31, 1 | 3 | 4 | 5 | 6 | 9 | 10 | 11)
        || crate::surface::Finish::face_slot(old) != 0
    {
        b.put(x, y, z, [color[0], color[1], color[2], old[3]]);
    }
}

fn paint_floor(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    group: Group,
    center: [i32; 3],
    yaw: i32,
    closed: bool,
    boss: bool,
) {
    use Group::*;
    let [cx, cy, z] = center;
    let trim = b.t.trim;
    let cloth = b.t.accent;
    let put = |b: &mut Builder<'_>, x, y, mat| {
        let [dx, dy] = rot(x, y, yaw);
        face(b, [cx + dx, cy + dy, z], mat);
    };
    if site == 13 {
        // Flush deck hatch with dark spaced grating and four corner straps.
        for x in -4i32..=4 {
            for y in -3i32..=3 {
                let mat = if x.abs() >= 3 && y.abs() >= 2 {
                    IRON
                } else if x.abs() == 4 || y.abs() == 3 {
                    WOOD
                } else if (x + y.abs() % 2).rem_euclid(2) == 0 {
                    PLANK
                } else {
                    COAL
                };
                put(b, x, y, mat);
            }
        }
    } else if (closed || boss) && (matches!(site, 4 | 5 | 10 | 14) || site == 8 && variant == 3) {
        // Stone inlays around a sun disc, jungle stepped diamond, or tide rose.
        for x in -9i32..=9 {
            for y in -9i32..=9 {
                let (a, d) = (x.abs(), y.abs());
                let ring = a.max(d);
                let ink = match site {
                    4 | 5 if (45..=64).contains(&(a * a + d * d)) || ring <= 2 => Some(BRASS),
                    4 | 5 if (a == 0 || d == 0 || a == d) && (3..=9).contains(&ring) => Some(RED),
                    10 if (a + d) % 5 == 0 && a + d <= 10 => Some(trim),
                    10 if (a == 1 && d <= 3) || (d == 1 && a <= 3) => Some(LEAF),
                    8 | 14 if (a + d == 8) || ((a == 0 || d == 0) && ring <= 9) => Some(BRASS),
                    8 | 14 if a == d && (1..=4).contains(&a) => Some(BLUE),
                    _ => None,
                };
                if let Some(mat) = ink {
                    put(b, x, y, mat);
                }
            }
        }
    } else if closed
        && (boss
            || matches!(
                group,
                Bunks | Dining | Audience | Scrivener | Votive | Weaving | Charts
            ))
    {
        // A woven runner, with a narrow selvedge, a pair of woven diamonds
        // and short tassels at either end.
        for x in -3i32..=3 {
            for y in -11i32..=11 {
                let a = x.abs();
                let d = y.abs();
                let material = if d == 11 {
                    if a % 2 != 0 {
                        continue;
                    }
                    LINEN
                } else if a == 3 || d == 10 || a + (d - 5).abs() == 2 {
                    trim
                } else if y.rem_euclid(4) == 0 {
                    super::super::shade(cloth, -9)
                } else {
                    cloth
                };
                put(b, x, y, material);
            }
        }
    } else if matches!(group, Excavation | Sawmill | Yard | Forge | Refinery) {
        // The timbers left by a handcart point toward the work bay. Vary the
        // ends of the wheel ruts so the bare central path stays recognisable.
        for x in [-2, 2] {
            for y in 1..=10 {
                if (x + y + site as i32).rem_euclid(7) != 0 {
                    put(b, x + 7, y, if y % 4 == 0 { SLATE } else { WOOD });
                }
            }
        }
    } else if !closed
        && matches!(
            group,
            Market | RoadCamp | Stores | Garden | Weaving | Pantry | Survey
        )
    {
        // An outdoor work station gets a short reed mat beside its supplies.
        for x in -3i32..=3 {
            for y in -2i32..=2 {
                put(
                    b,
                    x - 8,
                    y - 7,
                    if x.abs() == 3 || y == 0 { HIDE } else { LINEN },
                );
            }
        }
    }
}

const CRESTS: [[[u8; 7]; 5]; 6] = [
    [
        *b"..x.x..",
        *b"x.x.x.x",
        *b".xxxxx.",
        *b".xooox.",
        *b".xxxxx.",
    ], // crown
    [
        *b"..xxx..",
        *b".x.o.x.",
        *b"x.xox.x",
        *b".x.o.x.",
        *b"..xxx..",
    ], // eye
    [
        *b".x.o.x.",
        *b"..xox..",
        *b"xxoooxx",
        *b"..xox..",
        *b".x.o.x.",
    ], // snow star
    [
        *b"...x...",
        *b"..xox..",
        *b".xooox.",
        *b"..xox..",
        *b"...x...",
    ], // temple diamond
    [
        *b"..xox..",
        *b"...o...",
        *b".xxoxx.",
        *b"x..o..x",
        *b".xxxxx.",
    ], // anchor
    [
        *b"..xxx..",
        *b".x...x.",
        *b"xx.o.xx",
        *b".x...x.",
        *b"..xxx..",
    ], // furnace wheel
];

fn dress_walls(
    b: &mut Builder<'_>,
    site: usize,
    room: usize,
    [cx, cy, z]: [i32; 3],
    radii: [i32; 2],
    alignment: usize,
    space: &FurnishingSpace,
) {
    let shape = space.shape;
    let chapter = site / 3;
    // Burial chambers use glazed masonry rather than cloth. Fortresses fly
    // swallowtailed colors; watch posts hang a single small banner.
    let glazed = matches!(site, 4 | 5 | 10 | 14);
    for side in 0..4 {
        let Some(along) = super::panel_center(site, room, radii[1 - side % 2], alignment, side)
        else {
            continue;
        };
        let yaw = (side as i32 + 1) % 4;
        if space.branch.is_some_and(|wing| (-4..=4).any(|u| {
            let t = along + u;
            let normal = shape.wall_depth(radii, side, t);
            let [dx, dy] = rot(t, -normal, yaw);
            wing.reserves([cx + dx, cy + dy], [0, 0])
        })) {
            continue;
        }
        let ground = if glazed { b.t.trim } else { b.t.accent };
        let top = if site == 13 { 5 } else { 7 };
        for (row, line) in CRESTS[chapter].iter().enumerate() {
            for (col, &c) in line.iter().enumerate() {
                let u = col as i32 - 3;
                if !glazed && row == 4 && u.abs() < 2 {
                    continue;
                }
                let mat = match c {
                    b'x' => {
                        if glazed {
                            SLATE
                        } else {
                            LINEN
                        }
                    }
                    b'o' => BRASS,
                    _ => ground,
                };
                let normal = shape.wall_depth(radii, side, along + u);
                let [dx, dy] = rot(along + u, -normal, yaw);
                face(b, [cx + dx, cy + dy, z + top - row as i32], mat);
            }
        }
        if !glazed {
            for u in -4..=4 {
                let normal = shape.wall_depth(radii, side, along + u);
                let [dx, dy] = rot(along + u, -normal, yaw);
                face(
                    b,
                    [cx + dx, cy + dy, z + top + 1],
                    if u == -4 || u == 4 { BRASS } else { WOOD },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_scenes_stay_inside_the_volume_checked_for_combat_clearance() {
        use Tableau::*;
        for scene in [
            Cot,
            Archive,
            Hearth,
            Provisions,
            Sawhorses,
            Bellows,
            Drill,
            MarketCloth,
            Herbs,
            Stele,
            Astrolabe,
            OreBench,
            Capstan,
            Drying,
        ] {
            let [w, d, h] = scene.size().map(|a| a as i32);
            let mut pieces = 0;
            assemble(
                scene,
                &mut |x0, y0, z0, x1, y1, z1, _| {
                    assert!(x0 <= x1 && y0 <= y1 && z0 <= z1);
                    assert!(
                        x0 >= -(w / 2)
                            && x1 <= w / 2
                            && y0 >= -(d / 2)
                            && y1 <= d / 2
                            && z0 >= 0
                            && z1 < h
                    );
                    pieces += 1;
                },
                13,
                SLATE,
                RED,
            );
            assert!(pieces >= 5);
        }
    }
}
