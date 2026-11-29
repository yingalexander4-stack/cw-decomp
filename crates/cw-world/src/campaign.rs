//! Campaign geography in the Alpha world. The six climate points, settlements and
//! encounter locations are pure functions of the world seed, independent of loading order.

pub const SEED: i32 = 26879;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dungeon {
    pub name: &'static str,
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
    let [hx, hy] = zone.campaign_inn.unwrap_or([hx, hy]);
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
        if z < 2 {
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

const BIOMES: [&str; 6] = [
    "Grasslands",
    "Desert",
    "Snowlands",
    "Jungle",
    "Ocean",
    "Lavalands",
];
const NAMES: [[&str; 3]; 6] = [
    ["Elfwatch Tower", "Ironjaw Fort", "Highwall Castle"],
    [
        "Palmwell Oasis",
        "Sandstone Catacombs",
        "Great Pyramid of Khepra",
    ],
    ["Northpass Hold", "Frostwolf Hall", "Wintercrown Citadel"],
    ["Vinewatch Post", "Jaguar Temple", "Sun King's Palace"],
    [
        "Gullwatch Lighthouse",
        "Blackwake Galleon",
        "Palace of the Tides",
    ],
    ["Ashguard Tower", "Cinder Mines", "Blackiron Citadel"],
];
const fn dungeon_name(chapter: usize, slot: usize, variant: usize) -> &'static str {
    if variant == 0 {
        return NAMES[chapter][slot];
    }
    ALTERNATE_NAMES[chapter * 3 + slot][variant - 1]
}

const ALTERNATE_NAMES: [[&str; 2]; 18] = [
    ["Greenbough Signal Tower", "Alderford Watch"],
    ["Splitbank Stockade", "Redcut Quarry Fort"],
    ["Five Bridges Castle", "Greybank Hill Castle"],
    ["The Water Gardens", "Saffron Caravanserai"],
    ["The Quarry Tombs", "The Street of Tombs"],
    ["Pyramid of the Procession", "Pyramid of the Two Suns"],
    ["Icefall Crossing", "The Border Palisades"],
    ["The Twin Lodges", "The Burnt Hall"],
    ["Crownbridge Citadel", "The Two Wards"],
    ["Rainwood Timber Camp", "Splitroot Ravine"],
    ["Cenote Jaguar Tomb", "Temple of the White Road"],
    ["Royal Spice Bazaar", "Palace of the Long Stair"],
    ["Lantern Wharf", "Sea Arch Light"],
    ["Wreck of the Red Petrel", "The Saltknife Flotilla"],
    ["Pearl Amphitheatre", "Aqueduct of the Moon"],
    ["Scoria Harbour", "Ember Pilgrim Steps"],
    ["Slagline Railway", "Sulfur Wells"],
    ["Chainbridge Bastion", "Obsidian Arena"],
];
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

const fn mix(mut n: u32) -> u32 {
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

const fn assemble_chapter(
    seed: i32,
    i: usize,
    hub: [i32; 2],
    arena: [i32; 2],
    zones: [[i32; 2]; 3],
) -> Chapter {
    let mut dungeons = [Dungeon {
        name: "",
        level: 0,
        chapter: i,
        variant: 0,
        slot: 0,
        zone: [0; 2],
    }; 3];
    let mut slot = 0;
    while slot < 3 {
        // Keep the starter landmarks in the reference world. Roll every other site separately.
        let variant = if seed == SEED && i == 0 {
            0
        } else {
            (mix((seed as u32) ^ ((i * 3 + slot + 1) as u32).wrapping_mul(0x9e37_79b9)) % 3)
                as usize
        };
        dungeons[slot] = Dungeon {
            name: dungeon_name(i, slot, variant),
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

const fn chapter(seed: i32, i: usize) -> Chapter {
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

pub const fn chapters(seed: i32) -> [Chapter; 6] {
    [
        chapter(seed, 0),
        chapter(seed, 1),
        chapter(seed, 2),
        chapter(seed, 3),
        chapter(seed, 4),
        chapter(seed, 5),
    ]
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
pub const CHAPTERS: [Chapter; 6] = chapters(SEED);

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
    chapter(seed, i)
        .dungeons
        .iter()
        .position(|d| d.zone == [zx, zy])
        .map(|slot| (i, slot))
}

pub fn chapter_for_inn(seed: i32, pos: [i64; 3]) -> Option<usize> {
    let [rx, ry] = biome_region_at((pos[0] >> 16) as i32, (pos[1] >> 16) as i32);
    let i = chapter_for_region(seed, rx, ry)?;
    let cell = [pos[0] >> 27, pos[1] >> 27];
    (chapter(seed, i).hub.map(|v| i64::from(v >> 11)) == cell).then_some(i)
}

/// Naturally sloped shorelines around the harbor, lighthouse, island palace and
/// boss arena. Keep open water around the galleon. Cache this per world because
/// the terrain sampler calls it for every height corner.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shores {
    region: [i32; 2],
    sites: [([i32; 2], i32); 4],
    anchorage: [i32; 2],
}

impl Shores {
    pub(crate) fn new(seed: i32) -> Self {
        let ch = chapter(seed, 4);
        Self {
            region: region(seed, 4),
            anchorage: ch.dungeons[1].center(),
            sites: [
                (ch.hub, 310),
                (ch.dungeons[0].center(), 85),
                (ch.dungeons[2].center(), 165),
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
        let dx = ((x - ax).abs() - 60).max(0);
        let dy = ((y - ay).abs() - 132).max(0);
        if dx < 128 && dy < 128 && native > -36.0 {
            let t = (((dx * dx + dy * dy) as f32).sqrt() / 128.0).min(1.0);
            height = -36.0 + (native + 36.0) * t * t * (3.0 - 2.0 * t);
        }
        for ([cx, cy], radius) in self.sites {
            let dx = x - cx;
            let dy = y - cy;
            if dx.abs() > radius + 340 || dy.abs() > radius + 340 {
                continue;
            }
            let dist = ((dx * dx + dy * dy) as f32).sqrt();
            let shore = 7.0 + (radius as f32 - dist) * 0.42;
            height = height.max(shore.min(9.0));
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
                    // The settlement must be inside the marked triangle. No two
                    // sites should be close enough to form a single destination.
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
    fn all_dungeon_slots_roll_three_named_designs_independently() {
        let seeds = -128..128;
        let itineraries: Vec<_> = seeds.clone().map(chapters).collect();
        // Reload in the opposite order to catch accidental dependence on a shared RNG.
        for (seed, itinerary) in seeds.rev().zip(itineraries.iter().rev()) {
            assert_eq!(
                &chapters(seed),
                itinerary,
                "changed itinerary for seed {seed}"
            );
        }

        for site in 0..18 {
            let (chapter, slot) = (site / 3, site % 3);
            let designs: BTreeSet<_> = itineraries
                .iter()
                .map(|itinerary| {
                    let dungeon = itinerary[chapter].dungeons[slot];
                    (dungeon.variant, dungeon.name)
                })
                .collect();
            assert_eq!(designs.len(), 3, "designs offered by slot {site}");
            assert_eq!(
                designs.iter().map(|&(v, _)| v).collect::<BTreeSet<_>>(),
                BTreeSet::from([0, 1, 2])
            );
            assert_eq!(
                designs
                    .iter()
                    .map(|&(_, name)| name)
                    .collect::<BTreeSet<_>>()
                    .len(),
                3,
                "duplicate dungeon names in slot {site}"
            );

            // Even two slots in the same biome can roll every pair of variants.
            for other in 0..site {
                let pairs: BTreeSet<_> = itineraries
                    .iter()
                    .map(|itinerary| {
                        (
                            itinerary[chapter].dungeons[slot].variant,
                            itinerary[other / 3].dungeons[other % 3].variant,
                        )
                    })
                    .collect();
                assert_eq!(
                    pairs.len(),
                    9,
                    "linked design rolls in slots {other} and {site}"
                );
            }
        }

        let reference = chapters(SEED);
        assert_eq!(reference[0].dungeons.map(|d| d.variant), [0; 3]);
        let later: BTreeSet<_> = reference[1..]
            .iter()
            .flat_map(|chapter| chapter.dungeons.map(|d| d.variant))
            .collect();
        assert_eq!(later, BTreeSet::from([0, 1, 2]));
    }
}
