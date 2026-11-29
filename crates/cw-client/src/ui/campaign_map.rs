//! Full-map destinations shared by the six chapters of the innkeeper's quest.

#[cfg(test)]
use cw_world::campaign::SEED;
use cw_world::campaign::{DungeonName, chapters, dungeon_at, village_shard_at};
use cw_world::campaign_encounter::BOSS_NAMES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    Swords,
    Cleared,
    Inn,
    Boss,
}

impl Symbol {
    pub fn texture(self) -> cw_render::frame::TextureRef {
        match self {
            Self::Swords | Self::Cleared => crate::assets::CHECKPOINT_TEXTURE,
            Self::Inn => crate::assets::INN_TEXTURE,
            Self::Boss => crate::assets::CAMPAIGN_BOSS_TEXTURE,
        }
    }

    pub fn tint(self) -> [f32; 4] {
        if self == Self::Cleared {
            [0.57, 0.85, 0.60, 0.82]
        } else {
            [1.0; 4]
        }
    }

    pub fn label_color(self) -> [f32; 4] {
        match self {
            Self::Swords => [1.0, 0.82, 0.35, 1.0],
            Self::Cleared => [0.59, 0.93, 0.65, 1.0],
            Self::Inn => [0.59, 0.90, 1.00, 1.0],
            Self::Boss => [1.0, 0.57, 0.43, 1.0],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Destination {
    pub position: [i64; 3],
    /// True for objectives in the current briefing.
    pub edge_guidance: bool,
    pub label: Option<String>,
    pub symbol: Symbol,
}

/// Replaced zone labels may also be present in saved native map tiles.
pub fn replaces_zone_site(world: &cw_world::World, zx: i32, zy: i32) -> bool {
    world.campaign_terrain && dungeon_at(world.seeds.seed(), zx, zy).or_else(|| village_shard_at(world.seeds.seed(),zx,zy)).is_some()
}

/// A site is reached at its gate or inside its footprint. Loading a neighbouring chunk,
/// opening the map, or having another player visit does not discover it for this character.
pub fn visit(world: &cw_world::World, pos: [i64; 3]) -> Option<(u32, DungeonName)> {
    if !world.campaign_terrain {
        return None;
    }
    let [x, y, _] = pos.map(|v| (v >> 16) as i32);
    let (chapter, slot) = dungeon_at(world.seeds.seed(), x >> 8, y >> 8).or_else(|| village_shard_at(world.seeds.seed(), x >> 8, y >> 8))?;
    let site = chapters(world.seeds.seed())[chapter].dungeons[slot];
    cw_world::campaign_dungeon::discovered_at(world.zone(x >> 8, y >> 8), &site, x, y)
        .then_some((1 << (chapter * 3 + slot), site.name))
}

pub fn destinations(world: &cw_world::World, discovered: u32) -> Vec<Destination> {
    if !world.campaign_terrain {
        return Vec::new();
    }
    let route = chapters(world.seeds.seed());
    let progress = world.progress;
    let mut markers = Vec::with_capacity(3 * progress.chapter.min(route.len()) + 4);
    let mut mark = |[x, y]: [i32; 2], label, symbol, edge_guidance| {
        // The checkpoint approach may be graded below a hillside or raised over
        // water. Match the loaded map surface, including a raised inn or boss pier.
        let z = world
            .column(x, y)
            .map_or_else(
                || world.base_height(x, y),
                |column| {
                    let depth = column
                        .blocks
                        .iter()
                        .rposition(|b| b[3] & 31 != 0)
                        .map_or(0, |i| i + 1);
                    (column.height + depth as i32) as f32
                },
            )
            .max(0.0);
        markers.push(Destination {
            position: [i64::from(x) << 16, i64::from(y) << 16, (z * 65536.0) as i64],
            label,
            symbol,
            edge_guidance,
        });
    };
    for (c, chapter) in route.iter().enumerate() {
        for (i, dungeon) in chapter.dungeons.iter().enumerate() {
            let known = discovered & (1 << (c * 3 + i)) != 0;
            let active = c == progress.chapter && progress.revealed;
            if !active && c >= progress.chapter && !known {
                continue;
            }
            let cleared =
                c < progress.chapter || (c == progress.chapter && progress.cleared & (1 << i) != 0);
            let label = (known || active).then(|| {
                let mut label = if known {
                    format!("{} (Lv. {})", dungeon.name, dungeon.level)
                } else {
                    format!("Unexplored site (Lv. {})", dungeon.level)
                };
                if cleared {
                    label.push_str(" - Cleared");
                } else if known && active {
                    if cw_world::campaign_dungeon::village(c, i, dungeon.variant) {
                        label.push_str(if (c, i) == (1, 0) { " - Guardian on the bridge" } else { " - Guardian in the centre" });
                    } else if world.dungeon_access.is_open(c, i) {
                        label.push_str(" - Guardian door open");
                    } else {
                        let visited = world.dungeon_access.visit_mask(c, i).count_ones();
                        let rooms = cw_world::campaign_dungeon::room_count(c, i) - 1;
                        let required = cw_world::dungeon_access::required_room_visits(rooms);
                        if visited as usize >= required {
                            label.push_str(" - Defeat half the guards");
                        } else {
                            label.push_str(&format!(" - {visited}/{required} rooms explored"));
                        }
                    }
                }
                label
            });
            mark(
                dungeon.entrance(),
                label,
                if cleared {
                    Symbol::Cleared
                } else {
                    Symbol::Swords
                },
                active,
            );
        }
    }
    let Some(chapter) = route.get(progress.chapter) else {
        return markers;
    };
    if progress.summoned {
        mark(
            chapter.arena,
            Some(format!(
                "{} (Lv. {})",
                BOSS_NAMES[progress.chapter], chapter.boss_level
            )),
            Symbol::Boss,
            true,
        );
    } else if !progress.revealed || progress.cleared == 7 {
        mark(
            cw_world::campaign_encounter::hub_position(world, progress.chapter),
            Some(format!("{} innkeeper", chapter.name)),
            Symbol::Inn,
            true,
        );
    }
    markers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_crossing_the_footprint_reveals_a_dungeon_name() {
        for seed in [SEED, 7, -909] {
            let mut world = cw_world::World::new(seed);
            world.progress.revealed = true;
            let sites = chapters(seed)[0].dungeons;
            let site = sites[1];
            let at = |[x, y]: [i32; 2]| [i64::from(x) << 16, i64::from(y) << 16, 0];
            for (c, chapter) in chapters(seed).iter().enumerate() {
                for (slot, dungeon) in chapter.dungeons.iter().enumerate() {
                    let bit = 1 << (c * 3 + slot);
                    assert_eq!(visit(&world, at(dungeon.entrance())), Some((bit, dungeon.name)));
                    assert!(visit(&world, at(dungeon.zone.map(|z| z * 256 + 1))).is_none());
                }
            }
            let pos = at(site.entrance());
            let (mask, name) = visit(&world, pos).unwrap();
            assert_eq!((mask, name), (2, site.name));
            let markers = destinations(&world, mask);
            for (i, d) in sites.iter().enumerate() {
                let label = markers[i].label.as_deref().unwrap();
                assert_eq!(label.contains(&d.name.to_string()), i == 1);
                assert!(label.contains(&format!("Lv. {}", d.level)));
            }
            world.progress.revealed = false;
            let markers = destinations(&world, mask);
            assert!(markers.iter().any(
                |m| !m.edge_guidance && m.label.as_ref().is_some_and(|s| s.contains(&site.name.to_string()))
            ));
            world.campaign_terrain = false;
            assert!(visit(&world, pos).is_none());
        }
    }

    #[test]
    fn the_watchtower_map_shows_the_exploration_target_then_the_guard_requirement() {
        let mut world = cw_world::World::new(SEED);
        world.progress.revealed = true;
        let label = |w: &cw_world::World| destinations(w, 1)[0].label.clone().unwrap();
        assert!(label(&world).ends_with("0/2 rooms explored"));
        let mut record = world.dungeon_access.encode();
        // The first and last ordinary rooms count, regardless of which wing was skipped.
        record[..4].copy_from_slice(&0b101u32.to_le_bytes());
        world.dungeon_access = cw_world::dungeon_access::DungeonAccess::decode(&record).unwrap();
        assert!(label(&world).ends_with("Defeat half the guards"));
        record[72..].copy_from_slice(&1u32.to_le_bytes());
        world.dungeon_access = cw_world::dungeon_access::DungeonAccess::decode(&record).unwrap();
        assert!(label(&world).ends_with("Guardian door open"));
    }

    #[test]
    fn swords_pin_to_the_graded_entrance_in_a_loaded_zone() {
        let mut world = cw_world::World::new(SEED);
        let dungeon = chapters(SEED)[0].dungeons[0];
        let [x, y] = dungeon.entrance();
        let mut zone = cw_world::zone::Zone::new(dungeon.zone[0], dungeon.zone[1]);
        let column = zone.column_mut(x, y);
        column.height = 23;
        column.blocks = vec![[80, 120, 100, 1], [0, 0, 0, 0]];
        world.insert_zone(Box::new(zone));
        world.progress.revealed = true;
        assert_eq!(destinations(&world, 0)[0].position[2], 24 << 16);
    }

    #[test]
    fn inn_briefing_and_returns_update_the_map_for_each_chapter() {
        let mut world = cw_world::World::new(SEED);
        let route = chapters(SEED);
        for (index, chapter) in route.iter().enumerate() {
            world.progress = Default::default();
            world.progress.chapter = index;
            let marks = destinations(&world, 0);
            let (history, marks) = marks.split_at(3 * index);
            assert!(
                history
                    .iter()
                    .all(|m| m.symbol == Symbol::Cleared && m.label.is_none())
            );
            assert_eq!(marks.len(), 1);
            assert_eq!(marks[0].symbol, Symbol::Inn);
            assert_eq!(marks[0].position[0] >> 16, i64::from(chapter.hub[0]));

            world.progress.revealed = true;
            world.progress.cleared = 1;
            let marks = destinations(&world, 0);
            let marks = &marks[index * 3..];
            assert_eq!(marks.len(), 3);
            for (i, mark) in marks.iter().enumerate() {
                let d = &chapter.dungeons[i];
                assert_eq!(
                    mark.symbol,
                    if i == 0 {
                        Symbol::Cleared
                    } else {
                        Symbol::Swords
                    }
                );
                assert!(
                    mark.label
                        .as_ref()
                        .unwrap()
                        .contains(&format!("Lv. {}", d.level))
                );
                assert_eq!(
                    [mark.position[0] >> 16, mark.position[1] >> 16],
                    d.entrance().map(i64::from)
                );
            }

            world.progress.cleared = 7;
            assert_eq!(destinations(&world, 0).last().unwrap().symbol, Symbol::Inn);
            world.progress.summoned = true;
            assert_eq!(destinations(&world, 0).last().unwrap().symbol, Symbol::Boss);
        }
        world.progress.chapter = route.len();
        let history = destinations(&world, 0);
        assert_eq!(history.len(), 18);
        for (mark, dungeon) in history.iter().zip(route.iter().flat_map(|c| &c.dungeons)) {
            assert_eq!(
                [mark.position[0] >> 16, mark.position[1] >> 16],
                dungeon.entrance().map(i64::from)
            );
            assert!(mark.symbol == Symbol::Cleared && mark.label.is_none());
        }
        world.campaign_terrain = false;
        assert!(destinations(&world, 0).is_empty());
        assert_eq!(
            destinations(&cw_world::World::new(7), 0)[0].symbol,
            Symbol::Inn
        );
    }
}
