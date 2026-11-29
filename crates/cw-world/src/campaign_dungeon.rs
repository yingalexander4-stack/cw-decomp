//! Seed-specific, hand-built checkpoint dungeons. Coordinates in the builder are in
//! blocks relative to the atlas pin and the local ground floor. South is the public entrance.
use crate::World;
use crate::campaign::{CHAPTERS, dungeon_at};
use crate::surface::Block;
use crate::zone::{Spawn, SpawnAi, Zone};

const GROUP: i64 = 0x4357_4400_0000_0000;
const ROOMS: usize = 4;
pub const SENTRY_COUNT: usize = 6;
const NEVER_KILLED: u32 = u32::MAX;

pub fn guard_id(chapter: usize, slot: usize, room: usize, side: usize) -> i64 {
    GROUP + ((chapter * 3 + slot) * 16 + room * 2 + side) as i64
}

pub fn boss_id(chapter: usize, slot: usize) -> i64 {
    guard_id(chapter, slot, 3, 0)
}

fn member(id: i64) -> Option<(usize, usize)> {
    if !(GROUP..GROUP + 18 * 16).contains(&id) {
        return None;
    }
    let n = (id - GROUP) as usize;
    (n % 16 <= SENTRY_COUNT).then_some((n / 16, n % 16))
}

pub fn boss_site(id: i64) -> Option<(usize, usize)> {
    let (site, n) = member(id)?;
    (n == SENTRY_COUNT).then_some((site / 3, site % 3))
}

pub fn room_of(id: i64) -> Option<usize> {
    member(id).map(|(_, n)| n / 2)
}

/// A spawn's native death-day word survives both zone unloading and the countdown
/// expiring. Only a kill sets the word, so simply unloading a distant guard never
/// opens the next chamber. The final boss can be approached from any direction.
pub fn unlocked_room(zone: &Zone) -> usize {
    zone.spawns
        .iter()
        .filter(|s| s.f38[1] == NEVER_KILLED)
        .filter_map(|s| room_of(s.id()))
        .min()
        .unwrap_or(ROOMS - 1)
}

#[derive(Clone, Copy)]
struct Theme {
    wall: Block,
    trim: Block,
    accent: Block,
    light: Block,
    guards: [i32; 2],
    boss: i32,
}

const fn theme(w: u32, t: u32, a: u32, l: u32, guards: [i32; 2], boss: i32) -> Theme {
    const fn rgb(hex: u32, kind: u8) -> Block {
        [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, kind]
    }
    Theme {
        wall: rgb(w, 1),
        trim: rgb(t, 1),
        accent: rgb(a, 1),
        light: rgb(l, 13),
        guards,
        boss,
    }
}
const THEMES: [Theme; 18] = [
    theme(0x69432a, 0xa66941, 0x56883c, 0xffcb69, [0x45, 0x66], 0x36), // Hollowroot
    theme(0x643b35, 0xb96433, 0x443c4b, 0xffa238, [0x2c, 0x2f], 0x2e), // Copperbell
    theme(0x548877, 0x286660, 0x89cec2, 0xffacdc, [0x35, 0x36], 0x34), // Glasswing
    theme(0xc19053, 0xe3c78c, 0x886133, 0xffcf50, [0x33, 0x48], 0x4e), // Sun-Dial
    theme(0xad8255, 0x355b80, 0x4d9aab, 0x80f2dd, [0x53, 0x54], 0x51), // Indigo Cistern
    theme(0x926139, 0x4a4554, 0xd3ab60, 0xffcf71, [0x11, 0x2a], 0x4d), // Jackal
    theme(0x557b99, 0x9dc5d1, 0x77adc4, 0xc1ffff, [0x31, 0x41], 0x71), // Rimeglass
    theme(0x495078, 0x7d6b9c, 0x60c9af, 0x9efccf, [0x31, 0x50], 0x72), // Aurora
    theme(0x6e655f, 0xc8bb9f, 0x9a9eb1, 0xf8da96, [0x1c, 0x31], 0x74), // Ossuary
    theme(0x436648, 0x76995a, 0xc26994, 0xffce70, [0x45, 0x35], 0x49), // Orchid
    theme(0x456e61, 0x899455, 0x2f5748, 0xffdc64, [0x34, 0x44], 0x4b), // Serpent
    theme(0x684e35, 0xe0a15a, 0x476b6f, 0x8ce4e5, [0x30, 0x32], 0x52), // Rain Drum
    theme(0x725875, 0xc67479, 0xe19d82, 0xa2fff4, [0x6a, 0x56], 0x6b), // Coral
    theme(0x516875, 0x81543c, 0x50858c, 0x9becf0, [0x2c, 0x6a], 0x2e), // Tidewheel
    theme(0xb4b7ae, 0x9b554b, 0x586b75, 0xffefa9, [0x39, 0x2c], 0x6b), // Lighthouse
    theme(0x373343, 0x615669, 0xbd4a37, 0xff9233, [0x55, 0x2f], 0x70), // Basalt Organ
    theme(0x674444, 0x373344, 0xbc6647, 0xff972b, [0x67, 0x55], 0x6e), // Crucible
    theme(0x322e43, 0x75546a, 0xb58b67, 0xffb35f, [0x50, 0x55], 0x76), // Orrery
];

fn shade(b: Block, by: i16) -> Block {
    let mut out = b;
    for n in &mut out[..3] {
        *n = (i16::from(*n) + by).clamp(0, 255) as u8;
    }
    out
}

struct Builder<'a> {
    zone: &'a mut Zone,
    x: i32,
    y: i32,
    floor: i32,
    t: Theme,
}

impl Builder<'_> {
    fn put(&mut self, x: i32, y: i32, z: i32, b: Block) {
        let c = self.zone.column_mut(self.x + x, self.y + y);
        c.set_raw(self.floor + z - c.height, b);
    }

    fn slab(&mut self, from: [i32; 3], to: [i32; 3], b: Block) {
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                for z in from[2]..=to[2] {
                    self.put(x, y, z, b);
                }
            }
        }
    }

    /// A connected voxel timber, rib, or cable between two points.
    fn beam(&mut self, a: [i32; 3], b: [i32; 3], width: i32, color: Block) {
        let d: [i32; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let n = d.into_iter().map(i32::abs).max().unwrap().max(1);
        for step in 0..=n {
            let [x, y, z] = std::array::from_fn(|i| a[i] + (d[i] as f32 * step as f32 / n as f32).round() as i32);
            self.slab(
                [x - width, y - width, z - width],
                [x + width, y + width, z + width],
                color,
            );
        }
    }

    fn disc(&mut self, x: i32, y: i32, z: i32, rx: i32, ry: i32, b: Block) {
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                if dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry {
                    self.put(x + dx, y + dy, z, b);
                }
            }
        }
    }

    /// Angled rings around a centre; the two basis vectors set the plane.
    fn hoop(&mut self, p: [i32; 3], u: [i32; 3], v: [i32; 3], color: Block) {
        let point = |k| {
            let a = std::f32::consts::TAU * k as f32 / 64.0;
            std::array::from_fn(|i| p[i] + (u[i] as f32 * a.cos() + v[i] as f32 * a.sin()).round() as i32)
        };
        for k in 0..64 {
            self.beam(point(k), point(k + 1), 0, color);
        }
    }

    /// Cut into high terrain or build a solid plinth over low terrain/ocean floor.
    fn grade(&mut self, x: i32, y: i32, top: i32, cap: Block) {
        let c = self.zone.column_mut(self.x + x, self.y + y);
        c.height = c.height.min(top);
        let count = (top - c.height + 1) as usize;
        c.blocks.resize(count, self.t.wall);
        c.blocks[count - 1] = cap;
        // Native columns can end in water or foliage. Replace the layers under the
        // paving with solid foundations, including on a shore.
        for layer in c.blocks.iter_mut().rev().skip(1).take(3) {
            *layer = self.t.wall;
        }
    }

    /// Actual envelope of the chamber (height, roofing, thickness), used along its
    /// entire length. Negative space leaves courts, aqueducts and galleries open.
    fn roof(&self, site: usize, room: usize, x: i32, y: i32, edge: i32, wall: bool) -> (i32, Option<Block>, i32) {
        let t = self.t;
        let ax = x.abs();
        let ay = y.abs();
        let side = edge - ax;
        let end = 10 - ay;
        let vault = (1. - (x as f32 / edge as f32).powi(2)).max(0.).sqrt();
        let dome = (1. - (x as f32 / edge as f32).powi(2) - (y as f32 / 11.).powi(2))
            .max(0.)
            .sqrt();
        let rib = (y + 10) % 5 == 0;
        let crown = room as i32 % 2;
        let (z, cover, b, depth) = match site {
            // Bark vaults taper into dense canopies with round breaks in the foliage.
            0 => (
                7 + (vault * (8. + 2. * crown as f32)).round() as i32 - end.min(2) / 2,
                wall || (x + 2 * y).rem_euclid(11) > 2 || rib,
                if rib {
                    t.wall
                } else {
                    shade(t.accent, ((x + y).rem_euclid(6) * 3) as i16)
                },
                2,
            ),
            // Sawtooth monitor roofs; each return face is a tall open clerestory.
            1 => (
                9 + (y + 10).rem_euclid(7) + crown,
                true,
                if (y + 10) % 7 == 0 { t.trim } else { t.accent },
                1,
            ),
            // Glazed barrel vault: open panes between closely spaced muntins.
            2 => (
                7 + (vault * 10.).round() as i32,
                wall || rib || ax % 5 == 0 || (ax > 8 && ay < 3),
                if rib || ax % 5 == 0 { t.trim } else { t.accent },
                1,
            ),
            // Sun courts and raised water channels have no central canopy.
            3 => (8 + crown, wall || side < 3 || end < 2, t.trim, 2),
            4 => (
                9 + (y + 10).rem_euclid(5) / 3,
                side <= 3 || end == 0,
                if side == 1 { t.accent } else { t.trim },
                2,
            ),
            // Stepped, solid earthen benches slope to the flat mastaba crest.
            5 => (
                8 + 2 * (side.min(end + 2) / 2),
                true,
                if side.min(end + 2) % 4 < 2 { t.wall } else { t.trim },
                2,
            ),
            // Crystalline asymmetric peaks and slit windows punctuate the snow nave.
            6 => (
                8 + side.min(end + 5) + (room as i32 % 2) * 2,
                true,
                if rib { t.trim } else { t.accent },
                2,
            ),
            // Open astronomical deck under luminous polar ribbons.
            7 => (8 + ay / 5, side <= 1 || end == 0, t.trim, 1),
            // The ribs themselves form the vault: open sky between paired bones.
            8 => (
                7 + (vault * 9.).round() as i32,
                rib || ax <= 1 || side < 1,
                if ax <= 1 { t.wall } else { t.trim },
                2,
            ),
            // The orchid gardens have overhead vines on a diagonal open pergola.
            9 => (
                8 + end.min(side) / 3,
                wall || (x + y).rem_euclid(7) == 0 || (x - y).rem_euclid(7) == 0,
                t.trim,
                1,
            ),
            // Jade scales on the serpent's sinuous back.
            10 => {
                let spine = ((y as f32 * 0.20).sin() * 3.) as i32;
                (
                    8 + (edge - (x - spine).abs()).max(0) / 2,
                    true,
                    if (x + y).rem_euclid(7) < 2 { t.trim } else { t.accent },
                    2,
                )
            }
            // The individual chambers read as drums with skins and a laced rim.
            11 => (
                9 + 3 * crown,
                true,
                if side < 2 || end < 2 { t.accent } else { t.trim },
                1,
            ),
            // A low reef encloses a succession of open coral gardens.
            12 => (6 + (x + 2 * y).rem_euclid(5), side == 0 || end == 0, t.trim, 1),
            // Narrow plank bridges span the lock; open stretches alternate with covered decks.
            13 => (
                8 + crown,
                side <= 2 || ay >= 8 || room % 2 == 1 && ay < 3,
                if rib { t.wall } else { t.trim },
                1,
            ),
            // Four linked lantern towers, with concentric stepped gallery roofs.
            14 => (
                9 + 3 * crown + side.min(end) / 3,
                true,
                if side.min(end) < 2 { t.trim } else { t.wall },
                2,
            ),
            // Basalt colonnades of different heights step down to an open nave.
            15 => (
                8 + (3 * (x.div_euclid(3) + y.div_euclid(3)).rem_euclid(4)),
                side < 5 || end < 2,
                if (x + y).rem_euclid(3) == 0 { t.trim } else { t.wall },
                3,
            ),
            // Volcanic amphitheatres with raised, inward-facing dark banks.
            16 => (8 + 2 * (5 - side.min(end)).max(0) / 2, side < 4 || end < 2, t.accent, 2),
            // An observatory dome split by an open slot for its telescope.
            17 => (
                8 + (dome * (9. + 3. * crown as f32)).round() as i32,
                wall || ax > 1 || ay > 6,
                if ax == 2 || rib { t.accent } else { t.trim },
                2,
            ),
            _ => unreachable!(),
        };
        (z, cover.then_some(b), depth)
    }

    fn chamber(&mut self, room: usize, site: usize) {
        let t = self.t;
        let y0 = room as i32 * 20 - 30;
        let cx = room_x(site, room);
        let last = room == ROOMS - 1;
        let widths = [
            [14, 12, 16, 18],
            [13, 17, 12, 17],
            [12, 16, 13, 17],
            [14, 18, 12, 18],
            [15, 12, 17, 16],
            [13, 16, 15, 19],
            [12, 15, 13, 18],
            [13, 17, 12, 16],
            [14, 12, 16, 18],
            [13, 16, 12, 17],
            [15, 13, 17, 15],
            [15, 12, 14, 18],
            [13, 16, 14, 17],
            [14, 13, 15, 16],
            [13, 16, 11, 15],
            [14, 16, 13, 17],
            [15, 12, 16, 18],
            [13, 16, 12, 18],
        ];
        let radius = widths[site][room].min(22 - cx.abs());
        for dy in -10i32..=10 {
            for dx in -radius..=radius {
                let inset = match site {
                    // Round bays, fluted nave, square furnace sheds and sloped bastions.
                    0 | 6 | 9 | 11 | 12 | 14 | 17 => (dy.abs() - 3).max(0),
                    3 | 5 | 10 | 15 | 16 => (dy.abs() - 6).max(0),
                    2 | 8 => (dy.abs() - 7).max(0) * 2,
                    _ => 0,
                };
                let edge = (radius - inset).max(9);
                if dx.abs() > edge {
                    continue;
                }
                let (x, y) = (cx + dx, y0 + dy);
                let door = if dy == -10 {
                    Some(door_x(site, room))
                } else if dy == 10 && !last {
                    Some(door_x(site, room + 1))
                } else {
                    None
                };
                let wall = dx.abs() == edge || dy.abs() == 10;
                let pave = if (dx.abs() == 6 && dy.abs() < 7) || dy % 6 == 0 && dx.abs() > 8 {
                    t.trim
                } else {
                    shade(
                        t.wall,
                        if (x.div_euclid(3) + y.div_euclid(3)) % 2 == 0 {
                            11
                        } else {
                            18
                        },
                    )
                };
                self.put(x, y, 0, pave);
                let (mut roof, panel, thickness) = self.roof(site, room, dx, dy, edge, wall);
                let opening = door.is_some_and(|d| (x - d).abs() <= 3);
                if opening {
                    roof = roof.max(6 + thickness);
                }
                if wall {
                    for z in 1..roof {
                        if opening && z <= 6 {
                            continue;
                        }
                        // Glazed slits/louvres provide daylight above the combat floor.
                        let airy = matches!(site, 2 | 3 | 4 | 7 | 8 | 9 | 12 | 13 | 16);
                        if dx.abs() == edge
                            && dy.abs() != 10
                            && if airy {
                                z >= 2 && z < roof - 1 && (dy + 10) % 5 != 0
                            } else {
                                (4..=6).contains(&z) && dy.abs() % 6 >= 2
                            }
                        {
                            continue;
                        }
                        let block = if z == 3 && dy.abs() % 5 == 0 {
                            t.light
                        } else if z == 2 || z == roof - 1 || dy % 5 == 0 {
                            t.trim
                        } else {
                            shade(
                                t.wall,
                                if (z / 2 + (x + y).div_euclid(4)) % 2 == 0 {
                                    0
                                } else {
                                    -7
                                },
                            )
                        };
                        self.put(x, y, z, block);
                    }
                }
                if let Some(material) = panel {
                    for k in 0..thickness {
                        self.put(x, y, roof - k, material);
                    }
                }
                if (dx.abs() == edge - 1 && dy.abs() == 6) || (dy == -9 && (dx.abs() == edge - 2)) {
                    self.slab([x, y, 1], [x, y, roof - 1], t.trim);
                    self.put(x, y, 4, t.light);
                }
            }
        }
    }
}

fn room_x(site: usize, room: usize) -> i32 {
    [[0, -4, 5, 0], [0, 6, -4, 2], [0, -5, -2, 4]][site % 3][room]
}

fn door_x(site: usize, room: usize) -> i32 {
    if room == 0 {
        0
    } else {
        (room_x(site, room - 1) + room_x(site, room)) / 2 + if room % 2 == 1 { -3 } else { 3 }
    }
}

// Each site has its own skyline visible from the approach or a glider. These are
// solid voxel structures with the same collision, lighting and map geometry as the walls.
impl Builder<'_> {
    /// Bay-scale structural features repeat the motif down the route. Vary the
    /// span, side or height from bay to bay so the boss chamber has its own outline.
    fn bay(&mut self, site: usize, room: usize) {
        let t = self.t;
        let n = room as i32;
        let x = room_x(site, room);
        let y = n * 20 - 30;
        let side = if room % 2 == 0 { -1 } else { 1 };
        // The first bay already carries the site's large landmark.
        if room == 0 {
            if matches!(site, 3 | 4 | 7 | 8 | 9 | 12 | 13 | 15 | 16) {
                for s in [-1, 1] {
                    for d in [-1, 1] {
                        self.beam([x + s * 9, y + d * 4, 0], [x + s * 7, y + d * 4, 12], 1, t.trim);
                    }
                    self.beam([x - 7, y + s * 4, 12], [x + 7, y + s * 4, 12], 1, t.wall);
                }
            }
            return;
        }
        match site {
            0 => {
                // Living buttresses and fully foliated crowns over each hollow trunk.
                for sy in [-1, 1] {
                    let sx = side * sy;
                    let xx = x + sx * 10;
                    let yy = y + sy * 4;
                    self.beam([x + sx * 14, yy - 2, 0], [xx, yy, 11], 1, t.wall);
                    self.beam([xx, yy, 11], [xx - sx * 5, yy + 2, 18 + n], 1, t.wall);
                    for (u, v, h) in [(0, 0, 0), (-3, 1, 1), (2, 2, -1)] {
                        for dz in -2i32..=2 {
                            self.disc(
                                xx - sx * 5 + u,
                                yy + 2 + v,
                                18 + n + h + dz,
                                6 - dz.abs(),
                                4 - dz.abs(),
                                shade(t.accent, 7 * u as i16),
                            );
                        }
                    }
                }
            }
            1 => {
                // Kiln stacks, iron crown bands and a long brick engine shed.
                let xx = x + side * 10;
                let z = 17 + n * 2;
                self.slab([xx - 2, y - 2, 1], [xx + 2, y + 2, z], t.wall);
                for h in [6, 13, z - 1] {
                    self.slab([xx - 3, y - 3, h], [xx + 3, y + 3, h], t.trim);
                }
                self.slab([xx - 1, y - 1, z + 1], [xx + 1, y + 1, z + 1], t.light);
                self.beam([xx, y, 13], [x - side * 7, y, 13], 1, t.trim);
            }
            2 => {
                // Slender glazed cupolas over lattice cross-vaults.
                for dy in [-6, 0, 6] {
                    let arch = |k: i32| {
                        let a = std::f32::consts::PI * k as f32 / 24.;
                        [
                            x + (12. * a.cos()).round() as i32,
                            y + dy,
                            8 + (9. * a.sin()).round() as i32,
                        ]
                    };
                    for k in 0..24 {
                        self.beam(arch(k), arch(k + 1), 0, t.trim);
                    }
                }
                if room != 2 {
                    self.hoop([x, y, 17], [5, 0, 0], [0, 0, 5], t.accent);
                }
            }
            3 => {
                // Receding solar stelae and a stepped altar on the open court's flank.
                let xx = x + side * 11;
                for dz in 0..4 {
                    self.slab(
                        [xx - 4 + dz, y - 4 + dz, dz + 1],
                        [xx + 4 - dz, y + 4 - dz, dz + 1],
                        t.trim,
                    );
                }
                self.slab([xx - 1, y - 1, 5], [xx + 1, y + 1, 12 + n * 2], t.wall);
                self.put(xx, y, 13 + n * 2, t.light);
                self.hoop([xx, y, 11 + n * 2], [3, 0, 0], [0, 0, 3], t.trim);
            }
            4 => {
                // A high open arcade carries a blue water channel above the side pool.
                let xx = x + side * 9;
                for dy in -8i32..=8 {
                    let h = 8 - ((dy + 8) % 8 - 4).abs();
                    self.slab([xx - 1, y + dy, h], [xx + 1, y + dy, 10], t.wall);
                    self.put(xx, y + dy, 11, t.accent);
                }
                self.slab([xx - 2, y - 5, 0], [xx + 2, y + 4, 0], t.accent);
                self.beam([xx, y - 7, 10], [xx, y - 7, 2], 0, t.light);
            }
            5 => {
                // A smaller stepped burial pavilion crowns each successive terrace.
                for dz in 0..4 {
                    let r = 5 - dz;
                    self.slab(
                        [x - r, y - r, 17 + dz * 2],
                        [x + r, y + r, 18 + dz * 2],
                        if dz % 2 == 0 { t.wall } else { t.trim },
                    );
                }
            }
            6 => {
                // Jagged spires stagger along the ice nave's side aisles.
                for sy in [-1, 1] {
                    let xx = x + side * sy * 9;
                    let yy = y + sy * 4;
                    for z in 0..15 + n {
                        let r = (4 - z / 4).max(1);
                        self.disc(xx, yy, 6 + z, r, r, if z >= 12 + n { t.light } else { t.trim });
                    }
                }
            }
            7 => {
                // A canopy of aurora ribbons drifts between tall opposing watch posts.
                for sx in [-1, 1] {
                    self.beam([x + sx * 10, y, 1], [x + sx * 10, y, 13 + n * 2], 1, t.wall);
                }
                for dx in -10..=10 {
                    let z = 13 + n * 2 + (2. * (dx as f32 * 0.32 + n as f32).sin()) as i32;
                    for j in 0..3 {
                        self.put(x + dx, y + j, z + j, if j == 2 { t.light } else { t.accent });
                    }
                }
            }
            8 => {
                // Split ribs bend outward near the base, then join an ivory spine.
                for dy in [-6, 1, 7] {
                    for sx in [-1, 1] {
                        self.beam([x + sx * 13, y + dy, 1], [x + sx * 10, y + dy, 10], 1, t.trim);
                        self.beam([x + sx * 10, y + dy, 10], [x + sx * 2, y + dy + 2, 16 + n], 1, t.trim);
                    }
                }
                self.beam([x, y - 9, 16 + n], [x, y + 9, 16 + n], 1, t.trim);
            }
            9 => {
                // Multiple flowering trellises punctuate the open garden.
                for sx in [-1, 1] {
                    let xx = x + sx * 8;
                    let yy = y + sx * 4;
                    self.beam([xx, yy, 1], [xx, yy, 12 + n], 0, t.trim);
                    for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
                        self.disc(xx + dx, yy + dy, 12 + n, 2, 2, t.accent);
                    }
                    self.put(xx, yy, 13 + n, t.light);
                }
            }
            10 => {
                // Dorsal scales follow a sinuous ridge from neck to tail.
                for dy in (-8..=8).step_by(4) {
                    let xx = x + ((dy as f32 * 0.2).sin() * 3.) as i32;
                    for dz in 0..5 {
                        self.slab(
                            [xx, y + dy - 2 + dz / 2, 13 + dz],
                            [xx + 1, y + dy + 2 - dz / 2, 13 + dz],
                            t.trim,
                        );
                    }
                }
            }
            11 => {
                // Massive hide drums stand in a different formation in every court.
                let xx = x + side * 7;
                let rad = 3 + n % 2;
                for z in 10..18 + n {
                    self.disc(xx, y, z, rad, rad, if z % 4 == 0 { t.trim } else { t.accent });
                }
                self.disc(xx, y, 18 + n, rad, rad, t.trim);
                for sx in [-1, 1] {
                    self.beam([xx + sx * (rad + 1), y, 8], [xx + sx * rad, y, 14], 0, t.wall);
                }
            }
            12 => {
                // Continuous reef wall of branching coral fans.
                for sx in [-1, 1] {
                    let xx = x + sx * 10;
                    let yy = y + side * sx * 4;
                    self.beam([xx, yy, 1], [xx, yy, 12 + n], 1, t.trim);
                    for (u, h) in [(-4, 7), (4, 9), (-3, 12)] {
                        self.beam([xx, yy, h - 3], [xx + u, yy + 2, h + 1], 1, t.accent);
                        self.beam([xx + u, yy + 2, h + 1], [xx + u, yy + 2, h + 4], 0, t.light);
                    }
                }
            }
            13 => {
                // Timber gantries and hanging lock gates above the transverse bridges.
                for sx in [-1, 1] {
                    self.slab([x + sx * 10 - 1, y - 1, 1], [x + sx * 10 + 1, y + 1, 16], t.trim);
                }
                self.beam([x - 11, y, 15], [x + 11, y, 15], 1, t.trim);
                for xx in [-6, -3, 0, 3, 6] {
                    self.beam([x + xx, y, 12], [x + xx, y, 8], 0, t.wall);
                }
                self.slab([x - 7, y - 1, 12], [x + 7, y + 1, 13], t.accent);
            }
            14 => {
                // Successive banded lantern towers at different heights.
                let xx = x + side * 6;
                let height = [0, 11, 7, 14][room];
                for dz in 0..height {
                    let r = 4 - dz / 6;
                    self.disc(xx, y, 13 + dz, r, r, if dz / 3 % 2 == 0 { t.trim } else { t.wall });
                }
                self.disc(xx, y, 13 + height, 3, 3, t.light);
                self.disc(xx, y, 14 + height, 4, 4, t.accent);
            }
            15 => {
                // Pillars of different cross-sections make the whole nave an organ.
                for sx in [-1, 1] {
                    for dy in [-6, 0, 6] {
                        let xx = x + sx * 10;
                        let h = 10 + (n * 5 + dy + sx).rem_euclid(13);
                        for z in 0..h {
                            self.disc(xx, y + dy, z, 2, 2, t.trim);
                        }
                        self.disc(xx, y + dy, h, 1, 1, t.light);
                    }
                }
            }
            16 => {
                // Glowing braziers line the rim of each open volcanic arena.
                for sx in [-1, 1] {
                    let xx = x + sx * 10;
                    self.slab([xx - 1, y - 1, 1], [xx + 1, y + 1, 6], t.trim);
                    for dz in 0..4 {
                        self.disc(xx, y, 7 + dz, 2 + dz / 2, 2 + dz / 2, t.accent);
                    }
                    self.disc(xx, y, 11, 2, 2, t.light);
                    self.beam([xx, y, 12], [xx + side, y, 15 + n], 0, t.light);
                }
            }
            17 => {
                // A different alignment of copper orbital rings on every dome.
                let h = 18 + n % 2 * 3;
                self.hoop([x, y, h], [5, side * 2, 0], [0, 1, 5], t.accent);
                self.beam([x - 4, y - 2, h - 1], [x + 4, y + 2, h + 2], 0, t.light);
            }
            _ => unreachable!(),
        }
    }

    /// The grasslands expedition introduces each structure's visual theme at eye level,
    /// too. Keep all furniture against the side walls or well above the combat floor.
    fn furnish_grassland(&mut self, room: usize, site: usize) {
        if site >= 3 {
            return;
        }
        let t = self.t;
        let x = room_x(site, room);
        let y = room as i32 * 20 - 30;
        for side in [-1, 1] {
            let wall = x + side * 10;
            match site {
                0 => {
                    // Roots arch over the corridor; amber sap gathers among the roots.
                    self.beam([wall, y - 4, 1], [wall, y, 6], 1, t.wall);
                    self.beam([wall, y, 6], [x + side * 5, y + 3, 9], 1, t.trim);
                    self.beam([wall, y, 4], [x + side * 8, y + 5, 1], 0, t.trim);
                    self.disc(wall, y - 1, 4, 2, 2, t.accent);
                    self.put(wall - side, y - 2, 4, t.light);
                }
                1 => {
                    // Copper bells, progressively larger, on cast-iron brackets.
                    let h = 8;
                    let r = 2 + i32::from(room >= 2);
                    self.beam([wall + side * 2, y, h + 1], [wall - side * 2, y, h + 1], 0, t.accent);
                    self.beam([wall, y, h + 1], [wall, y, h - 1], 0, t.trim);
                    self.disc(wall, y, h - 2, 1, 1, t.trim);
                    self.hoop([wall, y, h - 3], [2, 0, 0], [0, 2, 0], t.trim);
                    self.hoop([wall, y, h - 4], [r, 0, 0], [0, r, 0], t.trim);
                    self.put(wall, y, h - 4, t.light);
                }
                _ => {
                    // Stock tables of flowering specimens under the glazed roof.
                    self.slab([wall - 1, y - 4, 1], [wall + 1, y + 4, 2], t.trim);
                    for dy in [-3, 0, 3] {
                        let h = 4 + (room as i32 + dy).rem_euclid(3);
                        self.beam([wall, y + dy, 3], [wall, y + dy, h], 0, t.accent);
                        for (a, b) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            self.put(wall + a, y + dy + b, h, t.light);
                        }
                        self.put(wall, y + dy, h + 1, t.trim);
                    }
                }
            }
        }
    }

    fn landmark(&mut self, site: usize) {
        let t = self.t;
        let y = -30;
        let h = 15;
        match site {
            0 => {
                // Two hollow pollards grow into one canopy above the entry hall.
                for s in [-1, 1] {
                    for z in 0..19 {
                        self.disc(s * 13, y + 3, z, (5 - z / 7).max(2), 3, t.wall);
                    }
                    for (dx, dy, dz) in [(0, 0, 3), (-4, 3, 5), (3, -3, 8), (4, 6, 2)] {
                        self.beam([s * 13, y + 3, 13], [s * (9 + dx), y + dy, 19 + dz], 1, t.trim);
                        for k in -2i32..=2 {
                            self.disc(
                                s * (9 + dx),
                                y + dy,
                                20 + dz + k,
                                7 - k.abs(),
                                5 - k.abs(),
                                shade(t.accent, dx as i16 * 2),
                            );
                        }
                    }
                    self.beam([s * 13, y - 1, 8], [s * 17, y - 9, 1], 1, t.trim);
                    self.disc(s * 14, y - 4, 5, 4, 2, t.light);
                }
            }
            1 => {
                // A bronze casting bell hangs between two furnace flues.
                for s in [-1, 1] {
                    self.slab([s * 9 - 1, y - 2, 11], [s * 9 + 1, y + 2, 27], t.accent);
                    self.slab([s * 9 - 2, y - 3, 25], [s * 9 + 2, y + 3, 26], t.trim);
                }
                self.slab([-10, y - 1, 23], [10, y + 1, 24], t.trim);
                self.beam([0, y, 24], [0, y, 20], 0, t.accent);
                for z in 15..=21 {
                    let r = if z == 15 { 6 } else { (6 - (z - 15)).max(2) };
                    self.hoop([0, y, z], [r, 0, 0], [0, r, 0], t.trim);
                }
                self.disc(0, y, 21, 2, 2, t.trim);
                self.disc(0, y, 14, 2, 2, t.light);
            }
            2 => {
                // A butterfly in coloured panes outlines the conservatory ridge.
                self.beam([0, y - 4, h], [0, y + 5, h + 3], 1, t.trim);
                for s in [-1, 1] {
                    for (dx, dy, dz, w) in [(8, 3, 5, 7), (6, -5, 2, 5)] {
                        let p = [s * dx, y + dy, h + dz];
                        self.hoop(p, [s * w, 1, 4], [0, 5, -1], t.trim);
                        for ray in [-3, 0, 3] {
                            self.beam(
                                [s, y, h + 1],
                                [s * (dx + w - 1), y + dy + ray, h + dz + 3],
                                0,
                                if ray == 0 { t.light } else { t.accent },
                            );
                        }
                    }
                }
            }
            3 => {
                // Raised dial, hour stones and triangular gnomon.
                self.disc(0, y, h - 1, 10, 8, t.wall);
                self.disc(0, y, h, 9, 7, t.trim);
                for k in 0..12 {
                    let a = k as f32 * std::f32::consts::TAU / 12.;
                    self.put(
                        (a.cos() * 8.).round() as i32,
                        y + (a.sin() * 6.).round() as i32,
                        h + 1,
                        t.light,
                    );
                }
                for dx in 0..8 {
                    self.slab([dx - 4, y, h + 1], [dx - 4, y, h + 8 - dx], t.accent);
                }
            }
            4 => {
                // Twin arched aqueducts empty into raised cobalt basins.
                for s in [-1, 1] {
                    for yy in -8..=8 {
                        let arch = (yy + 8) % 8;
                        self.slab(
                            [s * 8 - 1, y + yy, h + 2 + (arch.min(8 - arch))],
                            [s * 8 + 1, y + yy, h + 7],
                            t.wall,
                        );
                        self.put(s * 8, y + yy, h + 8, t.accent);
                        for edge in [-1, 1] {
                            self.put(s * 8 + edge, y + yy, h + 8, t.trim);
                        }
                    }
                    self.beam([s * 8, y - 9, h + 7], [s * 8, y - 9, 7], 0, t.light);
                    self.disc(s * 8, y - 10, 7, 3, 2, t.trim);
                }
            }
            5 => {
                // Terraced mastaba supporting a long-eared jackal head.
                for z in h - 3..=h + 2 {
                    let w = 12 - (z - h + 3);
                    self.slab([-w, y - w / 2, z], [w, y + w / 2, z], t.wall);
                }
                self.slab([-4, y - 3, h + 3], [4, y + 3, h + 8], t.accent);
                self.slab([-2, y - 8, h + 3], [2, y - 3, h + 6], t.accent);
                for s in [-1, 1] {
                    self.put(s * 3, y - 4, h + 6, t.light);
                    self.beam([s * 3, y + 1, h + 8], [s * 5, y + 3, h + 15], 1, t.accent);
                }
            }
            6 => {
                // A cluster of faceted rime spires, tallest above the nave.
                for (x, dy, height) in [(0, 1, 15), (-7, -4, 10), (7, -3, 9), (-5, 6, 7), (6, 6, 12)] {
                    for z in 0..height {
                        let r = (3 - (z * 4 / height)).max(0);
                        self.disc(
                            x,
                            y + dy,
                            h + z,
                            r.max(1),
                            r.max(1),
                            if z == height - 1 {
                                t.light
                            } else if x < 0 {
                                t.trim
                            } else {
                                t.accent
                            },
                        );
                    }
                }
            }
            7 => {
                // Two beacon masts carry luminous curling ribbons.
                for s in [-1, 1] {
                    self.slab([s * 10 - 1, y, h - 3], [s * 10 + 1, y + 1, h + 7], t.trim);
                }
                for x in -11..=11 {
                    let wave = (x as f32 * 0.33).sin();
                    for k in 0..3 {
                        self.put(
                            x,
                            y + k,
                            h + 7 + (wave * 3.).round() as i32 + k,
                            if k == 2 { t.light } else { t.accent },
                        );
                    }
                }
            }
            8 => {
                // Repeating mammoth ribs and a pair of sweeping ivory tusks.
                for dy in [-7, -2, 3, 8] {
                    for s in [-1, 1] {
                        self.beam([s * 10, y + dy, h - 4], [s * 8, y + dy, h + 3], 1, t.trim);
                        self.beam([s * 8, y + dy, h + 3], [s * 3, y + dy + 1, h + 7], 1, t.trim);
                    }
                }
                for s in [-1, 1] {
                    self.beam([s * 5, y - 9, h], [s * 7, y - 14, h + 3], 1, t.trim);
                    self.beam([s * 7, y - 14, h + 3], [s * 6, y - 16, h + 7], 0, t.light);
                }
            }
            9 => {
                // Five orchid petals around a gold pollen cup.
                self.beam([0, y, h - 3], [0, y, h + 3], 1, t.trim);
                for k in 0..5 {
                    let a = std::f32::consts::TAU * k as f32 / 5.;
                    for r in 1..8 {
                        let x = (a.cos() * r as f32).round() as i32;
                        let yy = (a.sin() * r as f32).round() as i32;
                        let w = if r > 5 { 8 - r } else { r.min(3) };
                        self.disc(x, y + yy, h + 2 + r / 2, w, w, t.accent);
                    }
                }
                self.disc(0, y, h + 6, 2, 2, t.light);
            }
            10 => {
                // Coiled stone serpent with a raised head and paired fangs.
                for z in 0..4 {
                    self.hoop([0, y, h + z], [10 - z, 0, 0], [0, 6 - z, 0], t.accent);
                }
                self.beam([5, y + 2, h + 3], [4, y - 3, h + 8], 1, t.trim);
                self.slab([1, y - 7, h + 7], [6, y - 2, h + 10], t.accent);
                for x in [1, 6] {
                    self.put(x, y - 6, h + 9, t.light);
                    self.put(x, y - 7, h + 6, t.trim);
                }
            }
            11 => {
                // Hide drums on tripods, with copper lacing around their rims.
                for (x, dy, r) in [(-6, -3, 4), (5, -2, 3), (0, 6, 5)] {
                    for s in [-1, 1] {
                        self.beam([x + s * (r + 1), y + dy, h - 2], [x + s * 2, y + dy, h + 3], 0, t.wall);
                    }
                    for z in 1..5 {
                        self.disc(x, y + dy, h + z, r, r, if z % 3 == 0 { t.trim } else { t.accent });
                    }
                    self.disc(x, y + dy, h + 5, r, r, t.trim);
                }
            }
            12 => {
                // Staghorn coral in multiple branching fans.
                for (x, dy, height) in [(-7, 0, 8), (0, 4, 12), (6, -4, 9)] {
                    self.beam([x, y + dy, h - 3], [x, y + dy, h + height], 1, t.trim);
                    for s in [-1, 1] {
                        self.beam(
                            [x, y + dy, h + height - 5],
                            [x + s * 4, y + dy, h + height - 2],
                            1,
                            t.accent,
                        );
                        self.beam(
                            [x + s * 4, y + dy, h + height - 2],
                            [x + s * 5, y + dy + 1, h + height + 2],
                            0,
                            t.light,
                        );
                    }
                }
            }
            13 => {
                // Flanked tidal wheel, eight spokes and paddle blades.
                let z = h + 5;
                self.hoop([0, y, z], [8, 0, 0], [0, 0, 8], t.trim);
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.;
                    let (x, zz) = ((a.cos() * 8.).round() as i32, (a.sin() * 8.).round() as i32 + z);
                    self.beam([0, y, z], [x, y, zz], 0, t.trim);
                    self.slab([x - 1, y - 2, zz], [x + 1, y + 2, zz], t.accent);
                }
                self.beam([0, y - 4, z], [0, y + 4, z], 1, t.wall);
                for d in [-4, 4] {
                    self.beam([-4, y + d, h - 2], [0, y + d, z], 1, t.wall);
                }
            }
            14 => {
                // Banded octagonal lighthouse and open lantern gallery.
                for z in 0..15 {
                    let r = 6 - z / 5;
                    self.disc(0, y, h - 2 + z, r, r, if (z / 3) % 2 == 0 { t.wall } else { t.trim });
                }
                self.disc(0, y, h + 13, 6, 6, t.accent);
                for x in [-3, 3] {
                    for dy in [-3, 3] {
                        self.slab([x, y + dy, h + 14], [x, y + dy, h + 18], t.accent);
                    }
                }
                self.disc(0, y, h + 16, 2, 2, t.light);
                for z in 0..5 {
                    self.disc(0, y, h + 19 + z, 5 - z, 5 - z, t.trim);
                }
            }
            15 => {
                // Hexagonal volcanic organ pipes, rising towards a glowing keystone.
                for x in -3i32..=3 {
                    let height = 11 - x.abs() * 2;
                    for z in 0..height {
                        self.disc(x * 3, y + x.abs(), h + z, 2, 2, t.trim);
                    }
                    self.disc(x * 3, y + x.abs(), h + height, 1, 1, t.light);
                }
            }
            16 => {
                // A broad iron crucible with a glowing molten surface and two lugs.
                for z in 0..8 {
                    self.disc(0, y, h + z, 4 + z / 2, 4 + z / 2, t.accent);
                }
                self.disc(0, y, h + 8, 8, 8, t.trim);
                self.disc(0, y, h + 8, 6, 6, t.light);
                for s in [-1, 1] {
                    self.hoop([s * 8, y, h + 5], [3, 0, 0], [0, 0, 3], t.trim);
                }
            }
            17 => {
                // Three intersecting orbital rings around a suspended incandescent core.
                self.beam([0, y, h - 1], [0, y, h + 6], 1, t.trim);
                let p = [0, y, h + 7];
                self.hoop(p, [9, 0, 0], [0, 5, 4], t.accent);
                self.hoop(p, [0, 8, 0], [5, 0, 7], t.trim);
                self.hoop(p, [7, 3, 0], [-1, 0, 8], t.accent);
                for z in -2i32..=2 {
                    self.disc(0, y, h + 7 + z, 3 - z.abs(), 3 - z.abs(), t.light);
                }
            }
            _ => unreachable!(),
        }
    }
}

/// The exposed terrain surface, ignoring tree canopy, air and water. At sea a
/// swimming player can step out onto the first course of the landing.
fn surface(zone: &Zone, x: i32, y: i32) -> i32 {
    let col = zone.column(x, y);
    let last = col.blocks.iter().rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8));
    (col.height + last.map_or(-1, |i| i as i32)).max(0)
}

/// Blend the plinth into the existing hillside. Move each native column together
/// with its soil, canopy and decorations; the apron retains its biome surface.
fn terrace(zone: &mut Zone, cx: i32, cy: i32, floor: i32, chapter: usize) {
    const WIDTH: i32 = 36;
    let earth: Block = [
        [128, 98, 65, 6],
        [172, 126, 75, 6],
        [132, 144, 160, 6],
        [106, 80, 56, 6],
        [153, 132, 95, 6],
        [87, 66, 72, 6],
    ][chapter];
    let mut shifts = vec![0i32; 256 * 256];
    for x in -(23 + WIDTH)..=23 + WIDTH {
        for y in -(43 + WIDTH)..=43 + WIDTH {
            let distance = (((x.abs() - 23).max(0).pow(2) + (y.abs() - 43).max(0).pow(2)) as f32).sqrt();
            if distance == 0.0 || distance >= WIDTH as f32 {
                continue;
            }
            let bx = cx + x;
            let by = cy + y;
            let top = surface(zone, bx, by);
            let t = distance / WIDTH as f32;
            let mut influence = 1.0 - t * t * (3.0 - 2.0 * t);
            // The central arrival lane connects to untouched terrain at y=-62.
            // Taper the flanks into it as well as into the rest of the mountainside.
            if y < -43 {
                let lane = ((-43 - y) as f32 / 19.0).min(1.0);
                let lateral = ((14 - x.abs()) as f32 / 9.0).clamp(0.0, 1.0);
                influence *= 1.0 - lane * lateral;
            }
            let delta = ((floor - top) as f32 * influence).round() as i32;
            if delta == 0 || top == 0 && (floor - top).abs() <= 2 {
                continue;
            }
            let col = zone.column_mut(bx, by);
            // The Alpha represents everything beneath a column by uniform grey stone.
            // Supply an actual soil profile where the lowering cuts through the slope.
            let depth = (col.height - (top - 6)).clamp(0, 7);
            if depth > 0 {
                col.resize(col.blocks.len() as i32 + depth, depth);
                col.blocks[..depth as usize].fill(earth);
            }
            col.height += delta;
            col.f14 += delta;
            shifts[((bx & 255) + (by & 255) * 256) as usize] = delta;
        }
    }
    let lift = |x: i64, y: i64| {
        let col = (((x >> 16) & 255) + ((y >> 16) & 255) * 256) as usize;
        i64::from(shifts[col]) << 16
    };
    for s in &mut zone.spawns {
        s.z += lift(s.x, s.y);
    }
    for s in &mut zone.statics {
        s.z += lift(s.x, s.y);
    }
    for it in &mut zone.items {
        it.z += lift(it.x, it.y);
    }
    for p in &mut zone.props {
        p.z += lift(p.x, p.y);
    }
}

fn inside(x: i64, y: i64, cx: i32, cy: i32) -> bool {
    let (x, y) = ((x >> 16) as i32 - cx, (y >> 16) as i32 - cy);
    x.abs() <= 23 && (-43..=43).contains(&y) || x.abs() <= 5 && (-61..-43).contains(&y)
}

pub(crate) fn install(world: &mut World, zone: &mut Zone) {
    let Some((chapter, slot)) = dungeon_at(world.seeds.seed(), zone.x, zone.y) else {
        return;
    };
    let dungeon = CHAPTERS[chapter].dungeons[slot];
    let site = chapter * 3 + slot;
    let t = THEMES[site];
    let [cx, cy] = dungeon.center();
    let mut approach = [-4, -2, 0, 2, 4].map(|dx| surface(zone, cx + dx, cy - 62));
    approach.sort_unstable();
    let lead = surface(zone, cx, cy - 62);
    let floor = approach[2].clamp(lead - 15, lead + 15).max(1);
    terrace(zone, cx, cy, floor, chapter);

    // Keep native spawns and statics in their original slots (AI links and native
    // zone saves refer to those slots), moving any displaced by the masonry onto
    // neighbouring ground. Move loot out of the excavation as well.
    let mut spawns = std::mem::take(&mut zone.spawns);
    let mut statics = std::mem::take(&mut zone.statics);
    let mut items = std::mem::take(&mut zone.items);
    let relocate = |x: &mut i64, y: i64, z: &mut i64| {
        if inside(*x, y, cx, cy) {
            let bx = if (*x >> 16) < cx as i64 { cx - 27 } else { cx + 27 };
            *x = ((bx as i64) << 16) + 32768;
            *z = i64::from(surface(zone, bx, (y >> 16) as i32) + 1) << 16;
        }
    };
    for s in &mut spawns {
        relocate(&mut s.x, s.y, &mut s.z);
    }
    for s in &mut statics {
        relocate(&mut s.x, s.y, &mut s.z);
    }
    for s in &mut items {
        relocate(&mut s.x, s.y, &mut s.z);
    }
    zone.spawns = spawns;
    zone.statics = statics;
    zone.items = items;
    zone.props.retain(|p| !inside(p.x, p.y, cx, cy));

    let mut build = Builder {
        zone,
        x: cx,
        y: cy,
        floor,
        t,
    };
    for x in -23i32..=23 {
        for y in -43i32..=43 {
            // The native meadow, snow or beach surrounds the individual buildings.
            // Only actual rooms and the entrance walk carry dressed paving.
            let old_surface = surface(build.zone, cx + x, cy + y);
            let native = build.zone.block(cx + x, cy + y, old_surface);
            let cap = if y < -39 && x.abs() <= 5 {
                t.trim
            } else if matches!(native[3] & 31, 0 | 2) {
                [166, 152, 116, 1]
            } else {
                native
            };
            build.grade(x, y, floor, cap);
        }
    }
    // Fit the last approach course to the untouched surface at y=-62. A very
    // uneven cliff still has a guaranteed walkable lane down the middle.
    for y in -61..-43 {
        let top = (lead + ((floor - lead) as f32 * (y + 62) as f32 / 19.).round() as i32).max(0);
        for x in -5i32..=5 {
            build.grade(x, y, top, if x.abs() == 5 { t.trim } else { t.wall });
        }
    }
    for room in 0..ROOMS {
        build.chamber(room, site);
        build.bay(site, room);
        build.furnish_grassland(room, site);
    }
    build.landmark(site);

    let rng = world.rng;
    world.rng.seed((0x6b72_0000 + site) as u32);
    for n in 0..=SENTRY_COUNT {
        let room = n / 2;
        let boss = n == SENTRY_COUNT;
        let dx = room_x(site, room)
            + if boss {
                0
            } else if n % 2 == 0 {
                -5
            } else {
                5
            };
        let dy = room as i32 * 20 - 30 + if boss { 2 } else { 0 };
        let x = (i64::from(cx + dx) << 16) + 32768;
        let y = (i64::from(cy + dy) << 16) + 32768;
        let z = i64::from(floor + 1) << 16;
        let id = guard_id(chapter, slot, room, n % 2);
        let mut s = Spawn {
            x,
            y,
            z,
            entity_type: if boss { t.boss } else { t.guards[n % 2] },
            level: dungeon.level,
            // No native mission reroll flag. These actors keep the advertised level.
            f38: [0, NEVER_KILLED, 0, 0, id as u32, (id >> 32) as u32],
            ai: Some(if boss {
                SpawnAi::Combat
            } else {
                SpawnAi::Patrol {
                    path: vec![[x, y - (2 << 16), z], [x, y + (2 << 16), z]],
                }
            }),
            ..Spawn::NEW
        };
        if boss {
            s.appearance.flags |= 0x200;
            s.b10e8 = 1;
        }
        world.init_appearance(&mut s);
        world.init_creature(&mut s);
        // The native entity constructor doubles every axis of a boss. Fit its live
        // collision hull through the six-block door, retaining the species' proportions.
        let [w, d, h] = s.appearance.scale;
        let multiplier = if boss { 2.0 } else { 1.0 };
        let reduction = (3.6 / (w.max(d) * multiplier)).min(5.4 / (h * multiplier)).min(1.0);
        for axis in &mut s.appearance.scale {
            *axis *= reduction;
        }
        // Some species are naturally world bosses (several thousand base HP).
        // Room sentries and guardians instead use the same base-stat budget across
        // species, before the normal level curve and levelled equipment bonuses.
        s.f_f58 = if boss {
            430.0 + 15.0 * chapter as f32
        } else {
            85.0 + 5.0 * chapter as f32
        };
        let unarmed = s.equipment[6..=7].iter().all(|weapon| weapon.item_type != 3) && s.appearance.flags & 0x18 == 0;
        s.f_f60 = match (unarmed, boss) {
            (true, true) => 5.5,
            (true, false) => 3.5,
            (false, true) => 1.6,
            (false, false) => 1.0,
        };
        s.f_f64 = s.f_f64.min(if boss { 2.5 } else { 1.5 });
        s.f_f68 = s.f_f68.min(if boss { 2.5 } else { 1.5 });
        if boss {
            let reward = crate::dungeon::loot_item(&mut world.rng, dungeon.level, 2);
            s.inventory.add_item(reward, -1);
        }
        build.zone.spawns.push(s);
    }
    world.rng = rng;
}

// Preserve the ordinary Alpha spawn table exactly (in particular its count and the
// position of wandering NPCs). Store authored encounter state after the native
// static table. A legacy save simply has no checkpoint trailer. The site tag and
// fixed length ensure a short or unrelated trailer cannot unlock a room.
const TRAILER_MAGIC: &[u8; 8] = b"CWROOM01";
const TRAILER_LEN: usize = 8 + 2 + 7 * 8;
pub(crate) fn save_rooms(zone: &Zone, out: &mut Vec<u8>) {
    let Some(site) = zone.spawns.iter().find_map(|s| member(s.id()).map(|(site, _)| site)) else {
        return;
    };
    let mut words = [[0, NEVER_KILLED]; 7];
    for s in &zone.spawns {
        if let Some((_, n)) = member(s.id()) {
            words[n] = [s.f38[0], s.f38[1]];
        }
    }
    out.extend_from_slice(TRAILER_MAGIC);
    out.extend_from_slice(&(site as u16).to_le_bytes());
    for pair in words {
        for v in pair {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
}
pub(crate) fn load_rooms(zone: &mut Zone, blob: &[u8]) {
    let Some(start) = blob.len().checked_sub(TRAILER_LEN) else {
        return;
    };
    let t = &blob[start..];
    if &t[..8] != TRAILER_MAGIC {
        return;
    }
    let site = usize::from(u16::from_le_bytes([t[8], t[9]]));
    for s in &mut zone.spawns {
        if let Some((j, n)) = member(s.id())
            && j == site
        {
            let i = 10 + 8 * n;
            s.f38[0] = u32::from_le_bytes(t[i..i + 4].try_into().unwrap());
            s.f38[1] = u32::from_le_bytes(t[i + 4..i + 8].try_into().unwrap());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Static;

    #[test]
    fn legacy_zone_blob_and_partial_room_clear_survive_a_round_trip() {
        fn actor(id: i64) -> Spawn {
            let mut s = Spawn::NEW;
            s.f38 = [0, NEVER_KILLED, 0, 0, id as u32, (id >> 32) as u32];
            s
        }
        let mut old = Zone::new(10, 20);
        old.spawns = vec![actor(11), actor(12)];
        old.spawns[0].f38[..2].copy_from_slice(&[80, 2]);
        old.spawns[1].f38[..2].copy_from_slice(&[70, 3]);
        old.statics.push(Static { b30: 0, ..Static::NEW });
        let native_blob = old.save_blob();
        let mut zone = Zone::new(10, 20);
        zone.spawns.push(actor(11));
        zone.spawns.extend((0..7).map(|n| actor(guard_id(1, 2, n / 2, n % 2))));
        zone.gen_spawn_count = zone.spawns.len();
        zone.spawns.push(actor(12));
        zone.statics.push(Static::NEW);
        let pristine = zone.clone();
        let mut world = World::new(crate::campaign::SEED);
        world.apply_zone_blob(&mut zone, &native_blob);
        assert_eq!(zone.spawns[0].f38[..2], [80, 2]);
        assert_eq!(zone.spawns[8].f38[..2], [70, 3]);
        assert_eq!(zone.statics[0].b30, 0);
        assert_eq!(unlocked_room(&zone), 0);
        for s in &mut zone.spawns[1..5] {
            s.f38[..2].copy_from_slice(&[1_200_000, 0]);
        }
        assert_eq!(unlocked_room(&zone), 2);
        let blob = zone.save_blob();
        assert_eq!(&blob[..native_blob.len()], native_blob.as_slice());
        let mut loaded = pristine;
        // A changed wandering group size can invalidate native spawn state, but it
        // must never invalidate the authored encounter.
        loaded.spawns.push(actor(13));
        world.day = 6;
        world.apply_zone_blob(&mut loaded, &blob);
        assert_eq!(unlocked_room(&loaded), 2);
        assert_eq!(loaded.spawns[4].f38[1], 0);
        assert_eq!(loaded.spawns[0].f38[..2], [80, 2]);
        assert_eq!(loaded.statics[0].b30, 0);
        loaded.spawns[5..7].iter_mut().for_each(|s| s.f38[1] = 6);
        assert_eq!(unlocked_room(&loaded), 3);
        assert_eq!(boss_site(loaded.spawns[7].id()), Some((1, 2)));
    }
}
