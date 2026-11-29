//! Campaign geography in the Alpha world. The six climate points, settlements and
//! encounter locations are pure functions of the world seed, independent of loading order.

mod siting;
mod towns;
pub(crate) use siting::{Foundation, foundation, moved_sites, SHOULDER};
pub use siting::{former_inland_approach, former_inland_floor, river_relocations};
pub(crate) use towns::FrontierTown;

pub(crate) fn landing_banks(seed: i32) -> [Option<[i32; 2]>; 2] {
    siting::with_atlas(seed, |a| a.landing_banks)
}

pub(crate) fn frontier_towns(seed: i32) -> [Option<FrontierTown>; 5] {
    siting::with_atlas(seed, |a| a.towns)
}

/// The previous campaign’s central inn, retained for old map caches.
pub const fn regional_hub(seed: i32, chapter: usize) -> [i32; 2] {
    regional_chapter(seed, chapter).hub
}

pub const SEED: i32 = 26879;

/// A stable Alpha place name plus the kind of landmark the party discovers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonName {
    seed: u32,
    landmark: &'static str,
}

impl std::fmt::Display for DungeonName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (prefix, suffix) = crate::names::PLACE_NAMES.syllables(self.seed);
        write!(f, "{prefix}{suffix} {}", self.landmark)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dungeon {
    pub name: DungeonName,
    pub level: i32,
    pub chapter: usize,
    pub variant: usize,
    pub slot: usize,
    /// Native zone coordinates. Each site occupies this zone alone.
    pub zone: [i32; 2],
}

impl Dungeon {
    pub fn center(self) -> [i32; 2] {
        self.zone.map(|v| v * 256 + 128)
    }

    /// The entrance faces the negative Y edge of the zone.
    pub fn entrance(self) -> [i32; 2] {
        let [x, y] = self.center();
        [x, y - crate::campaign_dungeon::entrance_offset(self.chapter, self.slot, self.variant)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chapter {
    pub name: &'static str,
    /// Innkeeper and biome boss locations, in world blocks.
    pub hub: [i32; 2],
    pub arena: [i32; 2],
    pub boss_level: i32,
    pub dungeons: [Dungeon; 3],
}

fn standing_position([x, y, air_z]: [i32; 3]) -> [i64; 3] {
    [
        (i64::from(x) << 16) + 32768,
        (i64::from(y) << 16) + 32768,
        (i64::from(air_z + 1) << 16) + 16384,
    ]
}

/// Find a level patch of sky-exposed ground in the actual destination zone. Exclude
/// the footprints of buildings and decorations even if their voxel models are absent.
pub fn inn_arrival(world: &crate::World, chapter: usize) -> Option<[i64; 3]> {
    if !world.campaign_terrain {
        return None;
    }
    let [hx, hy] = chapters(world.seeds.seed()).get(chapter)?.hub;
    let zone = world.zone(hx >> 8, hy >> 8)?;
    let [hx, hy] = crate::campaign_encounter::hub_position(world, chapter);
    let keeper_z = zone
        .spawns
        .iter()
        .find(|s| {
            s.f28 == 3
                && s.f30 as u8 == 0x84
                && [(s.x >> 16) as i32, (s.y >> 16) as i32] == [hx, hy]
        })
        .map(|s| (s.z >> 16) as i32);
    let landing = |x: i32, y: i32| -> Option<[i64; 3]> {
        if !zone.contains(x - 2, y - 2) || !zone.contains(x + 2, y + 2) {
            return None;
        }
        if let Some([kx, ky]) = zone.campaign_inn
            && (x - kx).abs() <= 7
            && (ky..=ky + 11).contains(&y)
        {
            return None;
        }
        if zone.houses.iter().any(|h| {
            h.floor_spots
                .iter()
                .any(|p| (p[0] - x).abs() <= 9 && (p[1] - y).abs() <= 9)
        }) {
            return None;
        }
        let close = |px: i64, py: i64, gap: i32| {
            ((px >> 16) as i32 - x).abs() <= gap && ((py >> 16) as i32 - y).abs() <= gap
        };
        if zone.statics.iter().any(|s| close(s.x, s.y, 4))
            || zone.props.iter().any(|p| close(p.x, p.y, 3))
        {
            return None;
        }
        // Town builders retain a column of open voxels over paved streets.
        let surface = |x, y| {
            let c = zone.column(x, y);
            c.height
                + c.blocks
                    .iter()
                    .rposition(|b| b[3] & 31 != 0)
                    .map_or(0, |i| i as i32 + 1)
        };
        let z = surface(x, y);
        if z < 2 || keeper_z.is_some_and(|k| (z - k).abs() > 6) {
            return None;
        }
        for xx in x - 1..=x + 1 {
            for yy in y - 1..=y + 1 {
                let top = surface(xx, yy);
                let kind = zone.block(xx, yy, top - 1)[3] & 31;
                if !(z - 1..=z).contains(&top) || !matches!(kind, 1 | 3 | 4 | 5 | 6 | 9 | 10 | 11) {
                    return None;
                }
            }
        }
        Some(standing_position([x, y, z]))
    };
    for radius in 2i32..=128 {
        for t in -radius..=radius {
            for (x, y) in [
                (hx + t, hy - radius),
                (hx + t, hy + radius),
                (hx - radius, hy + t),
                (hx + radius, hy + t),
            ] {
                if let Some(pos) = landing(x, y) {
                    return Some(pos);
                }
            }
        }
    }
    None
}

/// The very first entry in a campaign places the player on a clear street by
/// the actual innkeeper. Saved positions are resolved by the caller.
pub fn starting_position(world: &mut crate::World) -> [i64; 3] {
    let stock = [
        (world.spawn[0] * 65536.0) as i64,
        (world.spawn[1] * 65536.0) as i64,
        0,
    ];
    if !world.campaign_terrain {
        return stock;
    }
    let [x, y] = chapters(world.seeds.seed())[0].hub;
    let rng = world.rng;
    world.generate_zone(x >> 8, y >> 8);
    world.rng = rng;
    if let Some(p) = inn_arrival(world, 0) {
        return p;
    }
    let [kx, ky] = crate::campaign_encounter::hub_position(world, 0);
    let z = world.zone(x >> 8, y >> 8).unwrap();
    let [px, py] = [kx, (ky - 2).max(z.y * 256)];
    standing_position([px, py, z.top(px, py)])
}

const BIOMES: [&str; 6] = [
    "Grasslands",
    "Desert",
    "Snowlands",
    "Jungle",
    "Ocean",
    "Lavalands",
];
// Each variation keeps the noun players can recognise from its architecture.
const LANDMARKS: [[&str; 4]; 18] = [
    ["Watchtower", "Signal Tower", "River Watch", "Windmill Watch"],
    ["Forest Fort", "Timber Village", "Quarry Fort", "Siege Works"],
    ["Castle", "Bridge Castle", "Hill Castle", "Abbey Keep"],
    ["Oasis", "Water Gardens", "Caravanserai", "Cliff Monastery"],
    ["Catacombs", "Quarry Tombs", "Necropolis", "Dune Warrens"],
    ["Great Pyramid", "Processional Pyramid", "Twin Pyramid", "Shattered Pyramid"],
    ["Mountain Hold", "Icefall Crossing", "Border Village", "Logging Camp"],
    ["Great Hall", "Twin Lodges", "Ruined Hall", "Icebound Prison"],
    ["Citadel", "Bridge Citadel", "Winter Keep", "Observatory"],
    ["Canopy Outpost", "Timber Camp", "River Village", "Floodgate Works"],
    ["Jaguar Temple", "Cenote Tomb", "Causeway Temple", "Rookery"],
    ["Sun Palace", "Market City", "Stepped Palace", "Elephant Citadel"],
    ["Lighthouse", "Wharf", "Fishing Village", "Pearl Fishery"],
    ["Galleon", "Shipwreck", "Flotilla", "Corsair Anchorage"],
    ["Tidal Palace", "Amphitheatre", "Aqueduct", "Drowned Temple"],
    ["Ash Tower", "Forge Harbour", "Pilgrim Steps", "Thermal Baths"],
    ["Mines", "Railway", "Sulfur Wells", "Glassworks"],
    ["Iron Citadel", "Chainbridge Bastion", "Obsidian Arena", "Obsidian Cathedral"],
];

const fn dungeon_name(seed: i32, site: usize, variant: usize) -> DungeonName {
    // Use a separate seed from the layout roll. Names survive a change of location
    // and never draw from the gameplay RNG.
    let salt = (site as u32 + 1).wrapping_mul(0x85eb_ca6b);
    DungeonName {
        seed: mix((seed as u32) ^ salt ^ u32::from_le_bytes(*b"NAME")),
        landmark: LANDMARKS[site][variant],
    }
}
const LEVELS: [[i32; 4]; 6] = [
    [3, 5, 8, 10],
    [12, 15, 18, 20],
    [22, 25, 28, 31],
    [34, 37, 40, 43],
    [46, 49, 52, 55],
    [58, 61, 64, 68],
];

/// The original expedition stored cleared rooms by zone. Retain its addresses for import.
pub const fn legacy_dungeon_zone(chapter: usize, slot: usize) -> [i32; 2] {
    [
        [[32800, 32802], [32798, 32804], [32798, 32808]],
        [[32758, 32798], [32760, 32800], [32762, 32798]],
        [[32754, 32679], [32751, 32679], [32753, 32682]],
        [[32716, 32584], [32718, 32582], [32722, 32584]],
        [[32734, 32566], [32733, 32569], [32734, 32572]],
        [[32781, 32600], [32777, 32599], [32774, 32599]],
    ][chapter][slot]
}

pub const fn legacy_hub(chapter: usize) -> [i32; 2] {
    [
        [8397799, 8397748],
        [8385409, 8395751],
        [8385358, 8364827],
        [8374964, 8342503],
        [8383463, 8334260],
        [8391655, 8346702],
    ][chapter]
}

pub const fn legacy_arena(chapter: usize) -> [i32; 2] {
    [
        [8397440, 8398720],
        [8386432, 8395648],
        [8385920, 8365952],
        [8375936, 8343168],
        [8386944, 8331904],
        [8392576, 8346240],
    ][chapter]
}

pub(crate) const fn mix(mut n: u32) -> u32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

// Rotate/reflect a route or local site plan around its origin.
const fn orient([mut x, mut y]: [i32; 2], bits: u32) -> [i32; 2] {
    if bits & 1 != 0 {
        (x, y) = (y, x);
    }
    if bits & 2 != 0 {
        x = -x;
    }
    if bits & 4 != 0 {
        y = -y;
    }
    [x, y]
}

const fn region(seed: i32, i: usize) -> [i32; 2] {
    let layout = mix(seed as u32);
    let path = if layout & 8 == 0 {
        [[0, 0], [1, 0], [2, 0], [2, 1], [3, 1], [4, 1]]
    } else {
        [[0, 0], [1, 0], [1, 1], [2, 1], [2, 2], [3, 2]]
    };
    let [x, y] = orient(path[i], layout);
    [STARTER_BIOME + x, STARTER_BIOME + y]
}

/// Three settlement cells per biome, aligned so that the original starting inn stays in place.
pub const BIOME_WIDTH: i32 = 6144;
pub const STARTER_BIOME: i32 = (512 * 16384 + 9216 + 4096) / BIOME_WIDTH;
pub const fn biome_region_at(x: i32, y: i32) -> [i32; 2] {
    [(x + 4096).div_euclid(BIOME_WIDTH), (y + 4096).div_euclid(BIOME_WIDTH)]
}
pub const fn biome_grid_center(rx: i32, ry: i32) -> [i32; 2] {
    [rx * BIOME_WIDTH - 1024, ry * BIOME_WIDTH - 1024]
}
pub const fn biome_center(seed: i32, i: usize) -> [i32; 2] {
    let [rx, ry] = region(seed, i);
    biome_grid_center(rx, ry)
}

pub fn chapter_for_region(seed: i32, rx: i32, ry: i32) -> Option<usize> {
    if !(STARTER_BIOME - 4..=STARTER_BIOME + 4).contains(&rx) || !(STARTER_BIOME - 4..=STARTER_BIOME + 4).contains(&ry) {
        return None;
    }
    (0..6).find(|&i| region(seed, i) == [rx, ry])
}

pub const DESIGNS_PER_SLOT: usize = 4;

/// Reproduce the three-design atlas when locating a character saved in an old room.
pub const fn regional_layout_variant(seed: i32, i: usize, slot: usize) -> usize {
    if seed == SEED && i == 0 {
        0
    } else {
        (mix((seed as u32) ^ ((i * 3 + slot + 1) as u32).wrapping_mul(0x9e37_79b9)) % 3) as usize
    }
}

/// Reserve one quarter of rolls for the new design. Other rolls retain their
/// previous architecture, including the whole reference itinerary for seed 26879.
pub const fn layout_variant(seed: i32, chapter: usize, slot: usize) -> usize {
    let site = (chapter * 3 + slot + 1) as u32;
    if seed != SEED && mix(seed as u32 ^ site.wrapping_mul(0x85eb_ca6b) ^ 0x5a14_b503) & 3 == 0 {
        3
    } else {
        regional_layout_variant(seed, chapter, slot)
    }
}

const fn assemble_chapter(
    seed: i32,
    i: usize,
    hub: [i32; 2],
    arena: [i32; 2],
    zones: [[i32; 2]; 3],
) -> Chapter {
    let mut dungeons = [Dungeon {
        name: dungeon_name(seed, i * 3, 0),
        level: 0,
        chapter: i,
        variant: 0,
        slot: 0,
        zone: [0; 2],
    }; 3];
    let mut slot = 0;
    while slot < 3 {
        let variant = layout_variant(seed, i, slot);
        dungeons[slot] = Dungeon {
            name: dungeon_name(seed, i * 3 + slot, variant),
            variant,
            level: LEVELS[i][slot],
            chapter: i,
            slot,
            zone: zones[slot],
        };
        slot += 1;
    }
    Chapter {
        name: BIOMES[i],
        hub,
        arena,
        boss_level: LEVELS[i][3],
        dungeons,
    }
}

const fn regional_chapter(seed: i32, i: usize) -> Chapter {
    let [cx, cy] = biome_center(seed, i);
    let bits = mix((seed as u32).wrapping_add((i as u32 + 1).wrapping_mul(0x9e3779b9)));

    // Three directions around the settlement. At least one coordinate is 7 or
    // 9 half-zones from a native cell centre, keeping the entire building outside
    // the zones reserved for native villages, dungeons, and mission locations.
    // Vary each bearing slightly as well as rotating/reflecting the whole plan.
    let short_x = 7 + 2 * ((bits >> 3) & 1) as i32;
    let short_y = 7 + 2 * ((bits >> 4) & 1) as i32;
    let long_x = 15 + 2 * ((bits >> 5) & 1) as i32;
    let long_y = 15 + 2 * ((bits >> 6) & 1) as i32;
    let offsets = [[-short_x, -long_y], [long_x, -short_y], [-short_y, long_y]];
    let mut zones = [[0; 2]; 3];
    let mut slot = 0;
    while slot < 3 {
        let [dx, dy] = orient(offsets[slot], bits);
        zones[slot] = [(cx + dx * 128) >> 8, (cy + dy * 128) >> 8];
        slot += 1;
    }
    let [dx, dy] = orient([9, 9], bits);
    let hub = if seed == SEED && i == 0 {
        legacy_hub(0)
    } else {
        [cx - 25, cy - 76]
    };
    assemble_chapter(seed, i, hub, [cx + dx * 128, cy + dy * 128], zones)
}

/// The zones written by the original compact and regional dungeon layouts.
pub const fn regional_dungeon_zone(seed: i32, chapter: usize, slot: usize) -> [i32; 2] {
    regional_chapter(seed, chapter).dungeons[slot].zone
}

pub fn chapters(seed: i32) -> [Chapter; 6] {
    siting::with_atlas(seed, |atlas| atlas.chapters)
}

/// The second campaign layout. Old saves index room flags by zone and character
/// positions by world coordinates; keep this atlas only for their import.
const fn previous_chapter(seed: i32, i: usize) -> Chapter {
    let [rx, ry] = region(seed, i);
    let [ox, oy] = region(seed, 0);
    let cx = (512 + rx - ox) * 16384 + 9216;
    let cy = (512 + ry - oy) * 16384 + 9216;
    let bits = mix((seed as u32).wrapping_add((i as u32 + 1).wrapping_mul(0x9e3779b9)));
    let mut zones = [[0; 2]; 3];
    let mut slot = 0;
    while slot < 3 {
        let [dx, dy] = orient([[-7, 7], [9, -9], [23, 9]][slot], bits);
        zones[slot] = if seed == SEED && i == 0 {
            legacy_dungeon_zone(0, slot)
        } else {
            [(cx + dx * 128) >> 8, (cy + dy * 128) >> 8]
        };
        slot += 1;
    }
    let [dx, dy] = orient([-9, -23], bits);
    let (hub, arena) = if seed == SEED && i == 0 {
        (legacy_hub(0), legacy_arena(0))
    } else {
        ([cx - 25, cy - 76], [cx + dx * 128, cy + dy * 128])
    };
    assemble_chapter(seed, i, hub, arena, zones)
}

pub const fn previous_chapters(seed: i32) -> [Chapter; 6] {
    [
        previous_chapter(seed, 0),
        previous_chapter(seed, 1),
        previous_chapter(seed, 2),
        previous_chapter(seed, 3),
        previous_chapter(seed, 4),
        previous_chapter(seed, 5),
    ]
}

/// The original playtest world's updated itinerary.
pub static CHAPTERS: std::sync::LazyLock<[Chapter; 6]> = std::sync::LazyLock::new(|| chapters(SEED));

/// Anchor the six native Voronoi climate points in neighbouring regions. Move a
/// flanking point inward only when needed to keep it out of the shared frontier.
/// The Alpha's noise still warps every border, height, and climate blend.
pub(crate) fn shape_climate(seed: i32, rx: i32, ry: i32, p: &mut crate::climate::ClimatePoint) {
    if let Some(i) = chapter_for_region(seed, rx, ry) {
        [p.x, p.y] = biome_grid_center(rx, ry);
        // Keep the seed's original spawn climate.
        if i == 0 {
            return;
        }
        let (a, b) = [
            (0.5, 0.6),
            (0.05, 0.95),
            (0.45, 0.05),
            (0.95, 0.95),
            (0.92, 0.94),
            (0.3, 0.95),
        ][i];
        p.a = a;
        p.b = b;
        p.flag = u8::from(i == 5);
        p.elevation = if i == 4 {
            -65
        } else {
            p.elevation.clamp(24, 100)
        };
    } else if (STARTER_BIOME - 5..=STARTER_BIOME + 5).contains(&rx)
        && (STARTER_BIOME - 5..=STARTER_BIOME + 5).contains(&ry)
        && (0..6).any(|i| {
            let [x, y] = region(seed, i);
            (x - rx).abs() <= 1 && (y - ry).abs() <= 1
        })
    {
        [p.x, p.y] = biome_grid_center(rx, ry);
    }
}

pub fn dungeon_at(seed: i32, zx: i32, zy: i32) -> Option<(usize, usize)> {
    let [rx, ry] = biome_region_at(zx * 256 + 128, zy * 256 + 128);
    let i = chapter_for_region(seed, rx, ry)?;
    siting::with_atlas(seed, |atlas| {
        atlas.chapters[i].dungeons.iter().position(|d| d.zone == [zx, zy]).map(|slot| (i, slot))
    })
}

/// A settlement can occupy neighboring native zones in addition to its central pin.
pub fn village_shard_at(seed: i32, zx: i32, zy: i32) -> Option<(usize, usize)> {
    let plan = siting::foundation(seed, zx, zy)?;
    if plan.half_size == plan.reserved_half_size {
        return None;
    }
    let [x, y] = plan.zone;
    let [w, h] = plan.reserved_half_size;
    ((zx - x).abs() * 256 <= w + 127 && (zy - y).abs() * 256 <= h + 127)
        .then(|| dungeon_at(seed, x, y))
        .flatten()
}

pub fn chapter_for_inn(seed: i32, pos: [i64; 3]) -> Option<usize> {
    let [rx, ry] = biome_region_at((pos[0] >> 16) as i32, (pos[1] >> 16) as i32);
    let i = chapter_for_region(seed, rx, ry)?;
    let cell = [pos[0] >> 27, pos[1] >> 27];
    let hub = chapters(seed)[i].hub;
    if i == 0 {
        return (hub.map(|v| i64::from(v >> 11)) == cell).then_some(i);
    }
    // Only the incoming frontier city offers quests. An ordinary inn in the
    // same native cell keeps its own dialogue and service.
    let [cx, cy] = [hub[0] + 25, hub[1] + 76];
    (((pos[0] >> 16) as i32 - cx).abs() <= 380 && ((pos[1] >> 16) as i32 - cy).abs() <= 380)
        .then_some(i)
}

/// Naturally sloped shorelines for the harbor and boss arena, and open water
/// for the galleon. The other Ocean landmarks use surveyed coastal foundations. Cache this per world because
/// the terrain sampler calls it for every height corner.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shores {
    region: [i32; 2],
    sites: [([i32; 2], i32); 2],
    anchorage: [i32; 2],
    pub(crate) frontier_harbour: Option<[i32; 2]>,
    pub(crate) landing_banks: [Option<[i32; 2]>; 2],
}

impl Shores {
    pub(crate) fn new(seed: i32) -> Self {
        let ch = regional_chapter(seed, 4);
        Self {
            region: region(seed, 4),
            anchorage: ch.dungeons[1].center(),
            frontier_harbour: None,
            landing_banks: [None; 2],
            sites: [
                (ch.hub, 310),
                (ch.arena, 50),
            ],
        }
    }

    pub(crate) fn height(&self, x: i32, y: i32, native: f32) -> f32 {
        if biome_region_at(x, y) != self.region {
            return native;
        }
        let mut height = native;
        // Native underwater cell features can raise isolated shoals above water.
        // Give the galleon enough draft along the whole hull, with a graded bay
        // running from the seabed into the seed's existing shoreline.
        let [ax, ay] = self.anchorage;
        let dx = ((x - ax).abs() - 76).max(0);
        let dy = ((y - ay).abs() - 132).max(0);
        if dx < 128 && dy < 128 && native > -36.0 {
            let t = (((dx * dx + dy * dy) as f32).sqrt() / 128.0).min(1.0);
            height = -36.0 + (native + 36.0) * t * t * (3.0 - 2.0 * t);
        }
        for ([cx, cy], radius) in self
            .sites
            .into_iter()
            .chain(self.frontier_harbour.map(|p| (p, 340)))
        {
            let dx = x - cx;
            let dy = y - cy;
            if dx.abs() > radius + 340 || dy.abs() > radius + 340 {
                continue;
            }
            let dist = ((dx * dx + dy * dy) as f32).sqrt();
            let shore = 7.0 + (radius as f32 - dist) * 0.42;
            height = height.max(shore.min(9.0));
        }
        for [cx, cy] in self.landing_banks.into_iter().flatten() {
            let (dx, dy) = ((x - cx).abs(), (y - cy).abs());
            if dx > 174 || dy > 235 {
                continue;
            }
            // A sandy, elongated bank around the mouth of the lane. The two ends
            // taper into the sea and native heights resume before the next inlet.
            let distance = f64::from(dx * dx + (dy - 46).max(0).pow(2)).sqrt() as f32;
            if distance < 160.0 {
                let beach = 7.0 - distance * 0.30;
                let t = ((160.0 - distance) / 64.0).clamp(0.0, 1.0);
                height += (beach - height).max(0.0) * (t * t * (3.0 - 2.0 * t));
            }
        }
        height
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::World;
    use std::collections::BTreeSet;

    #[test]
    fn inn_arrival_waits_for_clear_ground_in_the_destination_zone() {
        use crate::zone::Zone;
        let chapter = CHAPTERS[0];
        let [x, y] = chapter.hub;
        let mut world = World::new(SEED);
        assert!(inn_arrival(&world, 0).is_none());
        let mut zone = Zone::new(x >> 8, y >> 8);
        for col in &mut zone.columns {
            col.height = 10;
            col.blocks.push([20, 15, 10, 12]); // Lava cannot be a landing.
        }
        for xx in x + 6..=x + 8 {
            for yy in y - 1..=y + 1 {
                let col = zone.column_mut(xx, yy);
                col.blocks[0] = [135, 90, 45, 11];
                col.blocks.push([0, 0, 0, 0]);
            }
        }
        world.insert_zone(Box::new(zone));
        assert_eq!(
            inn_arrival(&world, 0),
            Some(standing_position([x + 7, y, 11]))
        );
    }

    #[test]
    fn original_grasslands_region_keeps_kroion_castle_and_its_site_ids() {
        let mut campaign = World::new(SEED);
        let mut original = World::with_campaign(SEED, false);
        for world in [&mut campaign, &mut original] {
            world.create_region(512, 512);
        }
        let original = original.region(512, 512).unwrap();
        let terrain = campaign.region(512, 512).unwrap();
        for cx in 0..8 {
            for cy in 0..8 {
                let (rx, ry) = campaign.nearest_climate_region(512 * 16384 + cx * 2048 + 1024, 512 * 16384 + cy * 2048 + 1024);
                if chapter_for_region(SEED, rx, ry) != Some(0) { continue }
                assert_eq!(original.cells[(cx * 8 + cy) as usize], terrain.cells[(cx * 8 + cy) as usize]);
                for zx in cx * 8..cx * 8 + 8 {
                    for zy in cy * 8..cy * 8 + 8 {
                        let zi = (zx * 64 + zy) as usize;
                        assert_eq!(original.zones[zi], terrain.zones[zi]);
                    }
                }
            }
        }
        let campaign = terrain;
        assert_eq!(
            campaign.zones[((32796 & 63) * 64 + (32803 & 63)) as usize].kind,
            3
        );
    }

    #[test]
    fn dungeon_sites_cover_three_different_sectors_of_each_biome() {
        for seed in (-64..=64).chain([SEED, i32::MIN, i32::MAX]) {
            for (i, ch) in chapters(seed).into_iter().enumerate() {
                let [cx, cy] = biome_center(seed, i);
                let vertices = ch.dungeons.map(|d| {
                    let [x, y] = d.center();
                    [x - cx, y - cy]
                });
                let mut orientation = 0;
                let mut twice_area = 0;
                for edge in 0..3 {
                    let [x, y] = vertices[edge];
                    let [u, v] = vertices[(edge + 1) % 3];
                    let cross = x * v - y * u;
                    if orientation == 0 {
                        orientation = cross.signum();
                    }
                    // The three sites surround the biome centre; incoming border
                    // cities have their own road along the edge of this triangle.
                    assert_eq!(cross.signum(), orientation);
                    assert!((x - u).pow(2) + (y - v).pow(2) >= 2900 * 2900);
                    twice_area += cross;
                }
                assert!(twice_area.abs() >= 10_000_000);
            }
        }
    }

    #[test]
    fn itineraries_are_connected_native_biomes_and_leave_existing_sites_clear() {
        for seed in [SEED, 0, 1, -37, i32::MAX, i32::MIN] {
            let mut world = World::new(seed);
            let itinerary = chapters(seed);
            let mut used = BTreeSet::new();
            let mut previous_level = 1;
            for (i, ch) in itinerary.iter().enumerate() {
                let [x, y] = ch.hub;
                let [rx, ry] = region(seed, i);
                let [storage_x, storage_y] = [x >> 14, y >> 14];
                for nx in storage_x - 1..=storage_x + 1 {
                    for ny in storage_y - 1..=storage_y + 1 {
                        world.create_region(nx, ny);
                    }
                }
                let town = world.cell_at_block(x, y).unwrap();
                assert_eq!(town.kind, 1, "seed {seed} {}", ch.name);
                let pos = [i64::from(x) << 16, i64::from(y) << 16, 0];
                assert_eq!(chapter_for_inn(seed, pos), Some(i));
                let p = world.nearest_climate_point(x, y).unwrap();
                let correct = match i {
                    0 => p.elevation >= 0 && (0.3..=0.8).contains(&p.b),
                    1 => p.a < 0.2 && p.b > 0.8 && p.elevation >= 0 && p.flag == 0,
                    2 => p.b < 0.2 && p.elevation >= 0,
                    3 => p.a > 0.8 && p.b > 0.8 && p.elevation >= 0,
                    4 => p.elevation < 0,
                    5 => p.flag == 1,
                    _ => unreachable!(),
                };
                assert!(correct, "seed {seed} {}: {p:?}", ch.name);
                if i == 4 {
                    let [sx, sy] = ch.dungeons[1].center();
                    for dx in [-45, 0, 45] {
                        for dy in [-125, 0, 110] {
                            assert!(
                                world.base_height(sx + dx, sy + dy) < -25.0,
                                "dry anchorage for seed {seed}"
                            );
                        }
                    }
                }
                for (slot, d) in ch.dungeons.iter().enumerate() {
                    assert_eq!(dungeon_at(seed, d.zone[0], d.zone[1]), Some((i, slot)));
                    assert!((1..=4).contains(&(d.level - previous_level)));
                    previous_level = d.level;
                }
                for [bx, by] in ch.dungeons.iter().map(|d| d.center()).chain([ch.arena]) {
                    let [zx, zy] = [bx >> 8, by >> 8];
                    assert!(used.insert([zx, zy]));
                    for dx in [-127, 0, 127] {
                        for dy in [-127, 0, 127] {
                            assert_eq!(world.nearest_climate_region(bx + dx, by + dy), (rx, ry),
                                       "seed {seed} {} footprint crosses its biome", ch.name);
                        }
                    }
                    let record = world.region(zx >> 6, zy >> 6).unwrap().zones
                        [((zx & 63) * 64 + (zy & 63)) as usize];
                    assert_eq!(
                        record.kind, 0,
                        "seed {seed} {} overlaps a native site",
                        ch.name
                    );
                }
                assert!((1..=4).contains(&(ch.boss_level - previous_level)));
                previous_level = ch.boss_level;
                if i > 0 {
                    // Walk the entire route between successive hubs. No detour through
                    // a third (potentially endgame) biome is necessary.
                    let start = itinerary[i - 1].hub;
                    for step in 0..=256 {
                        let bx = start[0] + (x - start[0]) * step / 256;
                        let by = start[1] + (y - start[1]) * step / 256;
                        let (nx, ny) = world.nearest_climate_region(bx, by);
                        assert!(
                            matches!(chapter_for_region(seed,nx,ny),Some(j) if j==i || j+1==i),
                            "seed {seed} unrelated biome on approach to {}",
                            ch.name
                        );
                    }
                }
            }
        }
        assert_ne!(chapters(1)[1..], chapters(2)[1..]);
    }

    #[test]
    fn all_dungeon_slots_roll_four_named_designs_independently() {
        let seeds = -512..512;
        for (site, types) in LANDMARKS.iter().enumerate() {
            let layout = |seed, site: usize| layout_variant(seed, site / 3, site % 3);
            for (variant, suffix) in types.iter().enumerate() {
                let names: Vec<_> = seeds.clone()
                    .filter(|&seed| layout(seed, site) == variant)
                    .map(|seed| dungeon_name(seed, site, variant).to_string()).collect();
                let backwards: Vec<_> = seeds.clone().rev()
                    .filter(|&seed| layout(seed, site) == variant)
                    .map(|seed| dungeon_name(seed, site, variant).to_string()).collect();
                assert!(names.iter().eq(backwards.iter().rev()));
                let distinct: BTreeSet<_> = names.iter().collect();
                assert!(distinct.len() > 10, "repeated names for slot {site}, design {variant}");
                assert!(names.iter().all(|name| name.ends_with(suffix)));
            }
            for other in 0..site {
                let pairs: BTreeSet<_> = seeds.clone()
                    .map(|seed| (layout(seed, site), layout(seed, other))).collect();
                assert_eq!(pairs.len(), 16, "linked rolls for slots {site} and {other}");
            }
        }

        let reference = std::array::from_fn::<_, 6, _>(|chapter| regional_chapter(SEED, chapter));
        assert_eq!(reference[0].dungeons.map(|d| d.variant), [0; 3]);
        let later: BTreeSet<_> = reference[1..]
            .iter()
            .flat_map(|chapter| chapter.dungeons.map(|d| d.variant))
            .collect();
        assert_eq!(later, BTreeSet::from([0, 1, 2]));
    }
}
