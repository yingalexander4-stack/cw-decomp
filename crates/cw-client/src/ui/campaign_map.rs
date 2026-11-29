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
    SealedGuardian,
    Guardian,
}

impl Symbol {
    pub fn is_guardian(self) -> bool {
        matches!(self, Self::Guardian | Self::SealedGuardian)
    }

    pub fn size(self) -> f32 {
        if self.is_guardian() { 21.0 } else { super::map_overlay::QUEST_ICON_SIZE }
    }

    pub fn texture(self) -> cw_render::frame::TextureRef {
        match self {
            Self::Swords | Self::Cleared => crate::assets::CHECKPOINT_TEXTURE,
            Self::Inn => crate::assets::INN_TEXTURE,
            Self::Boss | Self::Guardian | Self::SealedGuardian => crate::assets::CAMPAIGN_BOSS_TEXTURE,
        }
    }

    pub fn tint(self) -> [f32; 4] {
        match self {
            Self::Cleared => [0.57, 0.85, 0.60, 0.82],
            Self::SealedGuardian => [0.72, 0.75, 0.90, 0.95],
            _ => [1.0; 4],
        }
    }

    pub fn label_color(self) -> [f32; 4] {
        match self {
            Self::Swords => [1.0, 0.82, 0.35, 1.0],
            Self::Cleared => [0.59, 0.93, 0.65, 1.0],
            Self::Inn => [0.59, 0.90, 1.00, 1.0],
            Self::Boss | Self::Guardian => [1.0, 0.57, 0.43, 1.0],
            Self::SealedGuardian => [0.80, 0.83, 0.96, 1.0],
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

pub fn destinations(
    world: &cw_world::World, discovered: u32,
    entities: &std::collections::BTreeMap<i64, cw_net::entity::EntityData>,
) -> Vec<Destination> {
    if !world.campaign_terrain {
        return Vec::new();
    }
    let route = chapters(world.seeds.seed());
    let progress = world.progress;
    let access = world.visible_dungeon_access();
    let dragon_at = world.local_player.and_then(|id| entities.get(&id))
        .filter(|e| cw_sim::dragon::living(e))
        .map(crate::scene::entity_pos);
    let mut guardians = Vec::new();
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
            let village = cw_world::campaign_dungeon::village(c, i, dungeon.variant);
            let open = village || access.is_open(c, i);
            let rooms_left = (!cleared && !open).then(|| {
                let ordinary = cw_world::campaign_dungeon::room_count(c, i) - 1;
                let required = cw_world::dungeon_access::required_room_visits(ordinary);
                let visited = access.visit_mask(c, i).count_ones() as usize;
                match required.saturating_sub(visited) {
                    0 => "0 rooms left - defeat half the guards".into(),
                    1 => "1 room left".into(),
                    n => format!("{n} rooms left"),
                }
            });
            // Active quest markers exist before their zones stream in. While a
            // guardian is in combat, use the replicated creature's current position.
            let id = cw_world::campaign_dungeon::boss_id(c, i);
            let actor = entities.get(&id);
            let alive = actor.is_none_or(|e| crate::player::f32_at(&e.0, crate::player::ent::HP) > 0.);
            let practice = known && c > progress.chapter && (actor.is_some()
                || access.visit_mask(c, i) != 0
                || dragon_at.is_some_and(|p| cw_world::campaign_dungeon::visiting(dungeon, p)));
            let show_guardian = active || known && c == progress.chapter || practice;
            if !cleared && alive && show_guardian {
                guardians.push(Destination {
                    position: actor.map(crate::scene::entity_pos)
                        .unwrap_or_else(|| cw_world::campaign_dungeon::guardian_position(world, dungeon)),
                    edge_guidance: false,
                    symbol: if open { Symbol::Guardian } else { Symbol::SealedGuardian },
                    label: Some(match &rooms_left {
                        Some(left) => format!("Sealed guardian - {left}"),
                        None => "Dungeon guardian".into(),
                    }),
                });
            }
            let label = (known || active).then(|| {
                let mut label = if known {
                    format!("{} (Lv. {})", dungeon.name, dungeon.level)
                } else {
                    format!("Unexplored site (Lv. {})", dungeon.level)
                };
                if cleared {
                    label.push_str(" - Cleared");
                } else if show_guardian {
                    if let Some(left) = &rooms_left {
                        label.push_str(" - ");
                        label.push_str(left);
                    } else if village {
                        label.push_str(if (c, i) == (1, 0) { " - Guardian on the bridge" } else { " - Guardian in the centre" });
                    } else {
                        label.push_str(" - Guardian door open");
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
    markers.extend(guardians);
    markers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn destinations(world: &cw_world::World, discovered: u32) -> Vec<Destination> {
        super::destinations(world, discovered, &Default::default())
    }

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
        assert!(label(&world).ends_with("2 rooms left"));
        assert!(destinations(&world, 0).iter().any(|m| m.symbol == Symbol::SealedGuardian
            && m.label.as_deref() == Some("Sealed guardian - 2 rooms left")));
        let mut record = world.dungeon_access.encode();
        record[..4].copy_from_slice(&1u32.to_le_bytes());
        world.dungeon_access = cw_world::dungeon_access::DungeonAccess::decode(&record).unwrap();
        assert!(label(&world).ends_with("1 room left"));
        // The first and last ordinary rooms count, regardless of which wing was skipped.
        record[..4].copy_from_slice(&0b101u32.to_le_bytes());
        world.dungeon_access = cw_world::dungeon_access::DungeonAccess::decode(&record).unwrap();
        assert!(label(&world).ends_with("0 rooms left - defeat half the guards"));
        record[72..].copy_from_slice(&1u32.to_le_bytes());
        world.dungeon_access = cw_world::dungeon_access::DungeonAccess::decode(&record).unwrap();
        assert!(label(&world).ends_with("Guardian door open"));
    }

    #[test]
    fn guided_castle_marks_its_future_guardian_room_before_the_guardian_spawns() {
        let mut world = cw_world::World::new(SEED);
        world.progress.revealed = true;
        let dungeon = chapters(SEED)[0].dungeons[2];
        let guardian = cw_world::campaign_dungeon::guardian_position(&world, &dungeon);
        let marks = destinations(&world, 0);
        assert!(marks.iter().any(|m| m.symbol == Symbol::SealedGuardian && m.position == guardian));
        assert!(marks[2].label.as_deref().unwrap().ends_with("6 rooms left"));
    }

    #[test]
    fn a_practice_dragon_sees_the_future_vault_before_its_first_kill() {
        let mut world = cw_world::World::new(SEED);
        world.local_player = Some(1);
        let (chapter, slot) = (1, 2);
        let dungeon = chapters(SEED)[chapter].dungeons[slot];
        let mut dragon = cw_net::EntityData::constructed();
        dragon.0[0x54..0x58].copy_from_slice(&cw_world::dragon::ENTITY.to_le_bytes());
        dragon.0[crate::player::ent::HP..crate::player::ent::HP + 4].copy_from_slice(&10000f32.to_le_bytes());
        for (axis, coord) in dungeon.entrance().into_iter().enumerate() {
            dragon.0[8 * axis..8 * axis + 8].copy_from_slice(&(i64::from(coord) << 16).to_le_bytes());
        }
        let known = 1 << (chapter * 3 + slot);
        assert!(destinations(&world, known).iter().all(|m| !m.symbol.is_guardian()));
        let marks = super::destinations(&world, known, &[(1, dragon)].into_iter().collect());
        let chamber = cw_world::campaign_dungeon::guardian_position(&world, &dungeon);
        assert!(marks.iter().any(|m| m.symbol == Symbol::SealedGuardian && m.position == chamber));
    }

    #[test]
    fn marked_guardian_tracks_the_live_actor_then_disappears_on_clearance() {
        use crate::player::ent;
        use cw_net::EntityData;
        use std::collections::BTreeMap;
        let mut world = cw_world::World::new(SEED);
        world.progress.revealed = true;
        let d = chapters(SEED)[0].dungeons[0];
        let id = cw_world::campaign_dungeon::boss_id(0, 0);
        let guard = |w: &cw_world::World, actors: &BTreeMap<_, _>| {
            super::destinations(w, 0, actors).into_iter().filter(|m| m.symbol.is_guardian()).collect::<Vec<_>>()
        };
        let mut actors = BTreeMap::new();
        let pins = guard(&world, &actors);
        assert_eq!(pins.len(), 3);
        assert_eq!(pins[0].symbol, Symbol::SealedGuardian);
        assert_eq!(pins[0].position, cw_world::campaign_dungeon::guardian_position(&world, &d));
        let mut actor = EntityData::default();
        actor.0[ent::HP..ent::HP + 4].copy_from_slice(&100.0f32.to_le_bytes());
        let position = [491_331i64, 587_201, 1_897_390];
        for (i, coordinate) in position.iter().enumerate() {
            actor.0[i * 8..i * 8 + 8].copy_from_slice(&coordinate.to_le_bytes());
        }
        actors.insert(id, actor);
        let mut state = world.dungeon_access.encode();
        state[72..].copy_from_slice(&1u32.to_le_bytes());
        world.dungeon_access = cw_world::dungeon_access::DungeonAccess::decode(&state).unwrap();
        let moving = guard(&world, &actors);
        assert_eq!(moving[0].symbol, Symbol::Guardian);
        assert_eq!(moving[0].position, position);
        actors.get_mut(&id).unwrap().0[ent::HP..ent::HP + 4].fill(0);
        assert_eq!(guard(&world, &actors).len(), 2);
        world.progress.cleared = 1;
        assert_eq!(guard(&world, &BTreeMap::new()).len(), 2);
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
            assert_eq!(marks.iter().filter(|m| matches!(m.symbol, Symbol::Guardian | Symbol::SealedGuardian)).count(), 2);
            let marks = &marks[index * 3..index * 3 + 3];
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
