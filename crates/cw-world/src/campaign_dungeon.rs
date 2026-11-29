//! The campaign’s hand-built checkpoint dungeons. Coordinates in the builder are in
//! blocks relative to the atlas pin and the local ground floor. South is the public entrance.
use crate::World;
use crate::campaign::{chapters, dungeon_at};
use crate::surface::Block;
use crate::zone::{Spawn, SpawnAi, Zone};

mod grass_variants;
mod jungle_ocean;
mod lavalands;
mod sand_ice;
mod gate;
pub use gate::{SiteGeometry, set_boss_gate, visit_room, discovered_at};

const GROUP: i64 = 0x4357_4400_0000_0000;
const EXTRA_GUARDS: i64 = GROUP + 0x1000;
const PACK_GUARDS: i64 = GROUP + 0x4000;
const NEVER_KILLED: u32 = u32::MAX;

/// Larger battlefields include inner wards, courtyards, broad platforms and the
/// main deck. Slot-specific combat counts remain stable across a site's variants.
const LARGE_ROOMS: [&[usize]; 18] = [
    &[],
    &[0, 2, 4, 6],
    &[0, 2, 4, 6, 8, 10, 12],
    &[1, 4],
    &[3, 6],
    &[1, 6, 10, 14],
    &[2, 4],
    &[4, 6],
    &[4, 7, 10],
    &[2, 5],
    &[1, 3],
    &[2, 5, 9],
    &[1, 3],
    &[1, 3, 5],
    &[2, 4, 8],
    &[1, 4],
    &[2, 4, 7, 9],
    &[1, 3, 5, 6],
];

pub fn guard_count(chapter: usize, slot: usize, room: usize) -> usize {
    let site = chapter * 3 + slot;
    if room + 1 >= room_count(chapter, slot) {
        return 0;
    }
    if LARGE_ROOMS[site].contains(&room) {
        8 + (site + room) % 3
    } else {
        4 + (site + room) % 2
    }
}

pub fn sentry_count(chapter: usize, slot: usize) -> usize {
    (0..room_count(chapter, slot) - 1)
        .map(|room| guard_count(chapter, slot, room))
        .sum()
}

/// Keep the IDs of each room's two original sentries. All added members use a
/// separate range so an old boss can never be interpreted as an ordinary enemy.
pub fn guard_id(chapter: usize, slot: usize, room: usize, index: usize) -> i64 {
    let site = (chapter * 3 + slot) as i64;
    if index < 2 {
        let n = (room * 2 + index) as i64;
        if n < 6 {
            GROUP + site * 16 + n
        } else {
            EXTRA_GUARDS + site * 32 + n - 6
        }
    } else {
        PACK_GUARDS + site * 512 + room as i64 * 16 + index as i64
    }
}

pub fn boss_id(chapter: usize, slot: usize) -> i64 {
    GROUP + (chapter * 3 + slot) as i64 * 16 + 6
}

pub fn boss_site(id: i64) -> Option<(usize, usize)> {
    if !(GROUP..GROUP + 18 * 16).contains(&id) {
        return None;
    }
    let n = (id - GROUP) as usize;
    let site = n / 16;
    (n % 16 == 6).then_some((site / 3, site % 3))
}

fn guard_member(id: i64) -> Option<(usize, usize, usize)> {
    let (site, room, index) = if (PACK_GUARDS..PACK_GUARDS + 18 * 512).contains(&id) {
        let n = (id - PACK_GUARDS) as usize;
        if n % 16 < 2 {
            return None;
        }
        (n / 512, (n % 512) / 16, n % 16)
    } else {
        let (site, n) = if (GROUP..GROUP + 18 * 16).contains(&id) {
            let n = (id - GROUP) as usize;
            if n % 16 >= 6 {
                return None;
            }
            (n / 16, n % 16)
        } else if (EXTRA_GUARDS..EXTRA_GUARDS + 18 * 32).contains(&id) {
            let n = (id - EXTRA_GUARDS) as usize;
            (n / 32, n % 32 + 6)
        } else {
            return None;
        };
        (site, n / 2, n % 2)
    };
    (index < guard_count(site / 3, site % 3, room)).then_some((site, room, index))
}

/// Pack 0 and 1 use opposite sides of the station. Big rooms add a third
/// cluster, with its own alert radius, farther along the room.
fn formation(chapter: usize, slot: usize, room: usize, member: usize) -> (usize, [i32; 2]) {
    const SMALL: [(usize, [i32; 2]); 5] = [
        (0, [-6, -3]),
        (1, [6, 3]),
        (0, [-6, 1]),
        (1, [6, -1]),
        (0, [-2, -3]),
    ];
    const LARGE: [(usize, [i32; 2]); 10] = [
        (0, [-6, -4]),
        (1, [6, -4]),
        (2, [-2, 7]),
        (0, [-6, 0]),
        (1, [6, 0]),
        (2, [2, 7]),
        (0, [-2, -4]),
        (1, [2, -4]),
        (2, [0, 3]),
        (2, [-6, 7]),
    ];
    if guard_count(chapter, slot, room) >= 8 {
        LARGE[member]
    } else {
        SMALL[member]
    }
}

pub fn guard_offset(chapter: usize, slot: usize, room: usize, index: usize) -> [i32; 2] {
    formation(chapter, slot, room, index).1
}

pub fn guard_pack(id: i64) -> Option<(usize, usize, usize)> {
    let (site, room, index) = guard_member(id)?;
    Some((site, room, formation(site / 3, site % 3, room, index).0))
}

pub fn room_of(id: i64) -> Option<usize> {
    if let Some((chapter, slot)) = boss_site(id) {
        return Some(room_count(chapter, slot) - 1);
    }
    guard_member(id).map(|(_, room, _)| room)
}

/// Count distinct ordinary inhabitants defeated in this site, including kills
/// during an earlier visit. The guardian has a separate ID.
pub fn defeated_sentries(zone: &Zone, chapter: usize, slot: usize) -> usize {
    let site = chapter * 3 + slot;
    zone.spawns
        .iter()
        .filter(|s| {
            s.f38[1] != NEVER_KILLED && guard_member(s.id()).is_some_and(|(s, _, _)| s == site)
        })
        .count()
}

// Dense row of the current on-disk roster; the final row belongs to the guardian.
fn member(id: i64) -> Option<(usize, usize)> {
    if let Some((chapter, slot)) = boss_site(id) {
        return Some((chapter * 3 + slot, sentry_count(chapter, slot)));
    }
    let (site, room, index) = guard_member(id)?;
    let before: usize = (0..room).map(|r| guard_count(site / 3, site % 3, r)).sum();
    Some((site, before + index))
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
    theme(0x826141, 0xd0b48a, 0x437e53, 0xffe19d, [0x00, 0x01], 0x01), // Elfwatch Tower
    theme(0x57402b, 0x986d48, 0x813e2c, 0xffb357, [0x04, 0x0b], 0x0c), // Ironjaw Fort
    theme(0x83858e, 0xb8b5a7, 0x425986, 0xffcf80, [0x02, 0x03], 0x02), // Highwall Castle
    theme(0xb89a65, 0xe2c994, 0x59877d, 0xffe596, [0x2c, 0x33], 0x2c), // Palmwell Oasis
    theme(0x978061, 0xbfab87, 0x76674e, 0xffb157, [0x11, 0x2a], 0x75), // Sandstone Catacombs
    theme(0xb38a52, 0xe0bc78, 0xcda545, 0xffda7e, [0x11, 0x2a], 0x4d), // Great Pyramid
    theme(0x776250, 0xaba9a3, 0xd8e5ea, 0xf9d18a, [0x09, 0x0a], 0x09), // Northpass Hold
    theme(0x685341, 0xa78f72, 0xcbd5d9, 0xffc479, [0x31, 0x1c], 0x31), // Frostwolf Hall
    theme(0x9aa5af, 0xd1dce2, 0x68829c, 0xc5edff, [0x09, 0x71], 0x71), // Wintercrown Citadel
    theme(0x654a32, 0xb48b55, 0x427349, 0xffe481, [0x07, 0x08], 0x07), // Vinewatch Post
    theme(0x737758, 0xa7a481, 0x57805e, 0xffc25b, [0x07, 0x1d], 0x52), // Jaguar Temple
    theme(0xa08e5b, 0xc9b789, 0xa57b34, 0xffdc73, [0x07, 0x08], 0x4e), // Sun King’s Palace
    theme(0xad5a4b, 0xe7dbcd, 0x424c54, 0xfff2a0, [0x2c, 0x03], 0x2c), // Gullwatch Lighthouse
    theme(0x513627, 0x926445, 0xe3dbbd, 0xffcc8e, [0x2c, 0x03], 0x02), // Blackwake Galleon
    theme(0x55878a, 0xb4c8b5, 0x44847e, 0xa8fff1, [0x0d, 0x0e], 0x0d), // Palace of the Tides
    theme(0x494248, 0x8b7772, 0xa54d39, 0xff9f45, [0x0b, 0x55], 0x0c), // Ashguard Tower
    theme(0x51484a, 0x946b4b, 0x57443e, 0xffaf55, [0x2f, 0x67], 0x6f), // Cinder Mines
    theme(0x3b363c, 0x746167, 0x853e34, 0xff953a, [0x55, 0x70], 0x6e), // Blackiron Citadel
];

fn shade(b: Block, by: i16) -> Block {
    let mut out = b;
    for n in &mut out[..3] {
        *n = (i16::from(*n) + by).clamp(0, 255) as u8;
    }
    out
}

/// An authored layout defines both the architecture and each encounter's local walking surface.
fn regional_rooms(site: usize, variant: usize) -> &'static [[i32; 3]] {
    match site {
        0..=2 => grass_variants::rooms(site, variant),
        3..=8 => sand_ice::rooms(site, variant),
        9..=14 => jungle_ocean::rooms(site, variant),
        15..=17 => lavalands::rooms(site, variant),
        _ => unreachable!(),
    }
}

const GRASSLANDS_SIZES: [[i32; 2]; 3] = [[24, 40], [100, 100], [116, 116]];
const GRASSLANDS_ROOMS: [usize; 3] = [4, 9, 16];

pub fn footprint(chapter: usize, slot: usize, variant: usize) -> [i32; 2] {
    let site = chapter * 3 + slot;
    match site {
        0..=2 if variant == 0 => GRASSLANDS_SIZES[slot],
        0..=2 => grass_variants::extent(site, variant),
        3..=8 => sand_ice::extent(site),
        9..=14 => jungle_ocean::extent(site),
        15..=17 => lavalands::extent(site),
        _ => unreachable!(),
    }
}

pub fn entrance_offset(chapter: usize, slot: usize, variant: usize) -> i32 {
    footprint(chapter, slot, variant)[1] + 2
}

pub fn room_count(chapter: usize, slot: usize) -> usize {
    if chapter == 0 {
        GRASSLANDS_ROOMS[slot]
    } else {
        regional_rooms(chapter * 3 + slot, 0).len()
    }
}

fn station(chapter: usize, slot: usize, variant: usize, room: usize) -> [i32; 3] {
    if chapter == 0 && variant == 0 {
        let [x, y] = grasslands_center(slot, room);
        [x, y, 0]
    } else {
        regional_rooms(chapter * 3 + slot, variant)[room]
    }
}

pub fn encounter_floor_offset(chapter: usize, slot: usize, variant: usize, room: usize) -> i32 {
    station(chapter, slot, variant, room)[2]
}

/// A centered standing position on the actual ramp or boarding plank at the map pin.
pub fn arrival(zone: &Zone, dungeon: &crate::campaign::Dungeon) -> [i64; 3] {
    let [x, y] = dungeon.entrance();
    let ground = surface(zone, x, y);
    [
        (i64::from(x) << 16) + 32768,
        (i64::from(y) << 16) + 32768,
        (i64::from(ground + 1) << 16) + 16384,
    ]
}

/// The icon sits on the gate itself. A swimmer off the beam of the galleon
/// discovers it on boarding, with the same narrow approach as the other gates.
pub fn contains(
    dungeon: &crate::campaign::Dungeon,
    chapter: usize,
    slot: usize,
    x: i32,
    y: i32,
) -> bool {
    let [cx, cy] = dungeon.center();
    let dx = x - cx;
    let dy = y - cy;
    let [w, h] = footprint(chapter, slot, dungeon.variant);
    if chapter == 4 && slot == 1 {
        return (dy.abs() <= 91 && dx.abs() <= hull_width(dy))
            || (dx.abs() <= 5
                && (-entrance_offset(chapter, slot, dungeon.variant)..-90).contains(&dy));
    }
    dx.abs() <= w && dy.abs() <= h
        || dx.abs() <= 6 && (-entrance_offset(chapter, slot, dungeon.variant)..-h).contains(&dy)
}

fn hull_width(y: i32) -> i32 {
    42 - (y.abs() - 44).max(0) * 2 / 3
}

// The medium compounds turn through a ring before entering their central hall.
// The largest lead from the gatehouse around the ward and into the inner keep.
const MEDIUM_ROUTE: [i32; 9] = [1, 0, 3, 6, 7, 8, 5, 2, 4];
const LARGE_ROUTE: [i32; 16] = [1, 0, 4, 8, 12, 13, 14, 15, 11, 7, 3, 2, 6, 10, 9, 5];

fn grasslands_center(slot: usize, room: usize) -> [i32; 2] {
    match slot {
        0 => [0, room as i32 * 19 - 29],
        1 => {
            let n = MEDIUM_ROUTE[room];
            [(n % 3 - 1) * 63, (n / 3 - 1) * 61]
        }
        _ => {
            let n = LARGE_ROUTE[room];
            [(2 * (n % 4) - 3) * 27, (2 * (n / 4) - 3) * 27]
        }
    }
}

struct Builder<'a> {
    zone: &'a mut Zone,
    x: i32,
    y: i32,
    floor: i32,
    t: Theme,
    marked: Option<Vec<u64>>,
}

#[derive(Clone, Copy)]
enum Roof {
    Court,
    Gable,
    Battlement,
}

impl Builder<'_> {
    /// The immediate surface has already been graded. Fast column growth matters
    /// for a pyramid whose roof stands a hundred blocks above its burial chamber.
    fn put(&mut self, x: i32, y: i32, z: i32, b: Block) {
        self.mark(x, y);
        let col = self.zone.column_mut(self.x + x, self.y + y);
        let idx = self.floor + z - col.height;
        if idx < 0 {
            col.set_raw(idx, b);
            return;
        }
        let idx = idx as usize;
        if idx >= col.blocks.len() {
            col.blocks.resize(idx + 1, crate::zone::AIR_BLOCK);
        }
        col.blocks[idx] = b;
    }

    fn slab(&mut self, a: [i32; 3], b: [i32; 3], material: Block) {
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    self.put(x, y, z, material);
                }
            }
        }
    }

    fn beam(&mut self, a: [i32; 3], b: [i32; 3], width: i32, material: Block) {
        let delta: [i32; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let len = delta.into_iter().map(i32::abs).max().unwrap().max(1);
        for k in 0..=len {
            let [x, y, z] = std::array::from_fn(|i| {
                a[i] + (k as f32 * delta[i] as f32 / len as f32).round() as i32
            });
            self.slab(
                [x - width, y - width, z - width],
                [x + width, y + width, z + width],
                material,
            );
        }
    }

    fn grade(&mut self, x: i32, y: i32, top: i32, cap: Block) {
        self.mark(x, y);
        let c = self.zone.column_mut(self.x + x, self.y + y);
        c.height = c.height.min(top);
        let len = (top - c.height + 1) as usize;
        c.blocks.resize(len, self.t.wall);
        c.blocks[len - 1] = cap;
        for b in c.blocks.iter_mut().rev().skip(1).take(3) {
            *b = self.t.wall;
        }
    }

    fn flag(&mut self, x: i32, y: i32, base: i32, height: i32) {
        self.slab([x, y, base], [x, y, base + height], self.t.wall);
        for dx in 1..=8 {
            self.slab(
                [x + dx, y, base + height - 4 + dx / 3],
                [x + dx, y, base + height],
                self.t.accent,
            );
        }
    }

    /// Battlemented turrets, timber lookout towers and cupolas. Arrowslits,
    /// overhanging parapets and flags give them a readable silhouette at a distance.
    fn tower(&mut self, x: i32, y: i32, r: i32, h: i32, roof: Roof) {
        let t = self.t;
        for dx in -r..=r {
            for dy in -r..=r {
                let dist = dx.abs().max(dy.abs());
                if dist == r {
                    for z in 1..=h {
                        if (dx == 0 || dy == 0) && (z % 12 == 6 || z % 12 == 7) {
                            continue;
                        }
                        self.put(
                            x + dx,
                            y + dy,
                            z,
                            if z % 11 == 0 {
                                t.trim
                            } else {
                                shade(t.wall, ((dx + dy + z / 4).rem_euclid(4) * 3) as i16)
                            },
                        );
                    }
                }
                self.put(x + dx, y + dy, h, t.trim);
            }
        }
        match roof {
            Roof::Gable => {
                for d in 0..=r + 2 {
                    let z = h + 2 * (r + 2 - d);
                    self.slab([x - d, y - d, z], [x + d, y + d, z + 1], t.accent);
                }
                self.flag(x, y, h + 2 * (r + 2), 6);
            }
            _ => {
                for k in -r - 1..=r + 1 {
                    for s in [-1, 1] {
                        let top = h + 1 + if k.rem_euclid(5) <= 2 { 3 } else { 0 };
                        self.slab(
                            [x + k, y + s * (r + 1), h],
                            [x + k, y + s * (r + 1), top],
                            t.trim,
                        );
                        self.slab(
                            [x + s * (r + 1), y + k, h],
                            [x + s * (r + 1), y + k, top],
                            t.trim,
                        );
                    }
                }
                self.flag(x, y, h, 8);
            }
        }
    }

    /// The castle's last fight takes place on the ground floor of the donjon.
    /// A great hall, bannered upper storeys and four turrets rise from that room.
    fn keep(&mut self) {
        let t = self.t;
        let [cx, cy] = grasslands_center(2, GRASSLANDS_ROOMS[2] - 1);
        let body = 45;
        for x in -20i32..=20 {
            for y in -20i32..=20 {
                let d = x.abs().max(y.abs());
                if d == 20 {
                    for z in 1..=body + 3 {
                        let along = if x.abs() == 20 { y } else { x };
                        if z < 10 && along.abs() <= 5 {
                            continue;
                        }
                        if (z % 13 >= 5 && z % 13 <= 9) && along.rem_euclid(9) <= 2 {
                            continue;
                        }
                        if z > body && along.rem_euclid(6) >= 3 {
                            continue;
                        }
                        let stone = if z % 13 == 1 || z == body {
                            t.trim
                        } else {
                            shade(t.wall, ((z / 3 + x / 5 + y / 5).rem_euclid(4) * 2) as i16)
                        };
                        self.put(cx + x, cy + y, z, stone);
                    }
                }
                self.put(cx + x, cy + y, body, t.trim);
            }
        }
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                self.tower(cx + sx * 19, cy + sy * 19, 5, body + 8, Roof::Gable);
            }
        }
        for x in [-12, 12] {
            self.slab(
                [cx + x - 1, cy - 21, body - 19],
                [cx + x + 1, cy - 21, body - 3],
                t.accent,
            );
        }
        self.flag(cx, cy, body + 1, 19);
        // An external stair along the east curtain grants access to the wall walk.
        for y in -111i32..=111 {
            self.slab([113, y, 10], [115, y, 10], t.trim);
        }
        for k in 0..10 {
            self.slab([103 + k, 29, 1], [103 + k, 32, k + 1], t.trim);
        }
    }

    fn elf_lookout(&mut self) {
        let [x, y] = grasslands_center(0, 3);
        let t = self.t;
        // An open timber ground storey houses the final sentry. A switchback
        // climbs the interior wall to the watch platform and vaulted green cap.
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                self.slab(
                    [x + sx * 10 - 1, y + sy * 10 - 1, 1],
                    [x + sx * 10 + 1, y + sy * 10 + 1, 27],
                    t.wall,
                );
                self.beam(
                    [x + sx * 10, y + sy * 10, 12],
                    [x + sx * 4, y + sy * 10, 21],
                    1,
                    t.trim,
                );
            }
        }
        for dx in -12i32..=12 {
            for dy in -12i32..=12 {
                // The last stair emerges through a hatch on the west side.
                if !(dx <= -7 && (-6..=8).contains(&dy)) {
                    self.put(x + dx, y + dy, 20, t.trim);
                }
                if dx.abs() == 12 || dy.abs() == 12 {
                    self.put(x + dx, y + dy, 23, t.trim);
                }
                let h = 29 + (12 - dx.abs().max(dy.abs()));
                self.put(x + dx, y + dy, h, t.accent);
            }
        }
        for k in 0..10 {
            self.slab([x + 7, y - 5 + k, 1], [x + 9, y - 5 + k, k + 1], t.wall);
            self.slab([x - 9, y + 4 - k, 11], [x - 7, y + 4 - k, 11 + k], t.wall);
        }
        self.slab([x - 9, y + 5, 10], [x + 9, y + 7, 10], t.trim);
        self.slab([x - 9, y - 7, 20], [x - 7, y - 5, 20], t.trim);
        self.flag(x, y, 41, 9);
    }

    fn palette_floor(&self, x: i32, y: i32) -> Block {
        shade(
            self.t.trim,
            if x.rem_euclid(6) == 0 || y.rem_euclid(6) == 0 {
                -13
            } else {
                -3
            },
        )
    }

    fn grasslands_hall(&mut self, slot: usize, room: usize, roof: Roof) {
        let [cx, cy] = grasslands_center(slot, room);
        let (w, l) = match slot {
            0 => (if room == 3 { 16 } else { 12 }, 9),
            1 => (25, 24),
            _ => (23, 24),
        };
        let t = self.t;
        let height = match roof {
            Roof::Court => 4,
            Roof::Battlement => 11,
            Roof::Gable => 12,
        } + if room + 1 == GRASSLANDS_ROOMS[slot] {
            5
        } else {
            0
        };
        for dx in -w..=w {
            for dy in -l..=l {
                let (x, y) = (cx + dx, cy + dy);
                let side = dx.abs() == w;
                let end = dy.abs() == l;
                self.put(x, y, 0, self.palette_floor(x, y));
                // Leave broad doors on each cardinal axis. The inlaid approach between
                // successive rooms gives the intended route, with side passages for exploration.
                let door = side && dy.abs() <= 4 || end && dx.abs() <= 4;
                if side || end {
                    for z in 1..=height {
                        if door && z <= 7 || (z == 6 || z == 7) && (dx + dy).rem_euclid(11) < 2 {
                            continue;
                        }
                        let trim = z == height || (dx.abs() == w && dy.abs() == l);
                        let b = if trim {
                            t.trim
                        } else if z % 4 == 0 {
                            shade(t.wall, -7)
                        } else {
                            t.wall
                        };
                        self.put(x, y, z, b);
                    }
                }
                let z = match roof {
                    Roof::Court => None,
                    Roof::Gable => Some(height + (w - dx.abs()) * 2 / 3),
                    Roof::Battlement => Some(height),
                };
                if let Some(z) = z {
                    self.put(
                        x,
                        y,
                        z,
                        shade(
                            t.accent,
                            ((dy.div_euclid(3) + dx.div_euclid(8)).rem_euclid(3) * 3) as i16,
                        ),
                    );
                    if end && !door && z > height {
                        self.slab([x, y, height], [x, y, z], t.wall);
                    }
                    if (end || side)
                        && matches!(roof, Roof::Battlement)
                        && (dx + dy).rem_euclid(5) <= 2
                    {
                        self.slab([x, y, z + 1], [x, y, z + 3], t.trim);
                    }
                }
            }
        }
        // Side aisles, torch standards and objects off the combat path.
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let x = cx + sx * (w - 3);
                let y = cy + sy * (l - 3);
                self.slab([x - 1, y - 1, 1], [x + 1, y + 1, 2], t.trim);
                self.slab([x, y, 3], [x, y, 5], t.wall);
                self.put(x, y, 6, t.light);
            }
        }
        if room + 1 == GRASSLANDS_ROOMS[slot] {
            let y = cy + l - 4;
            self.slab([cx - 4, y - 1, 1], [cx + 4, y + 1, 2], t.trim);
            self.slab([cx - 2, y, 3], [cx + 2, y + 1, 6], t.accent);
        }
    }

    fn path(&mut self, a: [i32; 2], b: [i32; 2]) {
        let corner = [a[0], b[1]];
        for (p, q) in [(a, corner), (corner, b)] {
            for x in p[0].min(q[0]) - 3..=p[0].max(q[0]) + 3 {
                for y in p[1].min(q[1]) - 3..=p[1].max(q[1]) + 3 {
                    self.put(x, y, 0, shade(self.t.trim, 9));
                }
            }
        }
    }

    fn enclosure(&mut self, slot: usize, timber: bool) {
        let [w, h] = GRASSLANDS_SIZES[slot];
        for axis in [0, 1] {
            let end = [w, h][axis];
            let side = [h, w][axis];
            for k in -end..=end {
                for sign in [-1, 1] {
                    if axis == 0 && sign < 0 && k.abs() < 7 {
                        continue;
                    }
                    let (x, y) = if axis == 0 {
                        (k, sign * side)
                    } else {
                        (sign * side, k)
                    };
                    let z = if timber {
                        8 + (k & 3)
                    } else {
                        11 + if k.rem_euclid(6) < 3 { 3 } else { 0 }
                    };
                    self.slab(
                        [x, y, 1],
                        [x, y, z],
                        if timber && k % 4 == 0 {
                            self.t.trim
                        } else {
                            self.t.wall
                        },
                    );
                    if !timber {
                        self.put(x, y, 10, self.t.trim);
                    }
                }
            }
        }
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                self.tower(
                    sx * (w - 8),
                    sy * (h - 8),
                    6,
                    if slot == 2 { 28 } else { 18 },
                    if timber {
                        Roof::Gable
                    } else {
                        Roof::Battlement
                    },
                );
            }
        }
        for sx in [-1, 1] {
            self.tower(
                sx * 13,
                -h + 7,
                5,
                if slot == 2 { 28 } else { 17 },
                if timber {
                    Roof::Gable
                } else {
                    Roof::Battlement
                },
            );
        }
        self.slab([-8, -h, 10], [8, -h + 2, 13], self.t.trim);
        for x in (-7..=7).step_by(2) {
            self.slab([x, -h + 1, 8], [x, -h + 1, 10], self.t.accent);
        }
    }

    fn palm(&mut self, x: i32, y: i32) {
        self.beam([x, y, 0], [x + 2, y + 1, 16], 1, [112, 79, 40, 1]);
        for (dx, dy) in [
            (8, 0),
            (5, 5),
            (0, 8),
            (-5, 5),
            (-8, 0),
            (-5, -5),
            (0, -8),
            (5, -5),
        ] {
            self.beam(
                [x + 2, y + 1, 16],
                [x + 2 + dx / 2, y + 1 + dy / 2, 19],
                1,
                [73, 125, 58, 1],
            );
            self.beam(
                [x + 2 + dx / 2, y + 1 + dy / 2, 19],
                [x + 2 + dx, y + 1 + dy, 15],
                0,
                [95, 151, 62, 1],
            );
        }
    }

    fn pyramid(&mut self) {
        let r: i32 = 116;
        let t = self.t;
        for x in -r..=r {
            for y in -r..=r {
                let d = x.abs().max(y.abs());
                let z = 11 + ((r - d) / 4) * 4;
                // The processional portal breaches the outer steps. Inside, relief
                // bands, burial rooms and pillars occupy the space beneath the shell.
                let cap = if d < 7 {
                    t.accent
                } else {
                    shade(t.trim, (((r - d) / 4 % 3) - 1) as i16 * 5)
                };
                self.slab([x, y, z], [x, y, z + 1], cap);
                if d % 4 == 0 && d < r {
                    self.slab([x, y, z - 3], [x, y, z], t.wall);
                }
                if d == r && !(y < 0 && x.abs() <= 6) {
                    self.slab([x, y, 1], [x, y, 10], t.wall);
                }
            }
        }
        for s in [-1, 1] {
            let x = s * 11;
            self.slab([x - 2, -114, 1], [x + 2, -110, 15], t.wall);
            self.slab([x - 1, -113, 16], [x + 1, -111, 19], t.accent);
        }
    }

    fn galleon(&mut self) {
        let t = self.t;
        for y in -91i32..=91 {
            let r = hull_width(y);
            for x in -r..=r {
                self.put(x, y, 0, shade(t.trim, if x % 4 == 0 { -16 } else { 2 }));
                if x.abs() == r || y == 91 {
                    self.slab([x, y, 1], [x, y, 4], t.wall);
                    self.put(x, y, 5, t.trim);
                }
            }
            // The lower gun deck runs from bow to stern beneath the fighting
            // deck. Twin open companionways lead to the lit cabins and bunks.
            let inner = r - 5;
            for x in -inner..=inner {
                self.put(x, y, -9, shade(t.trim, if x % 4 == 0 { -16 } else { 2 }));
                if (x.abs() == 18) && y.abs() < 24 && y.rem_euclid(12) == 0 {
                    self.slab([x - 2, y, -8], [x + 2, y + 3, -7], t.wall);
                    self.slab([x - 2, y, -4], [x + 2, y + 3, -4], t.trim);
                }
            }
            if y.rem_euclid(13) == 0 && y.abs() <= 52 {
                for side in [-1, 1] {
                    let x = side * (inner - 2);
                    self.put(x, y, -3, t.light);
                    self.slab([x - 1, y - 1, -8], [x + 1, y + 1, -6], t.trim);
                }
            }
            // Dark ribs and hull strakes visible above the surrounding harbor water.
            for sign in [-1, 1] {
                for depth in 1..=9 {
                    self.put(
                        sign * (r - depth / 2),
                        y,
                        -depth,
                        shade(t.wall, -depth as i16 * 2),
                    );
                }
            }
        }
        for side in [-1, 1] {
            let x = side * 20;
            let y = side * 34;
            for k in 0..16 {
                self.slab([x - 2, y + k, 0], [x + 2, y + k, 0], crate::zone::AIR_BLOCK);
                self.slab([x - 2, y + k, -9], [x + 2, y + k, -k.min(9)], t.trim);
            }
        }
        // Nine stations split the deck into fighting compartments. The
        // companionways stay open on both sides of the cross-deck partitions.
        for y in [-28, 28] {
            for x in -38i32..=38 {
                if [0, 21, -21].iter().any(|c| (x - c).abs() <= 4) {
                    continue;
                }
                self.slab([x, y, 1], [x, y, 6], t.wall);
                self.put(x, y, 7, t.trim);
            }
        }
        for x in [-11, 11] {
            for y in -72i32..=72 {
                if [-56, 0, 56].iter().any(|c| (y - c).abs() <= 4) {
                    continue;
                }
                self.slab([x, y, 1], [x, y, 3], t.wall);
            }
        }
        for (y, height, width) in [(-49, 51, 19), (0, 65, 30), (49, 48, 18)] {
            let x = 0;
            // Place each mast away from patrol and guardian centres.
            let y = y + 10;
            self.slab([x - 1, y - 1, 1], [x + 1, y + 1, height], t.wall);
            for upper in [false, true] {
                let top = if upper { height - 5 } else { height - 23 };
                let w = if upper { width * 2 / 3 } else { width };
                self.beam([-w - 1, y, top], [w + 1, y, top], 1, t.trim);
                for dx in -w..=w {
                    for dz in 1i32..=12 {
                        let billow = 1 + (w - dx.abs()) * 3 / w + (6 - (dz - 6i32).abs()) / 3;
                        self.put(
                            dx,
                            y - billow,
                            top - dz,
                            if dx % 11 == 0 {
                                shade(t.accent, -13)
                            } else {
                                t.accent
                            },
                        );
                    }
                }
            }
            self.flag(0, y, height, 6);
            for sign in [-1, 1] {
                self.beam([sign * 30, y + 6, 4], [0, y, height - 8], 0, t.wall);
            }
        }
        for y in [-38, -17, 16, 37] {
            for s in [-1, 1] {
                self.slab([s * 32 - 2, y - 2, 1], [s * 32 + 2, y + 2, 3], t.trim);
                self.beam([s * 31, y, 4], [s * 39, y, 5], 1, [63, 65, 68, 1]);
            }
        }
        // Sterncastle and forecastle, including cabins under the upper decks.
        for s in [-1, 1] {
            let y = s * 69;
            self.slab([-13, y - 7, 9], [13, y + 7, 10], t.trim);
            for dx in [-12, 12] {
                self.slab([dx, y - 7, 1], [dx, y + 7, 8], t.wall);
            }
        }
        self.beam([0, -80, 7], [0, -94, 18], 1, t.trim);
    }

    fn grasslands(&mut self, slot: usize) {
        use Roof::*;
        let t = self.t;
        for i in 0..GRASSLANDS_ROOMS[slot] {
            let boss = i + 1 == GRASSLANDS_ROOMS[slot];
            let style = match slot {
                0 => {
                    if boss {
                        Gable
                    } else {
                        Court
                    }
                }
                1 => {
                    if i % 3 == 0 {
                        Gable
                    } else {
                        Court
                    }
                }
                _ => {
                    if boss || i % 4 == 1 {
                        Battlement
                    } else if i % 3 == 0 {
                        Gable
                    } else {
                        Court
                    }
                }
            };
            if slot != 0 || !boss {
                self.grasslands_hall(slot, i, style);
            }
            let [x, y] = grasslands_center(slot, i);
            let edge = if slot == 0 { 9 } else { 17 };
            for side in [-1, 1] {
                let xx = x + edge * side;
                if slot == 2 {
                    self.flag(xx, y + 4, 1, 7);
                } else {
                    self.slab([xx - 1, y + 3, 1], [xx + 1, y + 6, 2], t.wall);
                    self.beam([xx, y + 2, 3], [xx, y + 5, 7], 0, t.accent);
                }
            }
        }
        match slot {
            0 => self.elf_lookout(),
            1 => {
                self.enclosure(slot, true);
                for s in [-1, 1] {
                    self.tower(s * 84, 0, 6, 24, Gable);
                }
            }
            _ => {
                self.enclosure(slot, false);
                for s in [-1, 1] {
                    self.tower(s * 110, 0, 6, 34, Battlement);
                }
                self.keep();
            }
        }
    }
}

/// The exposed terrain surface, ignoring tree canopy, air and water. At sea a
/// swimming player can step out onto the first course of the landing.
fn surface(zone: &Zone, x: i32, y: i32) -> i32 {
    let col = zone.column(x, y);
    let last = col
        .blocks
        .iter()
        .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8));
    (col.height + last.map_or(-1, |i| i as i32)).max(0)
}

/// Blend the plinth into the existing hillside. Move each native column together
/// with its soil, canopy and decorations; the apron retains its biome surface.
fn terrace(zone: &mut Zone, cx: i32, cy: i32, floor: i32, chapter: usize, extent: [i32; 2]) {
    let [w, h] = extent;
    let width = 36.min(126 - w.max(h));
    let earth: Block = [
        [128, 98, 65, 6],
        [172, 126, 75, 6],
        [132, 144, 160, 6],
        [106, 80, 56, 6],
        [153, 132, 95, 6],
        [87, 66, 72, 6],
    ][chapter];
    let mut shifts = vec![0i32; 256 * 256];
    for x in -(w + width)..=w + width {
        for y in -(h + width)..=h + width {
            let distance =
                (((x.abs() - w).max(0).pow(2) + (y.abs() - h).max(0).pow(2)) as f32).sqrt();
            if distance == 0.0 || distance >= width as f32 {
                continue;
            }
            let bx = cx + x;
            let by = cy + y;
            let top = surface(zone, bx, by);
            let t = distance / width as f32;
            let mut influence = 1.0 - t * t * (3.0 - 2.0 * t);
            // The central arrival lane connects to untouched terrain at the edge of the apron.
            // Taper the flanks into it as well as into the rest of the mountainside.
            if y < -h {
                let lane = ((-h - y) as f32 / width as f32).min(1.0);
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

pub(crate) fn install(world: &mut World, zone: &mut Zone) {
    let Some((chapter, slot)) = dungeon_at(world.seeds.seed(), zone.x, zone.y) else {
        return;
    };
    let dungeon = chapters(world.seeds.seed())[chapter].dungeons[slot];
    let site = chapter * 3 + slot;
    let t = THEMES[site];
    let [cx, cy] = dungeon.center();
    let [w, h] = footprint(chapter, slot, dungeon.variant);
    let approach_y = h + 36.min(126 - w.max(h));
    let lead = surface(zone, cx, cy - approach_y);
    let ship = site == 13;
    let floor = if ship { lead.max(0) + 10 } else { lead.max(1) };
    if !ship {
        terrace(zone, cx, cy, floor, chapter, [w, h]);
    }
    let inside = |x: i64, y: i64| {
        let dx = (x >> 16) as i32 - cx;
        let dy = (y >> 16) as i32 - cy;
        if dx.abs() <= 5 && (-approach_y..-h).contains(&dy) {
            return true;
        }
        if ship {
            return (dy.abs() <= 91 && dx.abs() <= hull_width(dy))
                || (dx.abs() <= 5 && dy >= -h && dy <= -91);
        }
        dx.abs() <= w && dy.abs() <= h
    };
    // Keep native spawns and statics in their original slots (AI links and native
    // zone saves refer to those slots), moving any displaced by the masonry onto
    // neighbouring ground. Move loot out of the excavation as well.
    let mut spawns = std::mem::take(&mut zone.spawns);
    let mut statics = std::mem::take(&mut zone.statics);
    let mut items = std::mem::take(&mut zone.items);
    let relocate = |x: &mut i64, y: i64, z: &mut i64| {
        if inside(*x, y) {
            let bx = if (*x >> 16) < cx as i64 {
                cx - w - 3
            } else {
                cx + w + 3
            };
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
    zone.props.retain(|p| !inside(p.x, p.y));

    let mut build = Builder {
        zone,
        x: cx,
        y: cy,
        floor,
        t,
        marked: None,
    };
    if !ship {
        for x in -w..=w {
            for y in -h..=h {
                let old_surface = surface(build.zone, cx + x, cy + y);
                let native = build.zone.block(cx + x, cy + y, old_surface);
                let cap = if matches!(native[3] & 31, 0 | 2) {
                    [166, 152, 116, 1]
                } else {
                    native
                };
                build.grade(x, y, floor, cap);
            }
        }
    }
    if ship {
        // The world can generate an islet, reef or even a tree inside a harbor.
        // Dredge the keel to a block below the lower deck before laying planks,
        // keeping the native seabed wherever it is already deep enough.
        for y in -approach_y..=92 {
            let width = if y < -91 { 6 } else { hull_width(y) + 2 };
            for x in -width..=width {
                let c = build.zone.column_mut(cx + x, cy + y);
                let bed = (floor - 11).min(-1);
                if c.height > bed {
                    c.height = bed;
                    c.blocks.clear();
                }
                c.blocks.truncate((bed + 1 - c.height).max(0) as usize);
                c.blocks
                    .resize((-c.height + 1).max(0) as usize, crate::zone::WATER_BLOCK);
            }
        }
    }
    // The boarding plank starts at water level. On land the ramp meets the
    // actual untouched column at its foot, including on a mountain slope.
    for y in -approach_y..=if ship { -90 } else { -h + 3 } {
        let top = lead + (floor - lead) * (y + approach_y).min(approach_y - h) / (approach_y - h);
        for x in -5..=5 {
            if ship {
                build.put(x, y, top - floor, t.trim);
            } else {
                build.grade(x, y, top, t.trim);
            }
        }
    }
    build.marked = Some(vec![0u64; 1024]);
    if chapter == 0 && dungeon.variant == 0 {
        let mut last = [0, -h];
        for room in 0..GRASSLANDS_ROOMS[slot] {
            let center = grasslands_center(slot, room);
            build.path(last, center);
            last = center;
        }
        build.grasslands(slot);
    } else {
        let variant = dungeon.variant;
        match site {
            0..=2 => grass_variants::build(&mut build, site, variant),
            3..=8 => sand_ice::build(&mut build, site, variant),
            9..=14 => jungle_ocean::build(&mut build, site, variant),
            15..=17 => lavalands::build(&mut build, site, variant),
            _ => unreachable!(),
        }
    }

    let rng = world.rng;
    world.rng.seed((0x6b72_0000 + site) as u32);
    let count = room_count(chapter, slot);
    let stations: Vec<[i32; 3]> = (0..count)
        .map(|room| station(chapter, slot, dungeon.variant, room))
        .collect();
    for (room, &[rx, ry, rz]) in stations.iter().enumerate() {
        let boss = room + 1 == count;
        let members = if boss {
            1
        } else {
            guard_count(chapter, slot, room)
        };
        for n in 0..members {
            let [dx, dy] = if boss {
                [0, 0]
            } else {
                guard_offset(chapter, slot, room, n)
            };
            let (lx, ly) = (rx + dx, ry + dy);
            build.standing_pad([lx, ly, rz]);
            let x = (i64::from(cx + lx) << 16) + 32768;
            let y = (i64::from(cy + ly) << 16) + 32768;
            let z = i64::from(floor + rz + 1) << 16;
            let id = if boss {
                boss_id(chapter, slot)
            } else {
                guard_id(chapter, slot, room, n)
            };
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
            let reduction = (3.6 / (w.max(d) * multiplier))
                .min(5.4 / (h * multiplier))
                .min(1.0);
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
            let unarmed = s.equipment[6..=7]
                .iter()
                .all(|weapon| weapon.item_type != 3)
                && s.appearance.flags & 0x18 == 0;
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
    }
    build.guardian_chamber(chapter, slot, &stations);
    build.finish_site(chapter, slot, &stations);
    set_boss_gate(build.zone, world.dungeon_access.is_open(chapter, slot));
    world.rng = rng;
    // Restore only the authored encounter records from the old site's save.
    // The new zone's own blob, if present, is applied after generation and wins.
    if world.has_name {
        let snapshot = world.saved_blob(&relocated_room_key(site)).or_else(|| {
            (world.seeds.seed() == crate::campaign::SEED)
                .then(|| world.saved_blob(&legacy_room_key(site)))
                .flatten()
        });
        if let Some(blob) = snapshot
            && load_rooms(zone, &blob)
        {
            zone.dirty = true;
        }
    }
}

// Preserve the ordinary Alpha spawn table exactly (in particular its count and the
// position of wandering NPCs). Store authored encounter state after the native
// static table. A legacy save simply has no checkpoint trailer. The site tag and
// fixed length ensure a short or unrelated trailer cannot unlock a room.
const LEGACY_MAGIC: &[u8; 8] = b"CWROOM01";
const TIER_TRAILER: &[u8; 8] = b"CWROOM02";
const PAIRS_TRAILER: &[u8; 8] = b"CWROOM03";
const TRAILER_MAGIC: &[u8; 8] = b"CWROOM04";
const LEGACY_BYTES: usize = 10 + 7 * 8;
fn legacy_room_key(site: usize) -> String {
    format!("expedition_rooms_v1_{site}")
}

/// The atlas moved five chapters. Keep their old room records before a visit
/// to their former zones can overwrite the legacy trailer with vanilla terrain.
pub(crate) fn migrate_rooms(db: &cw_formats::SaveDb) -> cw_formats::Result<()> {
    db.batch(|db| {
        for site in 3..18 {
            let key = legacy_room_key(site);
            if db.get(&key)?.is_some() {
                continue;
            }
            let [x, y] = crate::campaign::legacy_dungeon_zone(site / 3, site % 3);
            if let Some(blob) = db.get(&crate::save::zone_key(x, y))?
                && let Some(start) = blob.len().checked_sub(LEGACY_BYTES)
                && blob[start..].starts_with(LEGACY_MAGIC)
                && blob[start + 8..start + 10] == (site as u16).to_le_bytes()
            {
                db.put(&key, &blob[start..])?;
            }
        }
        Ok(())
    })
}

fn relocated_room_key(site: usize) -> String {
    format!("expedition_rooms_v2_{site}")
}

/// Snapshot the tagged actor records before any newly generated zone can overwrite
/// their old address. Keep unrelated Alpha terrain and resident records in place.
pub(crate) fn relocate_rooms(db: &cw_formats::SaveDb, seed: i32) -> cw_formats::Result<()> {
    const DONE: &str = "expedition_compact_layout";
    if db.get(DONE)?.is_some() {
        return Ok(());
    }
    db.batch(|db| {
        if seed == crate::campaign::SEED {
            migrate_rooms(db)?;
        }
        for (chapter, ch) in crate::campaign::previous_chapters(seed).iter().enumerate() {
            for (slot, dungeon) in ch.dungeons.iter().enumerate() {
                let site = chapter * 3 + slot;
                let [x, y] = dungeon.zone;
                let Some(blob) = db.get(&crate::save::zone_key(x, y))? else {
                    continue;
                };
                if let Some((record, _)) = room_record(&blob, site) {
                    db.put(&relocated_room_key(site), record)?;
                }
            }
        }
        db.put(DONE, &[1])
    })
}

/// Return the complete trailer and its dense member words (guardian last).
/// V1 always had six sentries. V2 used the same three tier sizes in every biome.
fn room_record(blob: &[u8], site: usize) -> Option<(&[u8], &[u8])> {
    if let Some(body) = blob
        .strip_suffix(TRAILER_MAGIC)
        .or_else(|| blob.strip_suffix(PAIRS_TRAILER))
    {
        let footer = body.get(body.len().checked_sub(4)?..)?;
        let rows = usize::from(u16::from_le_bytes([footer[0], footer[1]]));
        let tag = usize::from(u16::from_le_bytes([footer[2], footer[3]]));
        if tag != site || rows == 0 {
            return None;
        }
        let offset = body.len().checked_sub(4 + rows * 8)?;
        return Some((&blob[offset..], &body[offset..body.len() - 4]));
    }
    if let Some(body) = blob.strip_suffix(TIER_TRAILER) {
        let rows = [7, 17, 31][site % 3];
        let offset = body.len().checked_sub(2 + rows * 8)?;
        let words_end = body.len() - 2;
        if body[words_end..] != (site as u16).to_le_bytes() {
            return None;
        }
        return Some((&blob[offset..], &body[offset..words_end]));
    }
    let trailer = blob.get(blob.len().checked_sub(LEGACY_BYTES)?..)?;
    let body = trailer.strip_prefix(LEGACY_MAGIC)?;
    (body[..2] == (site as u16).to_le_bytes()).then_some((trailer, &body[2..]))
}

pub(crate) fn save_rooms(zone: &Zone, out: &mut Vec<u8>) {
    let Some(site) = zone
        .spawns
        .iter()
        .find_map(|s| member(s.id()).map(|(site, _)| site))
    else {
        return;
    };
    let rows = sentry_count(site / 3, site % 3) + 1;
    let mut words = vec![[0, NEVER_KILLED]; rows];
    for s in &zone.spawns {
        if let Some((j, n)) = member(s.id())
            && j == site
        {
            words[n] = [s.f38[0], s.f38[1]];
        }
    }
    for pair in words {
        for v in pair {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    out.extend_from_slice(&(rows as u16).to_le_bytes());
    out.extend_from_slice(&(site as u16).to_le_bytes());
    out.extend_from_slice(TRAILER_MAGIC);
}

pub(crate) fn load_rooms(zone: &mut Zone, blob: &[u8]) -> bool {
    let Some(site) = zone
        .spawns
        .iter()
        .find_map(|s| member(s.id()).map(|(site, _)| site))
    else {
        return false;
    };
    let Some((_, words)) = room_record(blob, site) else {
        return false;
    };
    let old_guards = words.len() / 8 - 1;
    let guardian = &words[old_guards * 8..];
    let finished = guardian[4..8] != NEVER_KILLED.to_le_bytes();
    let paired = !blob.ends_with(TRAILER_MAGIC);
    let (chapter, slot) = (site / 3, site % 3);
    let mut visits = 0;
    for s in &mut zone.spawns {
        let id = s.id();
        if boss_site(id) == Some((chapter, slot)) {
            s.f38[0] = u32::from_le_bytes(guardian[..4].try_into().unwrap());
            s.f38[1] = u32::from_le_bytes(guardian[4..8].try_into().unwrap());
            continue;
        }
        let Some((j, room, index)) = guard_member(id) else {
            continue;
        };
        if j != site {
            continue;
        }
        let row = if paired {
            room * 2 + index.min(1)
        } else {
            member(id).unwrap().1
        };
        let inherited = if paired && index >= 2 {
            // A pair of defeated sentries meant the player had cleared the
            // entire old room. Credit the enlarged pack on that same room.
            row < old_guards
                && [row - 1, row]
                    .iter()
                    .all(|&i| words[i * 8 + 4..i * 8 + 8] != NEVER_KILLED.to_le_bytes())
        } else {
            row < old_guards
        };
        let entry = if inherited {
            Some(&words[row * 8..row * 8 + 8])
        } else {
            finished.then_some(guardian)
        };
        if let Some(entry) = entry {
            s.f38[0] = u32::from_le_bytes(entry[..4].try_into().unwrap());
            s.f38[1] = u32::from_le_bytes(entry[4..8].try_into().unwrap());
            if s.f38[1] != NEVER_KILLED {
                visits |= 1 << room;
            }
        } else {
            s.f38[..2].copy_from_slice(&[0, NEVER_KILLED]);
        }
    }
    if paired {
        zone.campaign_visit_hint |= if finished {
            (1 << (room_count(chapter, slot) - 1)) - 1
        } else {
            visits
        };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Static;

    fn actor(id: i64) -> Spawn {
        Spawn {
            f38: [0, NEVER_KILLED, 0, 0, id as u32, (id >> 32) as u32],
            ..Spawn::NEW
        }
    }

    fn populate(zone: &mut Zone, chapter: usize, slot: usize) {
        for room in 0..room_count(chapter, slot) - 1 {
            for index in 0..guard_count(chapter, slot, room) {
                zone.spawns
                    .push(actor(guard_id(chapter, slot, room, index)));
            }
        }
        zone.spawns.push(actor(boss_id(chapter, slot)));
    }

    #[test]
    fn groups_have_unique_positions_and_stable_monster_ids() {
        let mut used = std::collections::BTreeSet::new();
        for site in 0..18 {
            let (c, slot) = (site / 3, site % 3);
            let mut count = 0;
            for r in 0..room_count(c, slot) - 1 {
                let n = guard_count(c, slot, r);
                assert!(matches!(n, 4 | 5 | 8..=10));
                let mut coords = std::collections::BTreeSet::new();
                let mut packs = std::collections::BTreeSet::new();
                for i in 0..n {
                    let id = guard_id(c, slot, r, i);
                    assert_eq!(guard_member(id), Some((site, r, i)));
                    assert_eq!(room_of(id), Some(r));
                    assert!(used.insert(id) && coords.insert(guard_offset(c, slot, r, i)));
                    packs.insert(guard_pack(id).unwrap().2);
                    count += 1;
                }
                assert_eq!(packs.len(), if n >= 8 { 3 } else { 2 });
            }
            assert_eq!(sentry_count(c, slot), count);
            let id = boss_id(c, slot);
            assert!(used.insert(id));
            assert_eq!(id, GROUP + site as i64 * 16 + 6);
            assert_eq!(boss_site(id), Some((c, slot)));
            assert_eq!(guard_pack(id), None);
        }
    }

    fn old_save(site: usize, version: u8, complete: bool) -> Vec<u8> {
        let mut b = Zone::new(0, 0).save_blob();
        if version == 1 {
            b.extend_from_slice(LEGACY_MAGIC);
            b.extend_from_slice(&(site as u16).to_le_bytes());
        }
        let old_guards = match version {
            1 => 6,
            2 => [6, 16, 30][site % 3],
            // The third format supported independent room counts at each site.
            3 => 2 * (4 + site % 12),
            _ => unreachable!(),
        };
        for n in 0..=old_guards {
            let day = if n < 3 || complete { 8 } else { NEVER_KILLED };
            b.extend_from_slice(&(n as u32 + 42).to_le_bytes());
            b.extend_from_slice(&day.to_le_bytes());
        }
        if version >= 2 {
            if version == 3 {
                b.extend_from_slice(&((old_guards + 1) as u16).to_le_bytes());
            }
            b.extend_from_slice(&(site as u16).to_le_bytes());
            b.extend_from_slice(if version == 2 {
                TIER_TRAILER
            } else {
                PAIRS_TRAILER
            });
        }
        b
    }

    #[test]
    fn previous_worlds_keep_full_room_clears_individual_kills_visits_and_guardians() {
        for site in 0..18 {
            let (c, slot) = (site / 3, site % 3);
            for v in 1..=3 {
                for complete in [false, true] {
                    let mut z = Zone::new(0, 0);
                    populate(&mut z, c, slot);
                    assert!(load_rooms(&mut z, &old_save(site, v, complete)));
                    assert_eq!(
                        defeated_sentries(&z, c, slot),
                        if complete {
                            sentry_count(c, slot)
                        } else {
                            guard_count(c, slot, 0) + 1
                        }
                    );
                    for s in &z.spawns {
                        let killed = s.f38[1] == 8;
                        if let Some((_, r, i)) = guard_member(s.id()) {
                            assert_eq!(killed, complete || r == 0 || (r == 1 && i == 0));
                        } else {
                            assert_eq!(killed, complete);
                        }
                    }
                    assert_eq!(
                        z.campaign_visit_hint,
                        if complete {
                            (1 << (room_count(c, slot) - 1)) - 1
                        } else {
                            3
                        }
                    );
                    let b = z.save_blob();
                    let mut reread = Zone::new(0, 0);
                    populate(&mut reread, c, slot);
                    assert!(load_rooms(&mut reread, &b));
                    assert_eq!(reread.spawns, z.spawns);
                }
            }
        }
    }

    #[test]
    fn first_atlas_saves_survive_their_original_zone_being_reused() {
        let (chapter, slot) = (4, 0);
        let site = chapter * 3 + slot;
        let [x, y] = crate::campaign::legacy_dungeon_zone(chapter, slot);
        let native_key = crate::save::zone_key(x, y);
        let db = cw_formats::SaveDb::in_memory().unwrap();
        db.put(&native_key, &old_save(site, 1, true)).unwrap();
        migrate_rooms(&db).unwrap();
        db.put(&native_key, &Zone::new(x, y).save_blob()).unwrap();
        migrate_rooms(&db).unwrap();
        let mut zone = Zone::new(0, 0);
        populate(&mut zone, chapter, slot);
        assert!(load_rooms(
            &mut zone,
            &db.get(&legacy_room_key(site)).unwrap().unwrap()
        ));
        assert_eq!(
            defeated_sentries(&zone, chapter, slot),
            sentry_count(chapter, slot)
        );
        assert_eq!(
            zone.campaign_visit_hint,
            (1 << (room_count(chapter, slot) - 1)) - 1
        );
    }

    #[test]
    fn moved_sites_restore_old_tagged_records_after_original_zone_is_reused() {
        for seed in [crate::campaign::SEED, -9173] {
            let (c, slot) = (4, 2);
            let site = c * 3 + slot;
            let [x, y] = crate::campaign::previous_chapters(seed)[c].dungeons[slot].zone;
            let key = crate::save::zone_key(x, y);
            let db = cw_formats::SaveDb::in_memory().unwrap();
            db.put(&key, &old_save(site, 2, false)).unwrap();
            relocate_rooms(&db, seed).unwrap();
            db.put(&key, &Zone::new(x, y).save_blob()).unwrap();
            relocate_rooms(&db, seed).unwrap();
            let mut z = Zone::new(1, 1);
            populate(&mut z, c, slot);
            assert!(load_rooms(
                &mut z,
                &db.get(&relocated_room_key(site)).unwrap().unwrap()
            ));
            assert_eq!(defeated_sentries(&z, c, slot), guard_count(c, slot, 0) + 1);
        }
    }

    #[test]
    fn new_rosters_preserve_native_wanderer_and_static_records() {
        let mut old = Zone::new(10, 20);
        old.spawns = vec![actor(11), actor(12)];
        old.spawns[0].f38[..2].copy_from_slice(&[80, 2]);
        old.spawns[1].f38[..2].copy_from_slice(&[70, 3]);
        old.statics.push(Static {
            b30: 0,
            ..Static::NEW
        });
        let mut z = Zone::new(10, 20);
        z.spawns.push(actor(11));
        populate(&mut z, 0, 0);
        z.gen_spawn_count = z.spawns.len();
        z.spawns.push(actor(12));
        z.statics.push(Static::NEW);
        let mut reload = z.clone();
        let mut w = World::new(crate::campaign::SEED);
        w.apply_zone_blob(&mut z, &old.save_blob());
        assert_eq!(z.spawns[0].f38[..2], [80, 2]);
        assert_eq!(z.spawns.last().unwrap().f38[..2], [70, 3]);
        assert_eq!(z.statics[0].b30, 0);
        for n in [1, 3, 6] {
            z.spawns[n].f38[1] = 6;
        }
        let blob = z.save_blob();
        w.apply_zone_blob(&mut reload, &blob);
        assert_eq!(reload.spawns, z.spawns);
        assert_eq!(reload.statics[0].b30, 0);
        assert_eq!(defeated_sentries(&reload, 0, 0), 3);
    }

    #[test]
    fn three_routes_per_slot_preserve_encounter_counts_and_differ_in_shape() {
        for site in 0..18 {
            let (chapter, slot) = (site / 3, site % 3);
            let count = room_count(chapter, slot);
            let mut shapes = std::collections::BTreeSet::new();
            for variant in 0..3 {
                if chapter != 0 || variant != 0 {
                    assert_eq!(
                        regional_rooms(site, variant).len(),
                        count,
                        "slot {site} variant {variant}"
                    );
                }
                let stations: Vec<_> = (0..count)
                    .map(|room| station(chapter, slot, variant, room))
                    .collect();
                // Segment lengths and rises ignore translations, planar rotations and reflections.
                let legs: Vec<_> = stations
                    .windows(2)
                    .map(|w| {
                        let [x, y, z] = w[0];
                        let [u, v, h] = w[1];
                        ((u - x).pow(2) + (v - y).pow(2), h - z)
                    })
                    .collect();
                assert!(
                    shapes.insert(legs),
                    "repeated route shape in slot {site}, variant {variant}"
                );
            }
        }
    }
}
