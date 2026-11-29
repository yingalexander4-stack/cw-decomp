//! Campaign geography in the Alpha world. The six climate points, settlements and
//! encounter locations are pure functions of the world seed, independent of loading order.

pub const SEED: i32 = 26879;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dungeon {
    pub name: &'static str,
    pub level: i32,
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
        [x, y - crate::campaign_dungeon::entrance_offset(self.slot)]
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
    [512 + x, 512 + y]
}

pub fn chapter_for_region(seed: i32, rx: i32, ry: i32) -> Option<usize> {
    if !(508..=516).contains(&rx) || !(508..=516).contains(&ry) {
        return None;
    }
    (0..6).find(|&i| region(seed, i) == [rx, ry])
}

// The climate point lies at the centre of its native home (town) cell. Half-zone
// offsets keep encounter sites at cell corners, outside the native sites at cell centres.
const fn chapter(seed: i32, i: usize) -> Chapter {
    let [rx, ry] = region(seed, i);
    let cx = rx * 16384 + 9216;
    let cy = ry * 16384 + 9216;
    let bits = mix((seed as u32).wrapping_add((i as u32 + 1).wrapping_mul(0x9e3779b9)));
    let mut dungeons = [Dungeon {
        name: "",
        level: 0,
        slot: 0,
        zone: [0, 0],
    }; 3];
    let mut s = 0;
    while s < 3 {
        // Measured in half-zones relative to the climate point. Odd distances
        // give a zone centre after any of the eight symmetries of the square.
        let [x, y] = orient([[-7, 7], [9, -9], [23, 9]][s], bits);
        let zone = if seed == SEED && i == 0 {
            legacy_dungeon_zone(0, s)
        } else {
            [(cx + x * 128) >> 8, (cy + y * 128) >> 8]
        };
        dungeons[s] = Dungeon {
            name: NAMES[i][s],
            level: LEVELS[i][s],
            slot: s,
            zone,
        };
        s += 1;
    }
    let [x, y] = orient([-9, -23], bits);
    let (hub, arena) = if seed == SEED && i == 0 {
        ([8397799, 8397748], [8397440, 8398720])
    } else {
        ([cx - 25, cy - 76], [cx + x * 128, cy + y * 128])
    };
    Chapter {
        name: BIOMES[i],
        hub,
        arena,
        boss_level: LEVELS[i][3],
        dungeons,
    }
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

/// The original playtest world's updated itinerary.
pub const CHAPTERS: [Chapter; 6] = chapters(SEED);

/// Anchor the six native Voronoi climate points in neighbouring regions. Move a
/// flanking point inward only when needed to keep it out of the shared frontier.
/// The Alpha's noise still warps every border, height, and climate blend.
pub(crate) fn shape_climate(seed: i32, rx: i32, ry: i32, p: &mut crate::climate::ClimatePoint) {
    if let Some(i) = chapter_for_region(seed, rx, ry) {
        p.x = rx * 16384 + 9216;
        p.y = ry * 16384 + 9216;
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
    } else if (507..=517).contains(&rx)
        && (507..=517).contains(&ry)
        && (0..6).any(|i| {
            let [x, y] = region(seed, i);
            (x - rx).abs() <= 1 && (y - ry).abs() <= 1
        })
    {
        p.x = p.x.clamp(rx * 16384 + 5120, rx * 16384 + 11264);
        p.y = p.y.clamp(ry * 16384 + 5120, ry * 16384 + 11264);
    }
}

pub fn dungeon_at(seed: i32, zx: i32, zy: i32) -> Option<(usize, usize)> {
    let i = chapter_for_region(seed, zx >> 6, zy >> 6)?;
    chapter(seed, i)
        .dungeons
        .iter()
        .position(|d| d.zone == [zx, zy])
        .map(|slot| (i, slot))
}

pub fn chapter_for_inn(seed: i32, pos: [i64; 3]) -> Option<usize> {
    let i = chapter_for_region(seed, (pos[0] >> 30) as i32, (pos[1] >> 30) as i32)?;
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
        if [x >> 14, y >> 14] != self.region {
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
        let campaign = campaign.region(512, 512).unwrap();
        assert_eq!(original.zones, campaign.zones);
        assert_eq!(original.cells, campaign.cells);
        assert_eq!(
            campaign.zones[((32796 & 63) * 64 + (32803 & 63)) as usize].kind,
            3
        );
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
                for nx in rx - 1..=rx + 1 {
                    for ny in ry - 1..=ry + 1 {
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
                    assert_eq!(world.nearest_climate_region(bx, by), (rx, ry));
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
}
