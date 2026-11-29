//! Hand-placed progression route for the named Alpha test seed. Coordinates are immutable
//! so a saved checkpoint always describes the same dungeon, regardless of zone load order.

pub const SEED: i32 = 26879;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dungeon {
    pub name: &'static str,
    pub level: i32,
    /// Native zone coordinates. Each site occupies this zone alone.
    pub zone: [i32; 2],
}

impl Dungeon {
    const fn new(name: &'static str, level: i32, zone: [i32; 2]) -> Self {
        Self { name, level, zone }
    }

    pub fn center(self) -> [i32; 2] {
        self.zone.map(|v| v * 256 + 128)
    }

    /// The entrance faces the negative Y edge of the zone.
    pub fn entrance(self) -> [i32; 2] {
        let [x, y] = self.center();
        [x, y - 42]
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
    let ch = CHAPTERS.get(chapter)?;
    if world.seeds.seed() != SEED {
        return None;
    }
    let [hx, hy] = ch.hub;
    let zone = world.zone(hx >> 8, hy >> 8)?;
    let landing = |x: i32, y: i32| -> Option<[i64; 3]> {
        if !zone.contains(x - 2, y - 2) || !zone.contains(x + 2, y + 2) {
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
        if zone.statics.iter().any(|s| close(s.x, s.y, 4)) || zone.props.iter().any(|p| close(p.x, p.y, 3)) {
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

pub const CHAPTERS: [Chapter; 6] = [
    Chapter {
        name: "Grasslands",
        hub: [8397799, 8397748],
        arena: [8397440, 8398720],
        boss_level: 10,
        dungeons: [
            Dungeon::new("Hollowroot Hall", 3, [32800, 32802]),
            Dungeon::new("Copperbell Foundry", 5, [32798, 32804]),
            Dungeon::new("Glasswing Conservatory", 8, [32798, 32808]),
        ],
    },
    Chapter {
        name: "Desert",
        hub: [8385409, 8395751],
        arena: [8386432, 8395648],
        boss_level: 20,
        dungeons: [
            Dungeon::new("Sun-Dial Court", 12, [32758, 32798]),
            Dungeon::new("Indigo Cistern", 15, [32760, 32800]),
            Dungeon::new("Jackal Mastaba", 18, [32762, 32798]),
        ],
    },
    Chapter {
        name: "Snowlands",
        hub: [8385358, 8364827],
        arena: [8385920, 8365952],
        boss_level: 31,
        dungeons: [
            Dungeon::new("Rimeglass Chapel", 22, [32754, 32679]),
            Dungeon::new("Aurora Beacon", 25, [32751, 32679]),
            Dungeon::new("Mammoth Ossuary", 28, [32753, 32682]),
        ],
    },
    Chapter {
        name: "Jungle",
        hub: [8374964, 8342503],
        arena: [8375936, 8343168],
        boss_level: 43,
        dungeons: [
            Dungeon::new("Orchid Cloister", 34, [32716, 32584]),
            Dungeon::new("Coiled Serpent Shrine", 37, [32718, 32582]),
            Dungeon::new("Rain Drum Hall", 40, [32722, 32584]),
        ],
    },
    Chapter {
        name: "Ocean",
        hub: [8383463, 8334260],
        arena: [8386944, 8331904],
        boss_level: 55,
        dungeons: [
            Dungeon::new("Coral Choir", 46, [32734, 32566]),
            Dungeon::new("Tidewheel Lock", 49, [32733, 32569]),
            Dungeon::new("Pearl Lighthouse", 52, [32734, 32572]),
        ],
    },
    Chapter {
        name: "Lavalands",
        hub: [8391655, 8346702],
        arena: [8392576, 8346240],
        boss_level: 68,
        dungeons: [
            Dungeon::new("Basalt Organ", 58, [32781, 32600]),
            Dungeon::new("Ember Crucible", 61, [32777, 32599]),
            Dungeon::new("Obsidian Orrery", 64, [32774, 32599]),
        ],
    },
];

/// The campaign index and checkpoint within that chapter, both zero-based.
pub fn dungeon_at(seed: i32, zx: i32, zy: i32) -> Option<(usize, usize)> {
    if seed != SEED {
        return None;
    }
    CHAPTERS.iter().enumerate().find_map(|(i, chapter)| {
        chapter
            .dungeons
            .iter()
            .position(|d| d.zone == [zx, zy])
            .map(|slot| (i, slot))
    })
}

/// Match the innkeeper's fixed-point position to the native town cell. This accepts all
/// inns in that town even if save data or furnishing models change the exact NPC position.
pub fn chapter_for_inn(seed: i32, pos: [i64; 3]) -> Option<usize> {
    if seed != SEED {
        return None;
    }
    let cell = [pos[0] >> 27, pos[1] >> 27];
    CHAPTERS.iter().position(|c| c.hub.map(|v| i64::from(v >> 11)) == cell)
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
        assert_eq!(inn_arrival(&world, 0), Some(standing_position([x + 7, y, 11])));
    }

    #[test]
    fn route_is_in_the_named_climates_and_leaves_native_sites_free() {
        let mut world = World::new(SEED);
        let mut used = BTreeSet::new();
        let mut previous_level = 1;
        for (i, chapter) in CHAPTERS.iter().enumerate() {
            let [hx, hy] = chapter.hub;
            let [rx, ry] = [hx >> 14, hy >> 14];
            for x in rx - 1..=rx + 1 {
                for y in ry - 1..=ry + 1 {
                    world.create_region(x, y);
                }
            }
            let town = world.cell_at_block(hx, hy).unwrap();
            assert_eq!(town.kind, 1, "{}", chapter.name);
            let hub = [i64::from(hx) << 16, i64::from(hy) << 16, 0];
            assert_eq!(chapter_for_inn(SEED, hub), Some(i));
            assert_eq!(chapter_for_inn(SEED + 1, hub), None);
            let p = world.nearest_climate_point(hx, hy).unwrap();
            let correct = match i {
                0 => p.elevation >= 0 && (0.3..0.8).contains(&p.b),
                1 => p.a < 0.2 && p.b > 0.8 && p.elevation >= 0 && p.flag == 0,
                2 => p.b < 0.2 && p.elevation >= 0,
                3 => p.a > 0.8 && p.b > 0.8 && p.elevation >= 0,
                4 => p.elevation < 0,
                5 => p.flag == 1,
                _ => unreachable!(),
            };
            assert!(correct, "wrong climate for {}: {p:?}", chapter.name);
            for (slot, dungeon) in chapter.dungeons.iter().enumerate() {
                let [zx, zy] = dungeon.zone;
                assert_eq!(dungeon_at(SEED, zx, zy), Some((i, slot)));
                assert_eq!(dungeon_at(0, zx, zy), None);
                assert!((1..=4).contains(&(dungeon.level - previous_level)));
                previous_level = dungeon.level;
            }
            for pos in chapter.dungeons.iter().map(|d| d.center()).chain([chapter.arena]) {
                let [bx, by] = pos;
                let [zx, zy] = pos.map(|v| v >> 8);
                assert!(used.insert([zx, zy]));
                assert_eq!(world.nearest_climate_point(bx, by).unwrap().seed, p.seed);
                let record = world.region(zx >> 6, zy >> 6).unwrap().zones[((zx & 63) * 64 + (zy & 63)) as usize];
                assert_eq!(record.kind, 0, "overlaps a native site in {}", chapter.name);
                assert!(world.base_height(bx, by) > 0.0, "submerged site in {}", chapter.name);
            }
            assert!((1..=4).contains(&(chapter.boss_level - previous_level)));
            previous_level = chapter.boss_level;
        }
    }
}
