//! The four castles are planned as buildings. A ward fills its part of the keep,
//! adjoining guardrooms meet at their doorways and the optional wing rejoins the
//! residential range. The bridge castle uses the same doors at its island quays.
use super::{
    Builder, gate,
    halls::{Hall, RoomShape},
    shade,
};
use crate::surface::{Block, Finish};

use std::collections::HashSet;

type Point = [i32; 3];
// Floor centre, half-width, half-depth. The last room is the existing guardian.
type Ward = (Point, [i32; 2]);
const HIGH_KEEP: [Ward; 10] = [
    ([0, -81, 0], [40, 28]),
    ([-80, -81, 0], [32, 28]),
    ([-80, -23, 0], [31, 26]),
    ([-80, 35, 0], [30, 26]),
    ([-80, 87, 0], [29, 23]),
    ([-22, 87, 0], [26, 23]),
    ([62, 87, 0], [49, 23]),
    ([62, 35, 0], [48, 25]),
    ([-22, 35, 0], [28, 22]),
    ([-22, -9, 0], [gate::RADIUS; 2]),
];
const WATER_KEEP: [Ward; 10] = [
    ([0, -89, 3], [29, 22]),
    ([-77, -89, 4], [27, 22]),
    ([-77, -35, 4], [31, 24]),
    ([-77, 30, 5], [27, 24]),
    ([-77, 84, 5], [28, 23]),
    ([1, 84, 6], [25, 25]),
    ([71, 84, 6], [36, 23]),
    ([71, 17, 6], [35, 30]),
    ([1, 17, 7], [25, 23]),
    ([1, -39, 7], [gate::RADIUS; 2]),
];
const HILL_KEEP: [Ward; 10] = [
    ([0, -85, 0], [37, 24]),
    ([72, -85, 3], [29, 24]),
    ([72, -28, 6], [29, 24]),
    ([7, -28, 9], [28, 25]),
    ([-64, -28, 12], [29, 25]),
    ([-64, 25, 15], [27, 20]),
    ([-64, 84, 18], [32, 22]),
    ([0, 84, 21], [24, 22]),
    ([62, 84, 25], [28, 22]),
    ([42, 25, 30], [gate::RADIUS; 2]),
];
const ABBEY: [Ward; 10] = [
    ([0, -88, 0], [42, 22]),
    ([-78, -88, 0], [31, 22]),
    ([-78, -34, 0], [30, 26]),
    ([-78, 28, 0], [30, 29]),
    ([-78, 86, 0], [31, 24]),
    ([-15, 86, 0], [25, 24]),
    ([62, 86, 0], [34, 24]),
    ([78, 26, 0], [28, 25]),
    ([13, 26, 0], [25, 20]),
    ([13, -18, 0], [gate::RADIUS; 2]),
];
fn wards(variant: usize) -> &'static [Ward; 10] {
    [&HIGH_KEEP, &WATER_KEEP, &HILL_KEEP, &ABBEY][variant]
}
/// Soil supports the inhabited ranges and their connecting galleries. Empty
/// corners outside the keep belong to the hillside. The low approach reaches
/// the front ward from the surveyed road, including the gate towers.
pub(super) fn foundation_distance(variant: usize, x: i32, y: i32) -> f32 {
    let wards = wards(variant);
    let distance = |xmin: i32, ymin: i32, xmax: i32, ymax: i32| {
        let dx = (xmin - x).max(x - xmax).max(0);
        let dy = (ymin - y).max(y - ymax).max(0);
        dx * dx + dy * dy
    };
    let approach = -super::entrance_offset(0, 2, variant);
    let mut nearest = distance(-10, approach - 6, 10, wards[0].0[1]);
    for &([cx, cy, _], [rx, ry]) in wards {
        nearest = nearest.min(distance(cx - rx - 5, cy - ry - 5, cx + rx + 5, cy + ry + 5));
    }
    if nearest == 0 {
        return 0.;
    }
    let link = |from: Ward, to: Ward| {
        let f = face(from.0, to.0);
        let [dx, dy] = AXES[f];
        let ax = from.0[0] + dx * from.1[0];
        let ay = from.0[1] + dy * from.1[1];
        let bx = to.0[0] - dx * to.1[0];
        let by = to.0[1] - dy * to.1[1];
        let rim = gallery_half_width([ax, ay, 0], [bx, by, 0], f % 2, variant) + 2;
        distance(ax.min(bx) - rim, ay.min(by) - rim, ax.max(bx) + rim, ay.max(by) + rim)
    };
    for pair in wards.windows(2) {
        nearest = nearest.min(link(pair[0], pair[1]));
    }
    nearest = nearest.min(link(wards[5], wards[if variant == 2 { 9 } else { 8 }]));
    (nearest as f32).sqrt()
}

pub(super) fn station(variant: usize, room: usize) -> Point {
    wards(variant)[room].0
}

pub(super) fn landscape(b: &mut Builder<'_>, variant: usize) {
    match variant {
        0 => {}
        1 => super::grass_variants::island_shores(b),
        2 => {
            // Each broad bench extends into the slope. The retaining face is
            // exposed below the next tier; the ground behind remains solid.
            for &(at, r) in &HILL_KEEP {
                for dx in -r[0] - 6..=r[0] + 6 {
                    for dy in -r[1] - 6..=r[1] + 6 {
                        let fringe = (dx.abs() - r[0]).max(dy.abs() - r[1]).max(0);
                        let z = (at[2] - fringe * 3).max(0);
                        let [x, y] = [at[0] + dx, at[1] + dy];
                        let cap = if fringe <= 1 {
                            b.t.wall
                        } else {
                            [103, 132, 83, 1]
                        };
                        if super::surface(b.zone, b.x + x, b.y + y) <= b.floor + z {
                            b.grade(x, y, b.floor + z, cap);
                        }
                    }
                }
            }
        }
        _ => {
            // A garden cloister between the west range and the chapter house.
            let green = [83, 124, 70, 1];
            for x in [-37, -23] {
                for y in [12, 34] {
                    b.slab([x - 4, y - 6, 0], [x + 4, y + 6, 0], green);
                    for v in [-4, 0, 4] {
                        b.slab([x - 2, y + v, 1], [x + 2, y + v, 1], [62, 103, 55, 1]);
                    }
                }
            }
        }
    }
}

const AXES: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
fn face(a: Point, b: Point) -> usize {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    if dx.abs() > dy.abs() {
        if dx > 0 { 0 } else { 2 }
    } else if dy > 0 {
        1
    } else {
        3
    }
}
fn mouth(h: &Hall, face: usize) -> Point {
    let [dx, dy] = AXES[face];
    let [x, y, z] = h.center;
    [x + dx * h.radii[0], y + dy * h.radii[1], z]
}
const DRY: Block = [255, 255, 255, 0x40];

// The camera occupies a square aligned to the voxel grid. On an oblique
// gallery the opposite corners of that square reach different cross-sections.
fn gallery_half_width(a: Point, c: Point, axis: usize, variant: usize) -> i32 {
    let straight = if variant == 1 { 8 } else { 9 };
    let offset = (a[1 - axis] - c[1 - axis]).abs();
    let run = (a[axis] - c[axis]).abs().max(1);
    straight + (3 * offset + run - 1) / run
}

/// A continuously paved cross-section. Landings are much wider than a character;
/// support, vault and width follow the same tread all the way round a turn.
fn gallery(
    b: &mut Builder<'_>,
    a: Point,
    c: Point,
    direction: usize,
    variant: usize,
    entrance: bool,
    reserved: &mut HashSet<[i32; 2]>,
) -> Vec<[i32; 2]> {
    let axis = direction % 2;
    let other = 1 - axis;
    let rise = c[2] - a[2];
    let run = (c[axis] - a[axis]).abs();
    assert!(
        run >= rise.abs(),
        "castle gallery needs a walkable gradient"
    );
    let half = if entrance {
        7
    } else {
        gallery_half_width(a, c, axis, variant)
    };
    let roofed = !entrance && variant != 1 && variant != 2;
    let stone = Finish::Ashlar.apply(b.t.wall);
    let trim = Finish::Ashlar.apply(b.t.trim);
    let mut path = Vec::new();
    for i in 0..=run {
        let mut p = [0, 0];
        p[axis] = a[axis] + i * (c[axis] - a[axis]).signum();
        p[other] = a[other] + (c[other] - a[other]) * i / run.max(1);
        let z = a[2] + rise * i / run.max(1);
        let previous = a[other] + (c[other] - a[other]) * (i - 1).max(0) / run.max(1);
        let jog = previous - p[other];
        path.push(p);
        for side in -half - 1i32 + jog.min(0)..=half + 1 + jog.max(0) {
            let mut tile = p;
            tile[other] += side;
            let [x, y] = tile;
            reserved.insert(tile);
            // Lap both shoulders across oblique treads so the cloister has
            // no sidesteps between successive piers.
            let jamb = side <= -half - 1 + jog.max(0) || side >= half + 1 + jog.min(0);
            if variant == 1 && !entrance {
                let edge = i.min(run - i);
                // Vaulted foundations meet the quay and leave an open waterline
                // under the middle of the span.
                let depth = (5 - edge).max(1);
                b.slab([x, y, z - depth], [x, y, z], stone);
            } else {
                b.slab([x, y, (z - 7).min(0)], [x, y, z], stone);
            }
            b.put(
                x,
                y,
                z,
                if side.abs() == half {
                    trim
                } else {
                    shade(stone, 4)
                },
            );
            let high = if roofed {
                14 + (half - side.abs()) / 3
            } else {
                12
            };
            let parapet = match (entrance, variant, roofed) {
                (true, _, _) => 0,
                (false, _, true) => high,
                (false, _, false) => 4,
            };
            for dz in 1..=high {
                let mat = if jamb && dz <= parapet {
                    stone
                } else if roofed && dz == high {
                    trim
                } else {
                    DRY
                };
                b.put(x, y, z + dz, mat);
            }
            if roofed && jamb && i % 14 < 3 {
                b.put(x, y, z + high + 1, trim);
            }
        }
    }
    path
}

fn pave_ward(b: &mut Builder<'_>, variant: usize, room: usize, h: &Hall) {
    let [cx, cy, z] = h.center;
    let shape = RoomShape::at(2, variant, room);
    let stone = Finish::Ashlar.apply(b.t.wall);
    let paved = covered(variant, room);
    for dx in -h.radii[0]..=h.radii[0] {
        for dy in -h.radii[1]..=h.radii[1] {
            if !shape.contains(h.radii, dx, dy) {
                continue;
            }
            let (x, y) = (cx + dx, cy + dy);
            // Stone foundations reach the bed below the water castle's quays.
            // The spans themselves remain clear underneath.
            b.slab([x, y, if variant == 1 { -4 } else { 0 }], [x, y, z], stone);
            let margin = (h.radii[0] - dx.abs()).min(h.radii[1] - dy.abs());
            let joint = (dx + dy.div_euclid(4) * 5).rem_euclid(9) == 0 || dy.rem_euclid(4) == 0;
            let access = (dx.abs() <= 7 && h.doors[if dy >= 0 { 1 } else { 3 }])
                || (dy.abs() <= 7 && h.doors[if dx >= 0 { 0 } else { 2 }]);
            let tile = if paved || margin <= 3 || access {
                shade(stone, if joint { 0 } else { 12 })
            } else if room % 3 == 0 {
                [119, 141, 89, 1]
            } else {
                [164, 148, 116, 1]
            };
            b.put(x, y, z, tile);
        }
    }
}

/// A gallery is wider than its doorway. At a rotunda or a returning wall the
/// masonry can recede several blocks alongside the opening. Carry both jambs
/// back to the actual wall so the gallery only opens into the ward.
fn join_gallery(b: &mut Builder<'_>, variant: usize, room: usize, hall: Hall, face: usize, outer: i32) {
    let shape = RoomShape::at(2, variant, room);
    let [nx, ny] = AXES[face];
    let [cx, cy, z] = hall.center;
    let frame = super::halls::door_radius(2, variant);
    let high = if matches!(variant, 1 | 2) { 4 } else { 14 };
    let stone = Finish::Ashlar.apply(b.t.wall);
    let coping = Finish::Ashlar.apply(b.t.trim);
    for sign in [-1, 1] {
        for side in frame + 1..=outer {
            let t = sign * side;
            let depth = shape.wall_depth(hall.radii, face, t);
            for r in depth..=hall.radii[face % 2] {
                let x = cx + nx * r - ny * t;
                let y = cy + ny * r + nx * t;
                b.slab([x, y, z.min(0)], [x, y, z + high - 1], stone);
                b.put(x, y, z + high, coping);
            }
        }
    }
}

pub(super) fn covered(variant: usize, room: usize) -> bool {
    room == 9
        || match variant {
            0 => matches!(room, 1 | 2 | 5 | 6 | 8),
            1 => matches!(room, 1 | 4 | 6 | 8),
            2 => matches!(room, 2 | 3 | 5 | 8),
            _ => matches!(room, 1 | 2 | 5 | 6 | 8),
        }
}

pub(super) fn build(
    b: &mut Builder<'_>,
    variant: usize,
    reserved: &mut HashSet<[i32; 2]>,
) -> (Vec<Hall>, Vec<[i32; 2]>) {
    let mut halls: Vec<Hall> = wards(variant)
        .iter()
        .map(|&(center, radii)| Hall {
            center,
            radii,
            doors: [false; 4],
        })
        .collect();
    let approach = [0, -super::entrance_offset(0, 2, variant), 0];
    let mut links = Vec::new();
    halls[0].doors[3] = true;
    let mut connect = |from: usize, to: usize| {
        let f = face(halls[from].center, halls[to].center);
        halls[from].doors[f] = true;
        halls[to].doors[(f + 2) % 4] = true;
        links.push((from, to, f));
    };
    for i in 1..10 {
        connect(i - 1, i);
    }
    // An inner postern rejoins the keep after the requisite six guardrooms.
    // The full circuit is available for loot, extra patrols and exploration.
    if variant == 2 {
        connect(5, 9);
    } else {
        connect(5, 8);
    }
    for (room, h) in halls[..9].iter().enumerate() {
        pave_ward(b, variant, room, h);
        b.ordinary_hall(2, variant, room, h);
    }
    // The hall pass drills level door landings. Lay the ascending gallery after
    // it so a threshold on an upper terrace cannot replace a lower stair tread.
    let entry = gallery(b, approach, mouth(&halls[0], 3), 1, variant, true, reserved);
    for (from, to, f) in links {
        let a = mouth(&halls[from], f);
        let c = mouth(&halls[to], (f + 2) % 4);
        let outer = gallery_half_width(a, c, f % 2, variant) + 1;
        gallery(
            b,
            a,
            c,
            f,
            variant,
            false,
            reserved,
        );
        join_gallery(b, variant, from, halls[from], f, outer);
        join_gallery(b, variant, to, halls[to], (f + 2) % 4, outer);
    }
    (halls, entry)
}

/// Monumental roofs start above the camera and the existing furnishings. Raised
/// window bays admit daylight beneath a continuous roof or a crenellated parapet.
pub(super) fn upper_works(b: &mut Builder<'_>, variant: usize, halls: &[Hall]) {
    let roof = match variant {
        0 => [80, 97, 120, 1],
        1 => [65, 84, 106, 1],
        2 => [125, 83, 66, 1],
        _ => [82, 102, 97, 1],
    };
    let roof = Finish::Planks.apply(roof);
    let stone = Finish::Ashlar.apply(b.t.wall);
    let trim = Finish::Ashlar.apply(b.t.trim);
    for (room, h) in halls.iter().enumerate() {
        let boss = room == 9;
        let roofed = covered(variant, room);
        let [cx, cy, z] = h.center;
        let [rx, ry] = h.radii;
        let shape = RoomShape::at(2, variant, room);
        let base = if boss { gate::HEIGHT } else { 8 };
        let eave = if boss {
            if variant == 0 { 35 } else { 28 }
        } else if roofed {
            18
        } else {
            12
        };
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                if !shape.contains(h.radii, dx, dy) {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                let boundary = !shape.interior(h.radii, dx, dy);
                let along = if dx.abs() >= rx - 2 { dy } else { dx };
                let entrance_axis = (dx.abs() >= rx - 1
                    && dy.abs() <= 7
                    && h.doors[if dx > 0 { 0 } else { 2 }])
                    || (dy.abs() >= ry - 1 && dx.abs() <= 7 && h.doors[if dy > 0 { 1 } else { 3 }]);
                if boundary {
                    for dz in base..=eave {
                        if entrance_axis && !boss && dz <= 12 {
                            b.put(x, y, z + dz, DRY);
                            continue;
                        }
                        let window = roofed
                            && (11..=eave - 2).contains(&dz)
                            && (along + 1).rem_euclid(11) < 4
                            && dz % 10 > 2;
                        if window || (!roofed && dz > eave - 2 && along.rem_euclid(6) > 2) {
                            continue;
                        }
                        b.put(
                            x,
                            y,
                            z + dz,
                            if dz == base || dz == eave {
                                trim
                            } else {
                                stone
                            },
                        );
                    }
                }
                if roofed {
                    let pitch = (rx - dx.abs()).min(ry - dy.abs());
                    let height = if boss && variant == 0 {
                        eave
                    } else {
                        eave + pitch / 2
                    };
                    // The round choir cuts across the hip of the roof. Its curved
                    // wall follows that rising edge all the way to the tiles.
                    if boundary && height > eave + 1 {
                        b.slab([x, y, z + eave + 1], [x, y, z + height - 1], stone);
                    }
                    b.put(x, y, z + height, if boundary { trim } else { roof });
                } else if boundary && along.rem_euclid(9) == 0 {
                    b.put(x, y, z + eave, trim);
                }
            }
        }
        // The entrance drums straddle the front ward's occupied facade. The arch
        // uses the same threshold as the route, including its raised portcullis.
        if room == 0 && matches!(variant, 0 | 3) {
            let front = cy - ry;
            b.gatehouse_entrance(-front, false);
            for side in [-1, 1] {
                turret(b, [cx + side * 17, front, z], 5, 22, roof, variant == 3);
            }
        }
        if roofed && shape == RoomShape::Rectangle {
            trusses(b, h, variant, eave);
        }
        if roofed && !boss && shape == RoomShape::Rectangle {
            // Ridge louvres over the hearths split the long pitched halls. The
            // side openings are above the sightline across the fighting floor.
            let along_x = rx >= ry;
            let spacing = if along_x { rx } else { ry };
            for sign in [-1, 1] {
                let (x, y) = (
                    cx + if along_x { sign * spacing / 2 } else { 0 },
                    cy + if along_x { 0 } else { sign * spacing / 2 },
                );
                let ridge = z + eave + (rx - (x - cx).abs()).min(ry - (y - cy).abs()) / 2;
                for dx in -3i32..=3 {
                    for dy in -2i32..=2 {
                        if dx.abs() == 3 || dy.abs() == 2 {
                            if dx.abs() == 3 || dx % 2 == 0 {
                                b.slab(
                                    [x + dx, y + dy, ridge - 1],
                                    [x + dx, y + dy, ridge + 3],
                                    trim,
                                );
                            }
                        }
                        b.put(x + dx, y + dy, ridge + 4 + (2 - dy.abs()) / 2, roof);
                    }
                }
            }
        }
        if boss {
            match variant {
                // Four corner drums run the full height of the keep's upper storeys.
                // Only the royal donjon gets four full slate spires.
                0 => {
                    for sx in [-1, 1] {
                        for sy in [-1, 1] {
                            turret(b, [cx + sx * rx, cy + sy * ry, z + 10], 6, 32, roof, true);
                        }
                    }
                }
                // The bridge warden watches the six islets from one large drum.
                1 => turret(b, [cx, cy, z + eave + 2], 9, 15, roof, false),
                // A tall square watchtower at the uphill end of the red-roofed hall.
                2 => {
                    for dx in -7i32..=7 {
                        for dy in -7i32..=7 {
                            let r = dx.abs().max(dy.abs());
                            let x = cx + dx;
                            let y = cy + 6 + dy;
                            if r == 7 {
                                b.slab([x, y, z + eave], [x, y, z + eave + 17], stone);
                            }
                            b.put(x, y, z + eave + 18 + 7 - r, roof);
                        }
                    }
                    b.flag(cx, cy + 6, z + eave + 26, 10);
                }
                // The abbey west front has an open bell chamber in each tower.
                _ => {
                    for side in [-1, 1] {
                        let (x, y) = (cx + side * (rx - 2), cy - ry + 2);
                        for dx in [-4, 4] {
                            for dy in [-4, 4] {
                                b.slab(
                                    [x + dx - 1, y + dy - 1, z + 10],
                                    [x + dx + 1, y + dy + 1, z + eave + 12],
                                    stone,
                                );
                            }
                        }
                        b.slab([x - 6, y - 6, z + eave], [x + 6, y + 6, z + eave + 1], trim);
                        b.slab(
                            [x - 1, y - 1, z + eave + 6],
                            [x + 1, y + 1, z + eave + 11],
                            Finish::Iron.apply([155, 127, 66, 1]),
                        );
                        b.slab(
                            [x - 2, y - 2, z + eave + 5],
                            [x + 2, y + 2, z + eave + 5],
                            Finish::Iron.apply([156, 127, 67, 1]),
                        );
                        for dx in -6i32..=6 {
                            for dy in -6i32..=6 {
                                let rise = 6 - dx.abs().max(dy.abs());
                                b.slab(
                                    [x + dx, y + dy, z + eave + 13 + rise * 2],
                                    [x + dx, y + dy, z + eave + 14 + rise * 2],
                                    roof,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Tie beams carry the roof and the lighting above the fighting floor.
fn trusses(b: &mut Builder<'_>, hall: &Hall, variant: usize, eave: i32) {
    let [cx, cy, z] = hall.center;
    let [rx, ry] = hall.radii;
    let length = rx.max(ry);
    let half_span = rx.min(ry);
    let timber = Finish::Planks.apply([105, 77, 57, 1]);
    let iron = Finish::Iron.apply([71, 72, 74, 1]);
    let brass = [174, 135, 73, 1];
    let local = |along, across, high| {
        if rx >= ry {
            [cx + along, cy + across, z + high]
        } else {
            [cx + across, cy + along, z + high]
        }
    };
    let tie = eave - 1;
    // Keep the space between the main roof trusses roughly constant in long halls.
    let bays = (2 * length / 18).max(2);
    for index in 1..bays {
        let along = -length + 2 * length * index / bays;
        for offset in 0..=1 {
            b.slab(
                local(along + offset, -half_span, tie),
                local(along + offset, half_span, tie + 1),
                timber,
            );
            for side in [-1, 1] {
                for setback in 1..=5 {
                    let [x, y, height] = local(
                        along + offset,
                        side * (half_span - setback),
                        tie - 6 + setback,
                    );
                    b.slab([x, y, height], [x, y, height + 1], timber);
                }
            }
        }
        if index % 2 == 1 {
            // An octagonal wheel of candles on a forged cross and a central chain.
            b.slab(local(along, 0, tie - 4), local(along, 0, tie - 1), iron);
            let wheel = tie - 4;
            b.slab(local(along - 3, 0, wheel), local(along + 3, 0, wheel), iron);
            b.slab(local(along, -3, wheel), local(along, 3, wheel), iron);
            for x in -3i32..=3 {
                for y in -3i32..=3 {
                    let rim = x.abs().max(y.abs()) == 3 && x.abs() + y.abs() <= 4
                        || x.abs() == 2 && y.abs() == 2;
                    if rim {
                        let [xx, yy, zz] = local(along + x, y, wheel);
                        b.put(xx, yy, zz, brass);
                        if x == 0 || y == 0 {
                            b.put(xx, yy, zz + 1, b.t.light);
                        }
                    }
                }
            }
            b.emitter(local(along, 0, wheel + 1), 0x0d, 0., 0.);
        } else {
            // Short split-tailed household colours hang on either side of the aisle.
            let dye = [
                [64, 84, 139, 1],
                [52, 106, 111, 1],
                [146, 77, 55, 1],
                [102, 74, 109, 1],
            ][variant];
            for side in [-1, 1] {
                let near = half_span * side / 2;
                for fringe in -2i32..=2 {
                    let bottom = tie - 6 + i32::from(fringe == 0);
                    b.slab(
                        local(along, near + fringe, bottom),
                        local(along, near + fringe, tie - 1),
                        dye,
                    );
                    let [x, y, high] = local(along, near + fringe, tie - 3);
                    b.put(x, y, high, brass);
                }
            }
        }
    }
}

fn turret(b: &mut Builder<'_>, [x, y, z]: Point, r: i32, h: i32, roof: Block, spire: bool) {
    let stone = Finish::Ashlar.apply(b.t.wall);
    let cap = Finish::Ashlar.apply(b.t.trim);
    for dx in -r - 1..=r + 1 {
        for dy in -r - 1..=r + 1 {
            let d = dx * dx + dy * dy;
            if d > (r + 1) * (r + 1) {
                continue;
            }
            let radial = (d as f32).sqrt().round() as i32;
            if d >= (r - 2) * (r - 2) && d <= r * r {
                for dz in 0..h {
                    if (dx == 0 || dy == 0) && (4..=6).contains(&(dz % 11)) {
                        continue;
                    }
                    b.put(
                        x + dx,
                        y + dy,
                        z + dz,
                        if dz % 12 == 0 { cap } else { stone },
                    );
                }
            }
            b.put(x + dx, y + dy, z + h, cap);
            if spire {
                let rise = (r + 1 - radial).max(0) * 2;
                b.slab(
                    [x + dx, y + dy, z + h + rise + 1],
                    [x + dx, y + dy, z + h + rise + 2],
                    roof,
                );
            } else if radial >= r - 1 && (dx + dy).rem_euclid(5) < 3 {
                b.slab(
                    [x + dx, y + dy, z + h + 1],
                    [x + dx, y + dy, z + h + 3],
                    stone,
                );
            }
        }
    }
    b.flag(x, y, z + h + if spire { 2 * (r + 1) + 2 } else { 1 }, 7);
}
