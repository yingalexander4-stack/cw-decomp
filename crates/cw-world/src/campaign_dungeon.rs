//! The campaign’s hand-built checkpoint dungeons. Coordinates in the builder are in
//! blocks relative to the atlas pin and the local ground floor. South is the public entrance.
use crate::World;
use crate::campaign::{chapters, dungeon_at};
use crate::surface::Block;
use crate::zone::{Spawn, SpawnAi, Zone};

mod attendants;
mod contour;
mod castle_plan;
mod district_patrols;
mod furnishings;
mod gate;
mod green_wards;
mod winter_sand_wards;
mod outskirts;
mod grass_variants;
mod halls;
mod jungle_ocean;
mod lighting;
mod landscape;
mod lavalands;
mod portals;
pub mod pottery;
mod ramparts;
mod region_decor;
mod roofscape;
mod routes;
mod earthworks;
mod supports;
mod harbour_bed;
pub(crate) use earthworks::prepare_ground;
mod sand_ice;
pub mod treasure;
mod treasury;

pub use attendants::count as attendant_count;
use district_patrols::{member as district_member, SLOTS as DISTRICT_SLOTS};
pub use treasury::TreasureBranch;
pub use gate::{SiteGeometry, discovered_at, set_boss_gate, visit_room};

/// Natural workings and groves keep outdoor approaches. Built chambers enclose each fight.
pub fn room_is_enclosed(chapter: usize, slot: usize, variant: usize, room: usize) -> bool {
    halls::enclosed(chapter * 3 + slot, variant, room)
}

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

fn legacy_guard_count(site: usize, room: usize) -> usize {
    if LARGE_ROOMS[site].contains(&room) {
        8 + (site + room) % 3
    } else {
        4 + (site + room) % 2
    }
}

pub fn guard_count(chapter: usize, slot: usize, room: usize) -> usize {
    if room >= room_count(chapter, slot) - 1 {
        return 0;
    }
    legacy_guard_count(chapter * 3 + slot, legacy_room_index(chapter, slot, room))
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
    let room = legacy_room_index(chapter, slot, room);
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
    let chapter = site / 3;
    let slot = site % 3;
    let room = if slot == 2 {
        FINAL_ROUTES[chapter]
            .iter()
            .position(|&source| source == room)?
    } else {
        room
    };
    (index < guard_count(chapter, slot, room)).then_some((site, room, index))
}

// Front and rear packs keep separate approach and patrol space. Members are
// interleaved so rooms of eight, nine and ten have packs of 3/3/2, 3/3/3 and 4/3/3.
const HALL_POSTS: [(usize, [i32; 2]); 10] = [
    (0, [-11, -7]),
    (1, [8, -7]),
    (2, [-8, 2]),
    (0, [-7, -7]),
    (1, [12, -7]),
    (2, [-11, 2]),
    (0, [-10, -3]),
    (1, [10, -3]),
    (2, [-6, 3]),
    (0, [-9, -10]),
];
const ROOM_POSTS: [(usize, [i32; 2]); 5] = [
    (0, [-9, -5]),
    (1, [9, 5]),
    (0, [-6, -2]),
    (1, [6, 2]),
    (0, [-11, -1]),
];

fn formation(chapter: usize, slot: usize, room: usize, member: usize) -> (usize, [i32; 2]) {
    if guard_count(chapter, slot, room) >= 8 {
        HALL_POSTS[member]
    } else {
        ROOM_POSTS[member]
    }
}

/// Local displacements from a guard's own post. The same circuit lays out the
/// walkable village lane and drives both the leader and its surviving followers.
fn patrol_circuit(
    chapter: usize,
    slot: usize,
    variant: usize,
    room: usize,
    member: usize,
) -> Option<[[i32; 2]; 4]> {
    let (pack, _) = formation(chapter, slot, room, member);
    let count = guard_count(chapter, slot, room);
    let settlement = village(chapter, slot, variant);
    let pattern = chapter * 3 + slot + variant + room;
    let (width, depth) = if count >= 8 {
        match pack {
            2 => (17, 8),                                  // A long lap of the back aisle.
            0 if settlement || pattern % 3 == 0 => (6, 3), // Front rank inspects the entrance.
            _ => return None,
        }
    } else {
        // Keep a posted group opposite the patrol. In five-guard villages
        // the three-member pack walks, so a majority of residents have a route.
        let mobile_pack = if settlement && count == 5 {
            0
        } else {
            pattern % 2
        };
        if pack != mobile_pack {
            return None;
        }
        let side = if pack == 0 { 1 } else { -1 };
        (side * 5, side * (8 + (pattern % 3) as i32))
    };
    let mut circuit = [[0, 0], [width, 0], [width, depth], [0, depth]];
    if pattern % 2 != 0 {
        circuit[1..].reverse();
    }
    Some(circuit)
}

fn guard_ai(
    chapter: usize,
    slot: usize,
    variant: usize,
    room: usize,
    index: usize,
    origin: [i64; 3],
) -> SpawnAi {
    let Some(circuit) = patrol_circuit(chapter, slot, variant, room, index) else {
        return SpawnAi::Patrol { path: vec![origin] };
    };
    let [x, y, z] = origin;
    let path = circuit
        .into_iter()
        .map(|[dx, dy]| [x + (i64::from(dx) << 16), y + (i64::from(dy) << 16), z])
        .collect();
    // The first three unique member indices are also the pack numbers.
    let (leader, _) = formation(chapter, slot, room, index);
    if index == leader {
        SpawnAi::Patrol { path }
    } else {
        SpawnAi::DungeonFollower {
            leader: guard_id(chapter, slot, room, leader),
            path,
        }
    }
}

pub fn guard_offset(chapter: usize, slot: usize, room: usize, index: usize) -> [i32; 2] {
    formation(chapter, slot, room, index).1
}

/// Rotundas need separate flanking arcs. In a returned gallery, set the
/// sentries back from its inside corner so the long wing can draw them out.
fn layout_guard_offset(
    chapter: usize, slot: usize, variant: usize, room: usize, member: usize,
) -> [i32; 2] {
    let (pack, [x, y]) = formation(chapter, slot, room, member);
    let shape = halls::RoomShape::at(chapter * 3 + slot, variant, room);
    let flank = match (guard_count(chapter, slot, room), shape, pack) {
        (8.., halls::RoomShape::Ellipse, 0) => -2,
        (8.., halls::RoomShape::Ellipse, 1) => 2,
        (8.., halls::RoomShape::Elbow { toward: [1, -1], .. }, 1) => -4,
        // The cenote's posts overlook a narrow ledge along the sunken court.
        (8.., halls::RoomShape::Rectangle, 1) if (chapter, slot, variant) == (3, 1, 1) => -2,
        _ => 0,
    };
    match (chapter, slot, variant, room, pack) {
        // Clear the sightline around the processional chamber's offering tables.
        (1, 2, 1, 8, 1) => [x + flank - 1, y - 1],
        // Keep the first furnace patrols on the open side of the gallery piers.
        (5, 2, 0, 1, 1) => [x + flank - 3, y + 3],
        (5, 2, 1, 1, 0) => [x + flank + 2, y + 6],
        _ => [x + flank, y],
    }
}

/// The settlement's four outlying watches, separate from its original encounter rooms.
pub fn village_district(id: i64) -> Option<usize> {
    district_member(id).map(|(_, index)| index / district_patrols::PER_WARD)
}

pub fn guard_pack(id: i64) -> Option<(usize, usize, usize)> {
    if let Some((site, index)) = district_member(id) {
        let ward = index / district_patrols::PER_WARD;
        // Outer watches are isolated pulls and do not join the nearest inner pack.
        return Some((site, room_count(site / 3, site % 3) + ward, 0));
    }
    let (site, room, index) = guard_member(id)?;
    Some((site, room, formation(site / 3, site % 3, room, index).0))
}

/// Offset from the point guard on every leg. Using separate equally translated
/// tracks prevents a three-person patrol bunching into the same doorway.
pub fn patrol_formation_offset(follower: i64, leader: i64) -> Option<[i32; 2]> {
    if let Some((site, index)) = district_member(follower) {
        return district_patrols::formation_offset(site, index, leader);
    }
    let (site, room, member) = guard_member(follower)?;
    let (pack, offset) = formation(site / 3, site % 3, room, member);
    if leader != guard_id(site / 3, site % 3, room, pack) {
        return None;
    }
    let (_, front) = formation(site / 3, site % 3, room, pack);
    Some([offset[0] - front[0], offset[1] - front[1]])
}

pub fn guardian_room_site(id: i64) -> Option<(usize, usize)> {
    boss_site(id).or_else(|| attendants::member(id).map(|(site, _)| (site / 3, site % 3)))
}

/// Only inhabitants of ordinary encounter rooms count toward the guardian's kill requirement.
pub fn is_sentry(id: i64) -> bool {
    guard_member(id).is_some() || district_member(id).is_some()
}

pub fn actor_site(id: i64) -> Option<(usize, usize)> {
    guardian_room_site(id)
        .or_else(|| guard_member(id).map(|(site, _, _)| (site / 3, site % 3)))
        .or_else(|| district_member(id).map(|(site, _)| (site / 3, site % 3)))
        .or_else(|| pottery::site(id))
}

pub fn room_of(id: i64) -> Option<usize> {
    if let Some((chapter, slot)) = guardian_room_site(id) {
        return Some(room_count(chapter, slot) - 1);
    }
    guard_member(id).map(|(_, room, _)| room)
        .or_else(|| district_member(id).map(|(_, index)| index / district_patrols::PER_WARD))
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
        return Some((chapter * 3 + slot, sentry_count(chapter, slot) + attendants::SLOTS + DISTRICT_SLOTS));
    }
    if let Some((site, index)) = attendants::member(id) {
        return Some((site, sentry_count(site / 3, site % 3) + index));
    }
    if let Some((site, index)) = district_member(id) {
        return Some((site, sentry_count(site / 3, site % 3) + attendants::SLOTS + index));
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

/// The settlement's inhabitants use the same native appearance, equipment and
/// combat initialization as their kin in the rest of the world.
fn inhabitants(site: usize, variant: usize, theme: Theme) -> ([i32; 2], i32) {
    match (site, variant) {
        (1, 1) => ([0x04, 0x0b], 0x05), // timbercutters and their goblin chief
        (3, 0) => ([0x53, 0x54], 0x53), // oasis nomads
        (3, 3) => ([0x53, 0x54], 0x54), // monastery keepers and their prior
        (4, 3) => ([0x34, 0x2a], 0x34), // insectoid brood and sand horrors
        (4, 2) => ([0x11, 0x60], 0x75), // skeletons, zombies and the lich
        (6, 2) => ([0x02, 0x03], 0x03), // human border wardens
        (9, 2) => ([0x07, 0x08], 0x07), // lizardfolk river traders
        (11, 1) => ([0x00, 0x01], 0x01), // elven temple city
        (12, 2) => ([0x2c, 0x03], 0x2c), // harbour bandits
        (15, 1) => ([0x09, 0x0a], 0x09), // dwarven miners and forge master
        (15, 3) => ([0x0b, 0x0c], 0x0c), // orc bathhouse wardens
        (16, 3) => ([0x09, 0x0a], 0x70), // dwarven glassblowers and the kiln golem
        (17, 3) => ([0x61, 0x55], 0x6e), // vampires and imps attend the cathedral demon
        _ => (theme.guards, theme.boss),
    }
}

fn initialize_resident(world: &mut World, s: &mut Spawn, chapter: usize, boss: bool) {
    world.init_appearance(s);
    world.init_creature(s);
    if boss {
        // Keep the native boss roll and species moves (including the lich's summons).
        // Give each guardian a second, distinct attack from the native boss pool.
        let preferred = match s.f30 as u8 {
            2 | 4 => 0x5d, // ranger or rogue: native charge
            3 => 0x59,     // mage: spell field
            _ => 0x56,     // warrior or beast: cyclone
        };
        if !s.v10ac.contains(&preferred) {
            s.v10ac.push(preferred);
        }
        if s.v10ac.iter().all(|&mode| mode == preferred) {
            s.v10ac.push(if preferred == 0x5d { 0x56 } else { 0x5d });
        }
    }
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
    // Strengthen dungeon guardians without raising their level or their equipment drops.
    if boss {
        s.f_f58 *= 1.5; // base health
        s.f_f60 *= 1.5; // innate physical and magic power
    }
    s.f_f64 = s.f_f64.min(if boss { 2.5 } else { 1.5 });
    s.f_f68 = s.f_f68.min(if boss { 2.5 } else { 1.5 });
}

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
        0..=1 => grass_variants::rooms(site, variant),
        3..=8 => sand_ice::rooms(site, variant),
        9..=14 => jungle_ocean::rooms(site, variant),
        15..=17 => lavalands::rooms(site, variant),
        _ => unreachable!(),
    }
}

const GRASSLANDS_SIZES: [[i32; 2]; 3] = [[71, 94], [105, 107], [116, 116]];
const GRASSLANDS_ROOMS: [usize; 2] = [4, 9];

/// Whether the site uses architectural barriers to guide the approach through its rooms.
pub fn guided_route(chapter: usize, slot: usize, variant: usize) -> bool {
    routes::style(chapter * 3 + slot, variant).is_some()
}

/// Settlement defenders spawn on arrival. All other guardians wait for their vault to open.
pub fn guardian_open_on_arrival(chapter: usize, slot: usize, variant: usize) -> bool {
    village(chapter, slot, variant)
}

/// Settlements have an exposed defender at their centre from the first visit.
pub const fn village(chapter: usize, slot: usize, variant: usize) -> bool {
    matches!((chapter, slot, variant),
        (0, 1, 1) | (1, 0, 0) | (1, 1, 2) | (2, 0, 2) |
        (3, 0, 2) | (3, 2, 1) | (4, 0, 2) | (5, 0, 1))
}

/// Half-extents of the full landmark, in blocks from the central map pin.
pub fn footprint(chapter: usize, slot: usize, variant: usize) -> [i32; 2] {
    let core = core_footprint(chapter, slot, variant);
    if village(chapter, slot, variant) {
        core.map(|r| r * 2)
    } else {
        core
    }
}

/// Four ward plazas between the old central streets and the expanded village edge.
pub fn district_center(chapter: usize, slot: usize, variant: usize, ward: usize) -> [i32; 2] {
    let [w, h] = core_footprint(chapter, slot, variant);
    [
        [0, -3 * h / 2],
        [3 * w / 2, 0],
        [0, 3 * h / 2],
        [-3 * w / 2, 0],
    ][ward]
}

pub fn core_footprint(chapter: usize, slot: usize, variant: usize) -> [i32; 2] {
    let site = chapter * 3 + slot;
    let bounds = match site {
        0..=2 if variant == 0 => GRASSLANDS_SIZES[slot],
        0..=2 => grass_variants::extent(site, variant),
        3..=8 => sand_ice::extent(site),
        9..=14 => jungle_ocean::extent(site),
        15..=17 => lavalands::extent(site),
        _ => unreachable!(),
    };
    if chapter == 0 || site == 13 { bounds } else { bounds.map(|r| (r + 10).min(120)) }
}

pub fn entrance_offset(chapter: usize, slot: usize, variant: usize) -> i32 {
    core_footprint(chapter, slot, variant)[1] + 2
}

// Each index points into the previous edition's route. The final station is
// always its guardian. These tables also carry visits and kills into the new rooms.
const FINAL_ROUTES: [&[usize]; 6] = [
    &[0, 2, 3, 5, 7, 8, 10, 12, 14, 15],
    &[0, 2, 4, 5, 7, 9, 10, 12, 14, 15],
    &[0, 1, 3, 5, 6, 8, 10, 11, 12],
    &[0, 1, 3, 4, 6, 7, 9, 10, 11],
    &[0, 1, 3, 4, 6, 7, 9, 10],
    &[0, 1, 3, 4, 6, 7],
];

pub fn legacy_room_count(chapter: usize, slot: usize) -> usize {
    if slot == 2 {
        return [16, 16, 13, 12, 11, 8][chapter];
    }
    if chapter == 0 { GRASSLANDS_ROOMS[slot] } else { regional_rooms(chapter * 3 + slot, 0).len() }
}

pub fn room_count(chapter: usize, slot: usize) -> usize {
    if slot == 2 { FINAL_ROUTES[chapter].len() } else { legacy_room_count(chapter, slot) }
}

pub fn legacy_room_index(chapter: usize, slot: usize, room: usize) -> usize {
    if slot == 2 { FINAL_ROUTES[chapter][room] } else { room }
}

fn station(chapter: usize, slot: usize, variant: usize, room: usize) -> [i32; 3] {
    if (chapter, slot) == (0, 2) {
        castle_plan::station(variant, room)
    } else if chapter == 0 && variant == 0 {
        let [x, y] = grasslands_center(slot, room);
        [x, y, 0]
    } else {
        let authored = if chapter == 0 { room } else { legacy_room_index(chapter, slot, room) };
        regional_rooms(chapter * 3 + slot, variant)[authored]
    }
}

/// The first room placed by the hall planner is the guardian's. Its horizontal
/// position is fixed by the seed even while this zone is unloaded. A built site
/// supplies the exact foundation elevation after fitting its rooms to the terrain.
pub fn guardian_position(world: &World, d: &crate::campaign::Dungeon) -> [i64; 3] {
    let at = world.zone(d.zone[0], d.zone[1])
        .and_then(|z| z.campaign_site.as_deref())
        .filter(|g| g.site == (d.chapter, d.slot))
        .map(|g| g.gate_center)
        .unwrap_or_else(|| {
            let anchor = station(d.chapter, d.slot, d.variant, room_count(d.chapter, d.slot) - 1);
            let plan = crate::campaign::foundation(world.seeds.seed(), d.zone[0], d.zone[1])
                .expect("a campaign dungeon has a surveyed foundation");
            let [x, y, z] = if village(d.chapter, d.slot, d.variant) {
                anchor
            } else {
                halls::guardian_center(anchor, plan.half_size)
            };
            let [cx, cy] = d.center();
            let floor = if (d.chapter, d.slot) == (4, 1) { 10 } else { plan.floor_at(x, y) };
            [cx + x, cy + y, floor + z]
        });
    [(i64::from(at[0]) << 16) + 32768, (i64::from(at[1]) << 16) + 32768,
     i64::from(at[2] + 1) << 16]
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
    dx.abs() <= w && dy.abs() <= h
        || dx.abs() <= 6 && (-entrance_offset(chapter, slot, dungeon.variant)..-h).contains(&dy)
}

/// Town streets can reach into neighbouring zones. Other dungeons retain their
/// single-zone activation area, including the approach to an underground entrance.
pub fn visiting(dungeon: &crate::campaign::Dungeon, pos: [i64; 3]) -> bool {
    if village(dungeon.chapter, dungeon.slot, dungeon.variant) {
        contains(dungeon, dungeon.chapter, dungeon.slot, (pos[0] >> 16) as i32, (pos[1] >> 16) as i32)
    } else {
        [(pos[0] >> 24) as i32, (pos[1] >> 24) as i32] == dungeon.zone
    }
}

fn hull_width(y: i32) -> i32 {
    55 - (y.abs() - 59).max(0) * 4 / 5
}

// The medium compounds turn through a ring before entering their central hall.
const MEDIUM_ROUTE: [i32; 9] = [1, 0, 3, 6, 7, 8, 5, 2, 4];
const TOWER_ROUTE: [[i32; 2]; 4] = [[0, -70], [-42, -24], [7, 21], [29, 67]];

fn grasslands_center(slot: usize, room: usize) -> [i32; 2] {
    match slot {
        0 => TOWER_ROUTE[room],
        1 => {
            let n = MEDIUM_ROUTE[room];
            [(n % 3 - 1) * 63, (n / 3 - 1) * 61]
        }
        _ => unreachable!("castle stations use the castle plan"),
    }
}

struct Builder<'a> {
    zone: &'a mut Zone,
    x: i32,
    y: i32,
    floor: i32,
    t: Theme,
    marked: Option<Vec<u64>>,
    buried_cuts: Vec<routes::BuriedCut>,
    /// The encounter planner supplies the roads and portals for this landmark.
    planned_routes: bool,
    lots: Vec<contour::Lot>,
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
        // A native column can extend high over its riverbed (water, air or
        // canopy). Resizing it does not fill the gap under a raised building lot.
        let fill = self.t.wall;
        let mut below = c.blocks[..len - 1].iter_mut().rev();
        for b in below.by_ref().take(3) {
            *b = fill;
        }
        if cap[3] & 31 != 2 {
            for b in below.take_while(|b| matches!(b[3] & 31, 0 | 2 | 7 | 8)) {
                *b = fill;
            }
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
        self.level_lot([x, y], [r + 2, r + 2]);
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

    fn elf_lookout(&mut self) {
        let [x, y] = grasslands_center(0, 3);
        let t = self.t;
        // An open timber ground storey houses the final sentry. A switchback
        // climbs the interior wall to the watch platform and vaulted green cap.
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                self.slab(
                    [x + sx * 10 - 1, y + sy * 10 - 1, 1],
                    [x + sx * 10 + 1, y + sy * 10 + 1, 31],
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

    /// The common room builder supplies the floor, defensive walls and working doors.
    /// Roof the garrisons above that open fighting space; the open wards
    /// get corner lights and standards instead.
    fn grasslands_hall(&mut self, slot: usize, room: usize, roof: Roof) {
        let [cx, cy] = grasslands_center(slot, room);
        let boss = room + 1 == GRASSLANDS_ROOMS[slot];
        let (w, l): (i32, i32) = if boss { (18, 18) }
            else if slot == 0 { (17, 16) } else { (24, 23) };
        let t = self.t;
        let height = if boss { 17 } else { 13 };
        if !matches!(roof, Roof::Court) { self.level_lot([cx, cy], [w, l]); }
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let (x,y) = (cx + sx*w, cy + sy*l);
                self.slab([x, y, 1], [x, y, 8], t.wall);
                self.put(x, y, 9, t.light);
            }
        }
        if matches!(roof, Roof::Court) { return; }
        for dx in -w..=w {
            for dy in -l..=l {
                let (x,y) = (cx + dx, cy + dy);
                let side = dx.abs() == w;
                let end = dy.abs() == l;
                let top = height + (w - dx.abs()) / 2;
                if side || end {
                    let along = if side { dy } else { dx };
                    for z in 8..=if end { top } else { height } {
                        if (9..=11).contains(&z) && along.rem_euclid(7) < 3 {
                            continue; // Clerestory openings sit above the doors.
                        }
                        self.put(x,y,z, if z==height { t.trim } else { t.wall });
                    }
                }
                let planks = crate::surface::Finish::Planks;
                self.put(x, y, top, planks.apply(shade(t.accent, (dy.div_euclid(3).rem_euclid(3)*3) as i16)));
            }
        }
        if !boss {
            self.crown_garrison(slot, room, [cx,cy], [w,l], height, roof);
        }
    }

    fn path(&mut self, a: [i32; 2], b: [i32; 2]) {
        if self.planned_routes {
            return;
        }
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
        self.curtain_wall([w, h], timber);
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
        self.level_lot([0, -h + 5], [19, 9]);
        self.gatehouse_entrance(h, timber);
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
                self.slab([x, y, z], [x, y, z + 1], crate::surface::Finish::Sandstone.apply(cap));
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
        for y in -105i32..=104 {
            let r = hull_width(y);
            for x in -r..=r {
                self.put(x, y, 0, shade(t.trim, if x % 4 == 0 { -16 } else { 2 }));
                if x.abs() == r || y == 104 {
                    self.slab([x, y, 1], [x, y, 4], t.wall);
                    self.put(x, y, 5, t.trim);
                }
            }
            // The lower gun deck runs from bow to stern beneath the fighting
            // deck. Twin open companionways lead to the lit cabins and bunks.
            let inner = r - 5;
            for x in -inner..=inner {
                self.put(x, y, -10, shade(t.trim, if x % 4 == 0 { -16 } else { 2 }));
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
                for depth in 1..=10 {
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
                self.slab([x - 2, y + k, -10], [x + 2, y + k, -k.min(10)], t.trim);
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
            let roofed = if slot == 0 { boss || i == 1 } else { i % 3 == 0 };
            let style = if roofed { Gable } else { Court };
            if slot != 0 || !boss {
                self.grasslands_hall(slot, i, style);
            }
            let [x, y] = grasslands_center(slot, i);
            let edge = if slot == 0 { 15 } else { 23 };
            for side in [-1, 1] {
                let xx = x + edge * side;
                self.slab([xx - 1, y + 3, 1], [xx + 1, y + 6, 2], t.wall);
                self.beam([xx, y + 2, 3], [xx, y + 5, 7], 0, t.accent);
            }
        }
        if slot == 0 {
            self.elf_lookout();
        } else {
            self.enclosure(slot, true);
            for s in [-1, 1] {
                // The flank towers flank the turn between wards. The enlarged
                // west fighting yard reaches x = -95 at the old tower site.
                self.tower(s * 97, 32, 6, 24, Gable);
            }
        }
    }
}

/// The exposed terrain surface, ignoring tree canopy, air and water. At sea a
/// swimming player can step out onto the first course of the landing.
fn surface(zone: &Zone, x: i32, y: i32) -> i32 {
    terrain_surface(zone, x, y).max(0)
}

fn terrain_surface(zone: &Zone, x: i32, y: i32) -> i32 {
    let col = zone.column(x, y);
    let last = col.blocks.iter().rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8));
    col.height + last.map_or(-1, |i| i as i32)
}

pub(crate) fn install(world: &mut World, zone: &mut Zone, site_plan: &crate::campaign::Foundation) {
    let seed = world.seeds.seed();
    let [sx, sy] = site_plan.zone;
    let Some((chapter, slot)) = dungeon_at(seed, sx, sy) else { return };
    let dungeon = chapters(seed)[chapter].dungeons[slot];
    let site = chapter * 3 + slot;
    let t = THEMES[site];
    let (guards, guardian) = inhabitants(site, dungeon.variant, t);
    let [cx, cy] = dungeon.center();
    let [w, h] = site_plan.half_size;
    let ship = site == 13;
    let fishery = (site, dungeon.variant) == (12, 3);
    let keep = site == 2 && matches!(dungeon.variant, 0 | 3);
    let floor = if ship { 10 } else { site_plan.floor };
    let native_fragments = supports::native_fragments(zone,dungeon);
    if [zone.x, zone.y] != site_plan.zone {
        let native_props = landscape::driveway(zone, &dungeon, site_plan, zone.props.len());
        outskirts::install(world, zone, &dungeon, site_plan, native_props);
        if zone.campaign_site.is_some() {
            supports::complete(zone,dungeon,&native_fragments, |_| false);
            restore_previous_rooms(world, zone, site);
        }
        return;
    }
    let approach_y = h + 36.min(126 - w.max(h)).max(1);
    let lead = surface(zone, cx, cy - approach_y);
    let settlement = village(chapter, slot, dungeon.variant);
    let caravanserai = (site, dungeon.variant) == (3, 2);
    let approach_radius = if settlement || caravanserai { 5 } else { 6 };
    let inside = |x: i64, y: i64| {
        let dx = (x >> 16) as i32 - cx;
        let dy = (y >> 16) as i32 - cy;
        if dx.abs() <= approach_radius && (-approach_y..-h).contains(&dy) {
            return true;
        }
        if keep {
            // Wildflowers, grasses and native residents can still occupy the
            // unbuilt hillside where a range steps back from the site boundary.
            return castle_plan::foundation_distance(dungeon.variant, dx, dy) <= 3.;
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
        if !site_plan.follows_terrain() && !fishery && inside(*x, y) {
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
    if !site_plan.follows_terrain() && !fishery {
        zone.props.retain(|p| !inside(p.x, p.y));
    }

    let native_statics = zone.statics.len();
    let mut native_props = zone.props.len();
    let native_land = site_plan.follows_terrain().then(|| zone.columns.clone());
    let shore = fishery.then(|| landscape::remember_shore(zone, [w, h]));
    let verges = if !ship && !fishery && !keep && native_land.is_none() { landscape::remember_verges(zone,[w,h]) } else { Vec::new() };
    let mut build = Builder {
        zone,
        x: cx,
        y: cy,
        floor,
        t,
        marked: None,
        buried_cuts: Vec::new(),
        planned_routes: guided_route(chapter, slot, dungeon.variant) && !caravanserai,
        lots: Vec::new(),
    };
    // The keep and abbey already stand on soil fitted to each occupied range.
    // Flattening the full survey rectangle here would cut off those slopes.
    if !ship && !keep {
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
        // Reconcile any native features written into the surveyed berth after the terrain pass.
        harbour_bed::dredge(build.zone, [cx, cy], [w, h], floor);
    }
    // The boarding plank starts at water level. On land the ramp meets the
    // actual untouched column at its foot, including on a mountain slope.
    let ramp_height = |y: i32| {
        lead + (floor - lead) * (y + approach_y).min(approach_y - h) / (approach_y - h)
    };
    // Leave water alongside the low end of a boarding plank. At a cut
    // shoreline swimmers come in from the berth through these side channels.
    let ramp_radius = |y: i32| {
        approach_radius - i32::from(ship && y < -entrance_offset(chapter, slot, dungeon.variant) - 6)
    };
    for y in -approach_y..=if ship { -90 } else { -h + 3 } {
        let top = ramp_height(y);
        let radius = ramp_radius(y);
        for x in -radius..=radius {
            if ship {
                build.put(x, y, top - floor, t.trim);
            } else {
                build.grade(x, y, top, t.trim);
            }
        }
    }
    build.marked = Some(vec![0u64; 1024]);
    if site == 2 {
        castle_plan::landscape(&mut build, dungeon.variant);
    } else if chapter == 0 && dungeon.variant == 0 {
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
            0..=1 => grass_variants::build(&mut build, site, variant),
            3..=8 => sand_ice::build(&mut build, site, variant),
            9..=14 => jungle_ocean::build(&mut build, site, variant),
            15..=17 => lavalands::build(&mut build, site, variant),
            _ => unreachable!(),
        }
    }

    let rng = world.rng;
    world.rng.seed((0x6b72_0000 + site) as u32);
    let count = room_count(chapter, slot);
    let anchors: Vec<[i32; 3]> = (0..count)
        .map(|room| station(chapter, slot, dungeon.variant, room))
        .collect();
    let mut entrance_path = Vec::new();
    let mut passages = None;
    let mut castle_lanes = std::collections::HashSet::new();
    let halls = if settlement {
        // Streets, bridges, porches and the central square were laid by the village
        // builder. Reserve just the residents' actual patrols on those surfaces.
        halls::village_stations(&mut build, chapter, slot, dungeon.variant, &anchors)
    } else if site == 2 {
        let (plan, path) = castle_plan::build(&mut build, dungeon.variant, &mut castle_lanes);
        entrance_path = path;
        plan
    } else {
        let mut plan = halls::plan(chapter, slot, dungeon.variant, &anchors, [w, h]);
        if (site, dungeon.variant) == (3, 3) {
            sand_ice::monastery::terraces(&mut build, &plan);
        }
        let entrance_y = -entrance_offset(chapter, slot, dungeon.variant);
        if (site, dungeon.variant) == (1, 2) {
            grass_variants::quarry_benches(&mut build, &plan);
        }
        let entry_z = surface(build.zone, cx, cy + entrance_y) - floor;
        (entrance_path, passages) = build.link_halls(
            &mut plan,
            [0, entrance_y, entry_z],
            site,
            dungeon.variant,
        );
        for (room, hall) in plan[..count - 1].iter().enumerate() {
            build.ordinary_hall(site, dungeon.variant, room, hall);
        }
        plan
    };
    let mut stations: Vec<_> = halls.iter().map(|hall| hall.center).collect();
    let guardian_doors = halls[count - 1].doors;
    if !settlement {
        build.guardian_chamber(chapter, slot, dungeon.variant, &stations, guardian_doors);
        if chapter > 0 {
            region_decor::guardian_facade(
                &mut build,
                site,
                dungeon.variant,
                stations[count - 1],
                gate::RADIUS,
                guardian_doors,
            );
        }
    }
    let reserved = passages.as_ref().map_or(castle_lanes, routes::Passages::footprint);
    let treasury = if guided_route(chapter, slot, dungeon.variant) {
        treasury::plan(dungeon, &halls, &reserved, [w, h])
    } else {
        None
    };
    for (room, hall) in halls.iter().enumerate() {
        let branch = treasury.filter(|branch| branch.room == room);
        build.furnish_hall(site, dungeon.variant, room, hall, room + 1 == count, branch);
    }
    if site == 2 {
        castle_plan::upper_works(&mut build, dungeon.variant, &halls);
    } else if !settlement {
        build.clear_hall_thresholds(site, dungeon.variant, &halls);
        portals::frame_passages(&mut build, &halls, site, dungeon.variant);
        if (site, dungeon.variant) == (3, 3) {
            sand_ice::monastery::chapels(&mut build, &halls);
        }
    }
    if let Some(passages) = passages {
        passages.finish(&mut build, &halls, site, dungeon.variant);
    }
    if (site == 0 && dungeon.variant == 0) || (site == 1 && !settlement) {
        // Hall thresholds, stockade passages and treasury plots must be known
        // before planting. Clearing a path through a mature fir cuts off its trunk.
        grass_variants::woodland_fringe(&mut build, slot, dungeon.variant, treasury);
    }
    if ship {
        // The first deck landing splays out from the signed entrance. Refit its
        // seaward half to the boarding plank so swimmers can climb each tread.
        let pin_y = -entrance_offset(chapter, slot, dungeon.variant);
        for y in -approach_y..=pin_y {
            let z = ramp_height(y) - floor;
            let radius = ramp_radius(y);
            build.slab([-radius, y, z], [radius, y, z], t.trim);
            build.slab([-radius, y, z + 1], [radius, y, z + 9], crate::zone::AIR_BLOCK);
        }
    }
    match (site, dungeon.variant) {
        (16, 0) => lavalands::finish_mine_drift(&mut build, &halls),
        (16, 1) => lavalands::cut_track_beds(&mut build, &halls),
        (17, 3) => lavalands::finish_aisles(&mut build, &halls),
        _ => {}
    }
    if let Some(native) = native_land {
        for (room, hall) in halls.iter().enumerate() {
            let [x, y, _] = hall.center;
            let radii = if settlement {
                if room + 1 == count {
                    [3, 3]
                } else {
                    [14, 13]
                }
            } else {
                hall.radii
            };
            build.level_lot([x, y], radii);
        }
        native_props = build.drape(
            native, |x, y| site_plan.floor_at(x, y) - floor,
            [w, h], native_props, native_statics, &mut stations,
        );
        if settlement {
            let inner = -h + 14;
            let street = surface(build.zone, cx, cy + inner).max(site_plan.floor_at(0, inner) - 4);
            build.stitch_approach(inner, street, 3);
        } else {
            // Surveying a hillside can add its own elevation change to a stair.
            // Refit the signed approach and existing path to the first actual
            // doorway so a one-block tread never becomes a two-block obstacle.
            let y = -entrance_offset(chapter, slot, dungeon.variant);
            let top = site_plan.floor_at(0, y).max(0);
            build.stitch_approach(y, top, if caravanserai { 3 } else { approach_radius });
            build.refit_entrance_lane(&entrance_path, top - floor, stations[0][2], site, dungeon.variant);
        }
    }
    if let (Some(shore), Some(marks)) = (shore, build.marked.as_deref()) {
        let shifts = landscape::restore_shore(build.zone, marks, shore, floor);
        native_props = contour::fit_native(build.zone, marks, &shifts, native_props, native_statics);
    }
    for (room, &[rx, ry, rz]) in stations.iter().enumerate() {
        let boss_room = room + 1 == count;
        let members = if boss_room {
            1 + attendant_count(chapter, slot, dungeon.variant)
        } else {
            guard_count(chapter, slot, room)
        };
        for n in 0..members {
            let boss = boss_room && n == 0;
            let [dx, dy] = if boss {
                [0, 0]
            } else if boss_room {
                let Some(post) = attendants::post(&build, [rx, ry, rz], n - 1) else { continue };
                post
            } else {
                layout_guard_offset(chapter, slot, dungeon.variant, room, n)
            };
            let (lx, ly) = (rx + dx, ry + dy);
            let x = (i64::from(cx + lx) << 16) + 32768;
            let y = (i64::from(cy + ly) << 16) + 32768;
            let z = i64::from(floor + rz + 1) << 16;
            let id = if boss {
                boss_id(chapter, slot)
            } else if boss_room {
                attendants::id(chapter, slot, n - 1)
            } else {
                guard_id(chapter, slot, room, n)
            };
            let mut s = Spawn {
                x,
                y,
                z,
                entity_type: if boss { guardian } else { guards[n % 2] },
                level: dungeon.level,
                // No native mission reroll flag. These actors keep the advertised level.
                f38: [0, NEVER_KILLED, 0, 0, id as u32, (id >> 32) as u32],
                ai: Some(if boss {
                    SpawnAi::Combat
                } else if boss_room {
                    SpawnAi::Patrol { path: vec![[x, y, z]] }
                } else {
                    guard_ai(chapter, slot, dungeon.variant, room, n, [x, y, z])
                }),
                ..Spawn::NEW
            };
            if boss {
                s.appearance.flags |= 0x200;
                s.b10e8 = 1;
            }
            initialize_resident(world, &mut s, chapter, boss);
            if boss {
                let reward = crate::dungeon::loot_item(&mut world.rng, dungeon.level, 2);
                s.inventory.add_item(reward, -1);
            }
            build.zone.spawns.push(s);
        }
    }
    if let Some(marks) = build.marked.as_deref() {
        landscape::restore_verges(build.zone, marks, verges, floor);
    }
    let treasure_branch = treasury.map(|branch| {
        branch.build(
            &mut build, dungeon, stations[branch.room][2], native_statics, native_props,
        )
    });
    build.finish_site(chapter, slot, &stations, native_statics);
    let geometry = build.zone.campaign_site.as_mut().unwrap();
    geometry.doors = guardian_doors;
    geometry.variant = dungeon.variant;
    geometry.radii = halls.iter().map(|hall| hall.radii).collect();
    geometry.village = settlement;
    geometry.treasure_branch = treasure_branch;
    treasure::install(&mut build, seed, dungeon);
    pottery::install(world, &mut build, dungeon);
    world.rng = rng;
    let native_props = landscape::driveway(zone, &dungeon, site_plan, native_props);
    outskirts::install(world, zone, &dungeon, site_plan, native_props);
    supports::complete(zone, dungeon, &native_fragments, |p| {
        reserved.contains(&p) || treasury.is_some_and(|wing| wing.reserves(p,[1,1]))
    });
    set_boss_gate(zone, world.visible_dungeon_access().is_open(chapter, slot));
    // Restore only the authored encounter records from the old site's save.
    // The new zone's own blob, if present, is applied after generation and wins.
    restore_previous_rooms(world, zone, site);
}

pub(super) fn restore_previous_rooms(world: &World, zone: &mut Zone, site: usize) {
    if world.has_name {
        if let Some(snapshot) = world.saved_blob(&inland_site_key(site))
            && load_rooms(zone, &snapshot)
        {
            treasure::load_site(zone, &snapshot, world.seeds.seed());
            zone.dirty = true;
            return;
        }
        let snapshot = world.saved_blob(&surveyed_room_key(site))
            .or_else(|| world.saved_blob(&landmark_room_key(site)))
            .or_else(|| world.saved_blob(&relocated_room_key(site))).or_else(|| {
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
const PREVIOUS_PACK_TRAILER: &[u8; 8] = b"CWROOM04";
const HALL_TRAILER: &[u8; 8] = b"CWROOM05";
const ATTENDANT_TRAILER: &[u8; 8] = b"CWROOM06";
const TRAILER_MAGIC: &[u8; 8] = b"CWROOM07";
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

fn surveyed_room_key(site: usize) -> String {
    format!("expedition_survey_v6_{site}")
}

pub(crate) fn inland_site_key(site: usize) -> String {
    format!("expedition_river_survey_{site}")
}

/// Move only the tagged encounter and loot records. Ordinary changes to the
/// terrain, ground items and native actors belong to the original location.
pub(crate) fn relocate_inland_sites(db: &cw_formats::SaveDb, seed: i32) -> cw_formats::Result<()> {
    const DONE: &str = "expedition_v7_river_survey";
    if db.get(DONE)?.is_some() { return Ok(()); }
    db.batch(|db| {
        for (site, [x, y]) in crate::campaign::river_relocations(seed) {
            if let Some(blob) = db.get(&crate::save::zone_key(x, y))?
                && let Some((roster, _)) = room_record(&blob, site)
            {
                let prefix = &blob[..blob.len() - roster.len()];
                let mut snapshot = treasure::loot_trailer(prefix, site).unwrap_or_default().to_vec();
                snapshot.extend_from_slice(roster);
                db.put(&inland_site_key(site), &snapshot)?;
            }
        }
        db.put(DONE, &[1])
    })
}

/// If wider streets or a dry entrance move a map pin, preserve its old roster before
/// another zone save can replace it. Visited rooms and discovery are already keyed
/// by expedition, independent of the old map coordinates.
pub(crate) fn relocate_surveyed_rooms(db: &cw_formats::SaveDb, seed: i32) -> cw_formats::Result<()> {
    const DONE: &str = "expedition_v6_survey";
    if db.get(DONE)?.is_some() { return Ok(()); }
    db.batch(|db| {
        for (site, [x, y]) in crate::campaign::moved_sites(seed) {
            if let Some(blob) = db.get(&crate::save::zone_key(x, y))?
                && let Some((roster, _)) = room_record(&blob, site) {
                db.put(&surveyed_room_key(site), roster)?;
            }
        }
        db.put(DONE, &[1])
    })
}

fn landmark_room_key(site: usize) -> String {
    format!("expedition_rooms_v5_{site}")
}

/// Take a copy of each old roster before its zone can be revisited and saved
/// as wilderness. Saving the current site's own roster subsequently takes precedence.
pub(crate) fn relocate_landmark_rooms(db: &cw_formats::SaveDb, seed: i32) -> cw_formats::Result<()> {
    const DONE: &str = "expedition_landmark_layout";
    if db.get(DONE)?.is_some() { return Ok(()); }
    db.batch(|db| {
        for site in 0..18 {
            let [x, y] = crate::campaign::regional_dungeon_zone(seed, site / 3, site % 3);
            if let Some(blob) = db.get(&crate::save::zone_key(x, y))?
                && let Some((record, _)) = room_record(&blob, site)
            {
                db.put(&landmark_room_key(site), record)?;
            }
        }
        db.put(DONE, &[1])
    })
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
pub(crate) fn room_record(blob: &[u8], site: usize) -> Option<(&[u8], &[u8])> {
    if let Some(body) = blob
        .strip_suffix(TRAILER_MAGIC)
        .or_else(|| blob.strip_suffix(ATTENDANT_TRAILER))
        .or_else(|| blob.strip_suffix(HALL_TRAILER))
        .or_else(|| blob.strip_suffix(PREVIOUS_PACK_TRAILER))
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
    let rows = sentry_count(site / 3, site % 3) + attendants::SLOTS + DISTRICT_SLOTS + 1;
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
    let districts = blob.ends_with(TRAILER_MAGIC);
    let attendants = districts || blob.ends_with(ATTENDANT_TRAILER);
    let additional_rows = usize::from(districts) * DISTRICT_SLOTS + usize::from(attendants) * attendants::SLOTS;
    let last = words.len() / 8 - 1;
    let Some(old_guards) = last.checked_sub(additional_rows) else {
        return false;
    };
    let guardian = &words[last * 8..];
    let finished = guardian[4..8] != NEVER_KILLED.to_le_bytes();
    let (chapter, slot) = (site / 3, site % 3);
    let previous_packs = blob.ends_with(PREVIOUS_PACK_TRAILER);
    let paired = !previous_packs && !attendants && !blob.ends_with(HALL_TRAILER);
    let mut offsets = vec![0];
    if previous_packs {
        for r in 0..legacy_room_count(chapter, slot) - 1 {
            offsets.push(offsets[r] + legacy_guard_count(site, r));
        }
        if offsets.last() != Some(&old_guards) {
            return false;
        }
    } else if !paired && old_guards != sentry_count(chapter, slot) {
        return false;
    }
    let mut visits = 0;
    for s in &mut zone.spawns {
        let id = s.id();
        if boss_site(id) == Some((chapter, slot)) {
            s.f38[0] = u32::from_le_bytes(guardian[..4].try_into().unwrap());
            s.f38[1] = u32::from_le_bytes(guardian[4..8].try_into().unwrap());
            continue;
        }
        // Each shard restores only its own residents by their site-wide identities.
        let extra = attendants::member(id).map(|(s, i)| (s, i, attendants))
            .or_else(|| district_member(id).map(|(s, i)| (s, attendants::SLOTS + i, districts)));
        if let Some((j, index, has_record)) = extra {
            if j == site {
                let saved = if has_record {
                    let row = old_guards + index;
                    Some(&words[row * 8..row * 8 + 8])
                } else {
                    // An already-defeated household stays defeated after upgrading.
                    finished.then_some(guardian)
                };
                s.f38[..2].copy_from_slice(&saved.map_or([0, NEVER_KILLED], |pair| [
                    u32::from_le_bytes(pair[..4].try_into().unwrap()),
                    u32::from_le_bytes(pair[4..8].try_into().unwrap()),
                ]));
            }
            continue;
        }
        let Some((j, room, index)) = guard_member(id) else {
            continue;
        };
        if j != site {
            continue;
        }
        let source_room = legacy_room_index(chapter, slot, room);
        let row = if paired {
            source_room * 2 + index.min(1)
        } else if previous_packs {
            offsets[source_room] + index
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
    if previous_packs && slot == 2 {
        // Some wings became corridors. Keep the kills belonging to surviving
        // rooms, then carry over enough of the retired patrols' kills to keep
        // the player's fraction of the garrison (and an earned half-clear).
        let old_roster = &words[..old_guards * 8];
        let was_killed = |entry: &&[u8]| entry[4..8] != NEVER_KILLED.to_le_bytes();
        let killed = old_roster.chunks_exact(8).filter(was_killed).count();
        let total = sentry_count(chapter, slot);
        let mut goal = killed * total / old_guards;
        if killed >= old_guards.div_ceil(2) {
            goal = goal.max(total.div_ceil(2));
        }
        let extra = goal.saturating_sub(defeated_sentries(zone, chapter, slot));
        let mut retired = offsets
            .windows(2)
            .enumerate()
            .filter(|(old_room, _)| !FINAL_ROUTES[chapter].contains(old_room))
            .flat_map(|(_, row)| old_roster[row[0] * 8..row[1] * 8].chunks_exact(8))
            .filter(was_killed);
        for s in zone
            .spawns
            .iter_mut()
            .filter(|s| {
                s.f38[1] == NEVER_KILLED && guard_member(s.id()).is_some_and(|(j, _, _)| j == site)
            })
            .take(extra)
        {
            let Some(entry) = retired.next() else { break };
            s.f38[0] = u32::from_le_bytes(entry[..4].try_into().unwrap());
            s.f38[1] = u32::from_le_bytes(entry[4..8].try_into().unwrap());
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

    #[test]
    fn all_guardian_layouts_keep_species_skills_and_have_two_different_specials() {
        let mut world = World::new(26879);
        let mut native_world = World::new(26879);
        let regions = chapters(26879);
        for (site, &theme) in THEMES.iter().enumerate() {
            for variant in 0..4 {
                let (chapter, slot) = (site / 3, site % 3);
                let (_, species) = inhabitants(site, variant, theme);
                let mut guardian = actor(boss_id(chapter, slot));
                guardian.entity_type = species;
                guardian.level = regions[chapter].dungeons[slot].level;
                guardian.appearance.flags |= 0x200;
                guardian.b10e8 = 1;
                let mut native = guardian.clone();
                native_world.init_appearance(&mut native);
                native_world.init_creature(&mut native);
                initialize_resident(&mut world, &mut guardian, chapter, true);
                assert_eq!(guardian.f_f58, 645.0 + 22.5 * chapter as f32);
                let has_weapon = guardian.equipment[6..=7].iter().any(|w| w.item_type == 3);
                let innate = if has_weapon || guardian.appearance.flags & 0x18 != 0 { 2.4 } else { 8.25 };
                assert_eq!(guardian.f_f60, innate);
                assert!(guardian.v10ac.starts_with(&native.v10ac));
                assert!(guardian.v10ac.iter().any(|&mode| mode != guardian.v10ac[0]),
                    "site {site}/{variant}: {:?}", guardian.v10ac);
                assert_eq!(guardian.v10bc, native.v10bc);
            }
        }
    }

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

    #[test]
    fn patrols_share_real_lanes_and_leave_a_separately_posted_group() {
        for site in 0..18 {
            let (ch, slot) = (site / 3, site % 3);
            for variant in 0..crate::campaign::DESIGNS_PER_SLOT {
                let settlement = village(ch, slot, variant);
                let mut moving = 0;
                for room in 0..room_count(ch, slot) - 1 {
                    let count = guard_count(ch, slot, room);
                    let mut leaders = 0;
                    let mut posted = 0;
                    for index in 0..count {
                        let (pack, [x, y]) = formation(ch, slot, room, index);
                        let position = [i64::from(x) << 16, i64::from(y) << 16, 4 << 16];
                        let ai = guard_ai(ch, slot, variant, room, index, position);
                        let path = ai.walk_path().unwrap();
                        assert_eq!(path[0], position);
                        if path.len() == 1 {
                            assert!(ai.leader().is_none());
                            posted += 1;
                            continue;
                        }
                        moving += 1;
                        assert_eq!(path.len(), 4);
                        for (a, b) in path.iter().zip(path.iter().cycle().skip(1)) {
                            assert_eq!(a[2], b[2]);
                            assert!((a[0] - b[0]).abs() + (a[1] - b[1]).abs() >= 3 << 16);
                            assert!(a[0].abs() <= 14 << 16 && a[1].abs() <= 13 << 16);
                        }
                        if let Some(leader) = ai.leader() {
                            assert_eq!(leader, guard_id(ch, slot, room, pack));
                        } else {
                            leaders += 1;
                        }
                    }
                    assert!(posted > 0 && leaders >= 1);
                    if settlement && count >= 8 {
                        assert_eq!(leaders, 2);
                    }
                }
                if settlement {
                    // Count the stationary chief as well.
                    assert!(2 * moving >= sentry_count(ch, slot) + 1);
                }
            }
        }
    }

    #[test]
    fn boss_room_attendants_round_trip_separately_from_the_roster_and_old_guardian() {
        let (chapter, slot) = (0, 2);
        let boss = boss_id(chapter, slot);
        let escort = attendants::id(chapter, slot, 0);
        let mut zone = Zone::new(0, 0);
        populate(&mut zone, chapter, slot);
        zone.spawns.push(actor(escort));
        let fresh = zone.clone();

        let count = sentry_count(chapter, slot);
        // The old CWROOM05 payload consisted of the sentries followed by just
        // the guardian. A completed guardian carries over to its new household.
        for day in [6, NEVER_KILLED] {
            let mut old = Vec::new();
            for row in 0..=count {
                old.extend_from_slice(&0u32.to_le_bytes());
                let stamp = if row == count { day } else { NEVER_KILLED };
                old.extend_from_slice(&stamp.to_le_bytes());
            }
            old.extend_from_slice(&((count + 1) as u16).to_le_bytes());
            old.extend_from_slice(&(slot as u16).to_le_bytes());
            old.extend_from_slice(HALL_TRAILER);
            assert!(load_rooms(&mut zone, &old));
            for id in [boss, escort] {
                assert_eq!(
                    zone.spawns.iter().find(|s| s.id() == id).unwrap().f38[1],
                    day
                );
            }
            assert_eq!(defeated_sentries(&zone, chapter, slot), 0);
        }

        zone.spawns.last_mut().unwrap().f38[..2].copy_from_slice(&[50, 8]);
        let mut current = Vec::new();
        save_rooms(&zone, &mut current);
        let mut loaded = fresh;
        assert!(load_rooms(&mut loaded, &current));
        assert_eq!(loaded.spawns, zone.spawns);
        assert_eq!(defeated_sentries(&loaded, chapter, slot), 0);
        assert_eq!(boss_site(escort), None);
        assert_eq!(actor_site(escort), Some((chapter, slot)));
        assert_eq!(room_of(escort), room_of(boss));
    }

    #[test]
    fn previous_packs_keep_surviving_guard_ids_and_earned_half_clears() {
        use std::collections::BTreeSet;
        for chapter in 0..6 {
            let slot = 2;
            let site = chapter * 3 + slot;
            let rooms = legacy_room_count(chapter, slot) - 1;
            let previous_total: usize = (0..rooms).map(|r| legacy_guard_count(site, r)).sum();
            let mut original = BTreeSet::new();
            // First count the kills most likely to be lost when a wing was retired.
            for retained in [false, true] {
                for r in 0..rooms {
                    for i in 0..legacy_guard_count(site, r) {
                        if FINAL_ROUTES[chapter].contains(&r) == retained
                            && original.len() < previous_total.div_ceil(2)
                        {
                            original.insert((r, i));
                        }
                    }
                }
            }
            let mut v4 = Vec::new();
            for r in 0..rooms {
                for i in 0..legacy_guard_count(site, r) {
                    let day = if original.contains(&(r, i)) {
                        12
                    } else {
                        NEVER_KILLED
                    };
                    v4.extend_from_slice(&50u32.to_le_bytes());
                    v4.extend_from_slice(&day.to_le_bytes());
                }
            }
            v4.extend_from_slice(&0u32.to_le_bytes());
            v4.extend_from_slice(&NEVER_KILLED.to_le_bytes());
            v4.extend_from_slice(&((previous_total + 1) as u16).to_le_bytes());
            v4.extend_from_slice(&(site as u16).to_le_bytes());
            v4.extend_from_slice(PREVIOUS_PACK_TRAILER);
            let mut z = Zone::new(0, 0);
            populate(&mut z, chapter, slot);
            assert!(load_rooms(&mut z, &v4));
            assert!(defeated_sentries(&z, chapter, slot) >= sentry_count(chapter, slot).div_ceil(2));
            assert_eq!(z.campaign_visit_hint, 0);
            for s in &z.spawns {
                if let Some((_, room, index)) = guard_member(s.id()) {
                    if original.contains(&(legacy_room_index(chapter, slot, room), index)) {
                        assert_eq!(s.f38[1], 12);
                    }
                } else {
                    assert_eq!(s.f38[1], NEVER_KILLED);
                }
            }
            let mut saved = Vec::new();
            save_rooms(&z, &mut saved);
            assert!(saved.ends_with(TRAILER_MAGIC));
            let mut restored = Zone::new(0, 0);
            populate(&mut restored, chapter, slot);
            assert!(load_rooms(&mut restored, &saved));
            assert_eq!(z.spawns, restored.spawns);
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
                            guard_count(c, slot, 0) + usize::from(legacy_room_index(c, slot, 1) == 1)
                        }
                    );
                    for s in &z.spawns {
                        let killed = s.f38[1] == 8;
                        if let Some((_, r, i)) = guard_member(s.id()) {
                            assert_eq!(killed, complete || r == 0 || (legacy_room_index(c, slot, r) == 1 && i == 0));
                        } else {
                            assert_eq!(killed, complete);
                        }
                    }
                    assert_eq!(
                        z.campaign_visit_hint,
                        if complete {
                            (1 << (room_count(c, slot) - 1)) - 1
                        } else {
                            if legacy_room_index(c, slot, 1) == 1 { 3 } else { 1 }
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
    fn inland_relocation_preserves_guard_chest_and_pottery_from_previous_zone() {
        let seed = crate::campaign::SEED;
        let castle = crate::campaign::chapters(seed)[0].dungeons[2];
        let &(site, old) = crate::campaign::river_relocations(seed).iter()
            .find(|(site, _)| *site == 2).unwrap();
        let [zx, zy] = castle.zone;
        let mut source = World::new(seed);
        source.generate_zone(zx, zy);
        let zone = source.zone_mut(zx, zy).unwrap();
        zone.spawns.iter_mut().find(|s| is_sentry(s.id())).unwrap().f38[1] = 4;
        zone.spawns.iter_mut().find(|s| pottery::site(s.id()).is_some()).unwrap().f38[1] = 4;
        let broken = pottery::broken_mask(zone);
        zone.statics.iter_mut().find(|s| treasure::ordinal(s) == Some(0)).unwrap().b30 = 0;
        let db = cw_formats::SaveDb::in_memory().unwrap();
        let old_zone = crate::save::zone_key(old[0], old[1]);
        db.put(&old_zone, &zone.save_blob()).unwrap();
        // The player had also visited the new pin when it was just countryside.
        db.put(&crate::save::zone_key(zx, zy), &Zone::new(zx, zy).save_blob()).unwrap();
        relocate_inland_sites(&db, seed).unwrap();
        assert!(db.get(&inland_site_key(site)).unwrap().is_some());
        db.put(&old_zone, &Zone::new(old[0], old[1]).save_blob()).unwrap();
        let mut resumed = World::new(seed);
        resumed.attach_save(db);
        resumed.generate_zone(zx, zy);
        let loaded = resumed.zone(zx, zy).unwrap();
        assert_eq!(defeated_sentries(loaded, 0, 2), 1);
        assert_eq!(pottery::broken_mask(loaded), broken);
        let chest = loaded.statics.iter().find(|s| treasure::ordinal(s) == Some(0)).unwrap();
        assert_eq!(chest.b30, 0);
        assert!(chest.inventory.pages.iter().flatten().all(|slot| slot.count == 0));
    }

    #[test]
    fn doubled_village_restores_v5_guardian_sentries_and_visited_rooms_after_pin_moves() {
        let seed = crate::campaign::SEED;
        let (site, [x,y]) = crate::campaign::moved_sites(seed)[0];
        let (c,s) = (site/3, site%3);
        let count = sentry_count(c,s);
        let mut old = Vec::new();
        for row in 0..=count {
            old.extend_from_slice(&0u32.to_le_bytes());
            let day = if row == 0 || row == count { 9 } else { NEVER_KILLED };
            old.extend_from_slice(&day.to_le_bytes());
        }
        old.extend_from_slice(&((count + 1) as u16).to_le_bytes());
        old.extend_from_slice(&(site as u16).to_le_bytes());
        old.extend_from_slice(HALL_TRAILER);
        let db = cw_formats::SaveDb::in_memory().unwrap();
        let key = crate::save::zone_key(x,y);
        db.put(&key,&old).unwrap();
        let mut visits = [0u8; 76];
        visits[4*site..4*site+4].copy_from_slice(&3u32.to_le_bytes());
        db.put("expedition_room_visits_v2",&visits).unwrap();
        relocate_surveyed_rooms(&db,seed).unwrap();
        // The old zone is now wilderness. Reopening the save preserves the copy.
        db.put(&key, &Zone::new(x,y).save_blob()).unwrap();
        let mut world = World::new(seed);
        world.has_name = true;
        world.attach_save(db);
        assert_eq!(world.dungeon_access.visit_mask(c,s),3);
        let [nx,ny] = crate::campaign::chapters(seed)[c].dungeons[s].zone;
        assert_ne!([nx,ny],[x,y]);
        let mut zone = Zone::new(nx,ny);
        populate(&mut zone,c,s);
        restore_previous_rooms(&world,&mut zone,site);
        assert_eq!(defeated_sentries(&zone,c,s),1);
        assert_eq!(zone.spawns.iter().find(|a|a.id()==boss_id(c,s)).unwrap().f38[1],9);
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
    fn four_routes_per_slot_preserve_encounter_counts_and_differ_in_shape() {
        for site in 0..18 {
            let (chapter, slot) = (site / 3, site % 3);
            let count = room_count(chapter, slot);
            let mut shapes = std::collections::BTreeSet::new();
            for variant in 0..crate::campaign::DESIGNS_PER_SLOT {
                if site != 2 && (chapter != 0 || variant != 0) {
                    assert_eq!(
                        regional_rooms(site, variant).len(),
                        if chapter == 0 { count } else { legacy_room_count(chapter, slot) },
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
