//! A ward has space for a working household as well as its garrison. Choose the
//! room's use first so the large fittings and the small Alpha props belong together.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Fitting {
    Trestle,
    Bunks,
    Stalls,
    Butts,
    Wagon,
    Cellar,
    HerbBed,
    ReadingDesk,
    Choir,
    Windlass,
    ShipFrame,
}

use Fitting::*;

const IKODEN: [Fitting; 9] = [
    Stalls,
    Bunks,
    Cellar,
    Butts,
    Wagon,
    ReadingDesk,
    Trestle,
    HerbBed,
    Trestle,
];
const BRIDGE: [Fitting; 9] = [
    Wagon,
    Cellar,
    ShipFrame,
    Windlass,
    ReadingDesk,
    Windlass,
    Trestle,
    ShipFrame,
    Bunks,
];
const HILL: [Fitting; 9] = [
    Stalls,
    Wagon,
    Bunks,
    Cellar,
    Butts,
    Trestle,
    HerbBed,
    Stalls,
    ReadingDesk,
];
const ABBEY: [Fitting; 9] = [
    Wagon,
    ReadingDesk,
    Bunks,
    HerbBed,
    HerbBed,
    Trestle,
    Choir,
    Stalls,
    ReadingDesk,
];

pub(super) fn ward(variant: usize, room: usize) -> Fitting {
    [&IKODEN, &BRIDGE, &HILL, &ABBEY][variant][room]
}

impl Fitting {
    pub(super) fn groups(self) -> [Group; 3] {
        use Group::*;
        match self {
            Self::Trestle => [Dining, Pantry, Casks],
            Self::Bunks => [Group::Bunks, Armory, Weaving],
            Stalls => [Stores, Yard, Sawmill],
            Butts => [Armory, Yard, RoadCamp],
            Wagon => [Casks, Stocks, Stores],
            Cellar => [Pantry, Casks, Stocks],
            HerbBed => [Garden, Weaving, Yard],
            ReadingDesk => [Scrivener, Charts, Stocks],
            Choir => [Votive, Scrivener, Weaving],
            Windlass => [Casks, Yard, Stores],
            ShipFrame => [Sawmill, Stores, Casks],
        }
    }

    // A task needs more than one tool. Put its working partner across the bay:
    // a tug's winch beside its cradle, the organ beside the choir stalls, etc.
    fn companion(self) -> Object {
        use landmarks::Feature;
        let feature = match self {
            Trestle => Feature::Hearth,
            Bunks => Feature::Heraldry,
            Stalls => return Object::Built(Joinery::Castle(Wagon)),
            Butts => return Object::Built(Joinery::Tableau(scenes::Tableau::Drill)),
            Wagon => Feature::Scales,
            Cellar => Feature::Sacks,
            HerbBed => Feature::Fountain,
            ReadingDesk => Feature::Orrery,
            Choir => Feature::Organ,
            Windlass => Feature::Chain,
            ShipFrame => Feature::Hoist,
        };
        Object::Built(Joinery::Landmark(feature))
    }

    pub(super) fn size(self) -> [f32; 3] {
        match self {
            Trestle => [15., 9., 5.],
            Bunks => [13., 5., 8.],
            Stalls => [15., 7., 9.],
            Butts => [13., 5., 7.],
            Wagon => [15., 7., 7.],
            Cellar => [13., 5., 7.],
            HerbBed => [13., 7., 9.],
            ReadingDesk => [13., 7., 8.],
            Choir => [15., 7., 8.],
            Windlass => [13., 7., 7.],
            ShipFrame => [15., 7., 6.],
        }
    }
}

const CANVAS: Block = [218, 201, 156, 1];
const GARNET: Block = [140, 45, 52, 1];
const OLIVE: Block = [85, 112, 57, 1];
const STRAW: Block = [186, 148, 75, 1];
const INDIGO: Block = [58, 87, 132, 1];

/// Each fitting is a complete piece with a recognisable silhouette at the far end
/// of the room. Local +y faces the aisle. Keep its declared bounds in sync with size.
pub(super) fn build(
    fitting: Fitting,
    cuboid: &mut impl FnMut(i32, i32, i32, i32, i32, i32, Block),
    stone: Block,
    livery: Block,
) {
    let oak = crate::surface::Finish::Planks.apply(WOOD);
    let boards = crate::surface::Finish::Planks.apply(PLANK);
    match fitting {
        Trestle => {
            // A laid high table, two long benches and a runner with a woven hem.
            for x in [-5, 5] {
                cuboid(x, -2, 0, x, 2, 0, oak);
                cuboid(x, -1, 1, x, 1, 2, oak);
                for y in [-4, 4] {
                    cuboid(x, y, 0, x, y, 1, oak);
                }
            }
            cuboid(-7, -2, 2, 7, 2, 2, boards);
            for y in [-4, 4] {
                cuboid(-6, y, 1, 6, y, 1, boards);
            }
            cuboid(-7, 0, 3, 7, 0, 3, GARNET);
            for x in [-5, -2, 2, 5] {
                for y in [-1, 1] {
                    cuboid(x, y, 3, x, y, 3, CANVAS);
                }
            }
            for x in [-4, 4] {
                cuboid(x, 0, 3, x, 0, 4, BRASS);
            }
        }
        Bunks => {
            for x in [-6, 0, 6] {
                for y in [-2, 2] {
                    cuboid(x, y, 0, x, y, 7, oak);
                }
            }
            for z in [1, 5] {
                cuboid(-6, -2, z, 6, 2, z, boards);
                for x in [-5, 1] {
                    cuboid(x, -1, z + 1, x + 3, 1, z + 1, livery);
                    cuboid(x + 4, -1, z + 1, x + 4, 1, z + 1, CANVAS);
                }
            }
            for z in [1, 3, 5] {
                cuboid(-6, 2, z, -4, 2, z, boards);
            }
        }
        Stalls => {
            // A tiled, lean-to stable with two open stalls and a hay manger.
            for x in [-7, 0, 7] {
                cuboid(x, -3, 0, x, -3, 8, oak);
                cuboid(x, 3, 0, x, 3, 6, oak);
                cuboid(x, -2, 1, x, 2, 2, boards);
                cuboid(x, -2, 4, x, 2, 4, boards);
            }
            for y in -3i32..=3 {
                let z = 8 - (y + 3) / 3;
                cuboid(-7, y, z, 7, y, z, [116, 77, 64, 1]);
            }
            cuboid(-6, -3, 0, 6, -2, 3, boards);
            for x in [-4, 3] {
                cuboid(x, -2, 4, x + 2, -1, 4, STRAW);
            }
            // A saddle blanket and bridle hang from the cross rail. The other
            // stall has a low, straw-filled trough visible from the aisle.
            cuboid(-7, 1, 3, 0, 1, 3, oak);
            cuboid(-4, 1, 4, -3, 2, 4, livery);
            cuboid(-4, 2, 3, -3, 2, 3, CANVAS);
            for x in [2, 5] {
                cuboid(x, 1, 0, x, 2, 1, oak);
            }
            cuboid(1, 0, 1, 6, 2, 1, boards);
            cuboid(2, 1, 2, 5, 1, 2, STRAW);
            cuboid(6, 2, 4, 6, 2, 5, IRON);
            cuboid(6, 3, 5, 6, 3, 5, BRASS);
        }
        Butts => {
            // Paired straw archery butts on timber trestles with a raked backstay.
            for x in [-4, 4] {
                cuboid(x, -1, 0, x, 1, 5, oak);
                cuboid(x, -2, 0, x, -2, 1, oak);
                for dz in -2i32..=2 {
                    let half = if dz.abs() == 2 { 1 } else { 2 };
                    cuboid(x - half, 0, 4 + dz, x + half, 1, 4 + dz, STRAW);
                }
                cuboid(x - 1, 1, 3, x + 1, 1, 5, CANVAS);
                cuboid(x, 1, 4, x, 1, 4, GARNET);
            }
        }
        Wagon => {
            for x in [-4, 3] {
                for y in [-3, 3] {
                    cuboid(x - 1, y, 0, x + 1, y, 2, IRON);
                    cuboid(x, y, 1, x, y, 1, boards);
                }
            }
            cuboid(-6, -2, 2, 5, 2, 2, oak);
            for y in [-2, 2] {
                cuboid(-6, y, 3, 4, y, 4, boards);
                cuboid(5, y, 2, 7, y, 2, oak);
            }
            for x in [-4, -1] {
                cuboid(x, -1, 3, x + 2, 1, 5, STRAW);
                cuboid(x + 1, -1, 5, x + 1, 1, 5, CANVAS);
            }
            cuboid(-4, 0, 6, -2, 0, 6, STRAW);
        }
        Cellar => {
            // Large hooped tuns lying in a common timber cradle.
            for x in [-4, 4] {
                cuboid(x - 2, -2, 0, x + 2, 2, 0, oak);
                for dz in 0i32..5 {
                    let r = if dz == 0 || dz == 4 { 1 } else { 2 };
                    cuboid(x - r, -2, 1 + dz, x + r, 2, 1 + dz, boards);
                    cuboid(x - r, -1, 1 + dz, x + r, -1, 1 + dz, IRON);
                }
                cuboid(x, 2, 2, x, 2, 2, BRASS);
            }
            cuboid(-6, -2, 6, 6, -2, 6, oak);
        }
        HerbBed => {
            cuboid(-6, -3, 0, 6, 3, 0, stone);
            cuboid(-5, -2, 0, 5, 2, 0, [91, 70, 49, 1]);
            for x in [-4, 4] {
                cuboid(x, 0, 1, x, 0, 5, oak);
                cuboid(x - 2, -1, 5, x + 2, 1, 6, OLIVE);
                cuboid(x - 1, -2, 6, x + 1, 2, 7, [101, 133, 70, 1]);
                cuboid(x, 0, 8, x, 0, 8, OLIVE);
            }
            for x in [-4, -2, 0, 2, 4] {
                cuboid(x, 2, 1, x, 2, 1, OLIVE);
                cuboid(x, 2, 2, x, 2, 2, if x == 0 { CANVAS } else { livery });
            }
        }
        ReadingDesk => {
            for x in [-6, 0, 6] {
                cuboid(x, -3, 0, x, -1, 7, oak);
            }
            for z in [0, 3, 6] {
                cuboid(-6, -3, z, 6, -1, z, boards);
                if z < 6 {
                    for x in [-5, -4, -2, 1, 2, 4, 5] {
                        let book = [GARNET, OLIVE, INDIGO, CANVAS][(x + 6) as usize % 4];
                        cuboid(x, -2, z + 1, x, -1, z + 2, book);
                    }
                }
            }
            for x in [-4, 4] {
                cuboid(x, 1, 0, x, 2, 2, oak);
            }
            cuboid(-5, 1, 2, 5, 3, 2, boards);
            cuboid(-3, 1, 3, -1, 2, 3, CANVAS);
            cuboid(2, 2, 3, 2, 2, 3, BRASS);
        }
        Choir => {
            for x in -7i32..=7 {
                let high = if x.rem_euclid(4) == 1 { 7 } else { 5 };
                cuboid(x, -3, 0, x, -2, high, oak);
                cuboid(x, -1, 1, x, 0, 1, boards);
                if high == 7 {
                    cuboid(x, -1, 0, x, 1, 3, boards);
                    cuboid(x, 1, 4, x, 1, 4, BRASS);
                } else {
                    cuboid(x, -2, 2, x, -2, 4, GARNET);
                }
            }
            for x in [-4, 4] {
                cuboid(x, 2, 0, x, 2, 2, oak);
                cuboid(x - 1, 1, 3, x + 1, 3, 3, boards);
                cuboid(x, 2, 4, x + 1, 2, 4, CANVAS);
            }
        }
        Windlass => {
            cuboid(-6, -3, 0, 6, 3, 0, boards);
            for x in [-4, 4] {
                cuboid(x, -2, 1, x, 2, 1, oak);
                cuboid(x, 0, 1, x, 0, 5, oak);
            }
            cuboid(-6, 0, 3, 6, 0, 3, IRON);
            for x in -3i32..=3 {
                cuboid(x, -1, 2, x, 1, 4, if x % 2 == 0 { CANVAS } else { STRAW });
            }
            cuboid(5, -2, 3, 5, 2, 3, oak);
            cuboid(5, 0, 1, 5, 0, 6, oak);
            cuboid(5, -2, 3, 6, -2, 3, BRASS);
        }
        ShipFrame => {
            // A painted port strake is still intact; on the other side the
            // shipwright has stripped the planking to expose the curved ribs.
            for x in [-4, 4] {
                cuboid(x, -3, 0, x, 3, 0, oak);
                cuboid(x, -1, 1, x, 1, 1, oak);
            }
            for x in -7i32..=7 {
                let tip = (x.abs() - 4).max(0);
                let beam = (3 - tip).max(0);
                let sheer = 4 + tip / 2;
                cuboid(x, 0, 2 + tip / 2, x, 0, 2 + tip, oak);
                for side in [-1, 1] {
                    if side == 1 && x < 3 && x % 3 != 0 {
                        continue;
                    }
                    let belly = side * (beam - 1).max(0);
                    cuboid(
                        x,
                        belly.min(0),
                        2 + tip / 2,
                        x,
                        belly.max(0),
                        2 + tip / 2,
                        boards,
                    );
                    cuboid(x, belly, 3 + tip / 2, x, belly, sheer, boards);
                    cuboid(x, side * beam, sheer, x, side * beam, sheer, INDIGO);
                }
                if x == -2 || x == 3 {
                    cuboid(x, -beam, sheer, x, beam, sheer, boards);
                }
            }
            // A raised stem and transom frame the open boat's ends.
            cuboid(7, 0, 4, 7, 0, 5, CANVAS);
            cuboid(-6, -1, 4, -6, 1, 5, boards);
        }
    }
}

/// The hooves wear a patch of ground at the mangers. Only the grass or earth
/// of the bailey wears through, leaving courses of paved stone undisturbed.
fn stable_ground(b: &mut Builder<'_>, [x, y, z]: [i32; 3], yaw: i32) {
    for u in -6i32..=6 {
        for v in -2i32..=6 {
            if u.abs() + (v - 1).max(0) > 9 {
                continue;
            }
            let [dx, dy] = rot(u, v, yaw);
            let p = [x + dx, y + dy, z - 1];
            let block = b.zone.block(b.x + p[0], b.y + p[1], b.floor + p[2]);
            if block[..3] == [119, 141, 89] || block[..3] == [164, 148, 116] {
                let hue = match (u * 5 + v * 3).rem_euclid(13) {
                    0 | 1 if v < 3 => STRAW,
                    2 | 3 => [158, 138, 95, 1],
                    _ => [147, 129, 89, 1],
                };
                scenes::face(b, p, hue);
            }
        }
    }
}

/// The guardian has a household standard on a closed wall, visible across the
/// keep. Its crowned oak, anchor, peaks or bell distinguishes the four houses.
fn standard(b: &mut Builder<'_>, variant: usize, space: &FurnishingSpace) {
    let [cx, cy, z] = space.center;
    let arms = [
        [".ooo.", "ooooo", ".ooo.", "..o..", ".ooo."],
        ["..o..", ".ooo.", "..o..", "o.o.o", ".ooo."],
        [".....", ".o...", "ooo.o", "ooooo", "ooooo"],
        ["..o..", ".ooo.", ".ooo.", "ooooo", "..o.."],
    ];
    let livery = [INDIGO, [54, 110, 116, 1], GARNET, [103, 71, 111, 1]][variant];
    let Some(side) = space.gallery_doors.iter().position(|&door| !door) else {
        return;
    };
    let yaw = (side as i32 + 1) % 4;
    // Hang it above the existing furnishings and windows at player height.
    let edge = space.radii[side % 2] - 2;
    for u in -5i32..=5 {
        let [dx, dy] = rot(u, -edge, yaw);
        let (x, y) = (cx + dx, cy + dy);
        let bottom = 7 + i32::from(u.abs() > 2) + i32::from(u.abs() == 5);
        b.slab(
            [x, y, z + bottom],
            [x, y, z + 18],
            if u.abs() == 5 { BRASS } else { livery },
        );
        if u.abs() <= 2 {
            for row in 0..5 {
                if arms[variant][row].as_bytes()[(u + 2) as usize] == b'o' {
                    b.put(x, y, z + 15 - row as i32, CANVAS);
                }
            }
        }
    }
    for u in -6..=6 {
        let [dx, dy] = rot(u, -edge, yaw);
        b.put(cx + dx, cy + dy, z + 19, WOOD);
        if u.abs() == 6 {
            // Brackets fix both ends of the spar into the ward's masonry.
            for d in 1..=2 {
                let [x, y] = rot(u, -edge - d, yaw);
                b.put(cx + x, cy + y, z + 19, IRON);
            }
        }
    }
}

/// Wall bays are large enough to be read in third person. Bring them in from the
/// perimeter, alternating ends and keeping a whole doorway and patrol lane clear.
pub(super) fn furnish(b: &mut Builder<'_>, variant: usize, room: usize, space: &FurnishingSpace) {
    if room == 9 {
        standard(b, variant, space);
        return;
    }
    let fitting = ward(variant, room);
    let [cx, cy, z] = space.center;
    let [rx, ry] = space.radii;
    let number = if rx.max(ry) >= 38 { 4 } else { 3 };
    // Keep a walkable aisle between pieces, including the empty space under
    // trestles and open furniture that the voxel occupancy check cannot see.
    let mut bays: Vec<([i32; 2], [i32; 2])> = Vec::with_capacity(number);
    for pass in 0..2 {
        for side in 0..4 {
            let object = if bays.len() % 2 == 1 {
                fitting.companion()
            } else {
                Object::Built(Joinery::Castle(fitting))
            };
            let [width, depth, _] = object.size();
            let half = width as i32 / 2;
            let thick = depth as i32 / 2;
            let side = (side + 2 * room + variant) % 4;
            let span = space.radii[1 - side % 2];
            let yaw = (side as i32 + 1) % 4;
            let sign = if (pass + side + room) % 2 == 0 { -1 } else { 1 };
            'bay: for tangent in [span * 2 / 3, span / 2, span - half - 3, span / 3] {
                if tangent + half >= span {
                    continue;
                }
                let tangent = tangent * sign;
                let normal = space.shape.wall_depth(space.radii, side, tangent);
                for distance in [thick + 8, thick + 5, thick + 2] {
                    if normal - distance <= thick {
                        continue;
                    }
                    let [dx, dy] = rot(tangent, distance - normal, yaw);
                    let at = [cx + dx, cy + dy, z + 1];
                    let footprint = if yaw % 2 == 0 {
                        [half, thick]
                    } else {
                        [thick, half]
                    };
                    let crowded = bays.iter().any(|&(p, r)| {
                        (dx - p[0]).abs() <= footprint[0] + r[0] + 4
                            && (dy - p[1]).abs() <= footprint[1] + r[1] + 4
                    });
                    if !crowded && fits(b, at, object, yaw, space) {
                        if matches!(object, Object::Built(Joinery::Castle(Stalls))) {
                            stable_ground(b, at, yaw);
                        }
                        install(b, at, object, yaw, 2);
                        bays.push(([dx, dy], footprint));
                        if bays.len() == number {
                            return;
                        }
                        break 'bay;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_castle_fitting_stays_within_its_reserved_space() {
        // The camera and guard clearance check runs against this unrotated
        // envelope, which must include every bookcase, candle and canopy.
        for fitting in [
            Trestle,
            Bunks,
            Stalls,
            Butts,
            Wagon,
            Cellar,
            HerbBed,
            ReadingDesk,
            Choir,
            Windlass,
            ShipFrame,
        ] {
            let [w, d, h] = fitting.size().map(|v| v as i32);
            let mut pieces = 0;
            build(
                fitting,
                &mut |x0, y0, z0, x1, y1, z1, _| {
                    assert!(x0 <= x1 && y0 <= y1 && z0 <= z1);
                    assert!(x0 >= -w / 2 && x1 <= w / 2 && y0 >= -d / 2 && y1 <= d / 2);
                    assert!(z0 >= 0 && z1 < h);
                    pieces += 1;
                },
                CANVAS,
                INDIGO,
            );
            assert!(pieces > 10);
        }
    }
}
