//! Full-map destinations shared by the six chapters of the innkeeper's quest.

use cw_world::campaign::{CHAPTERS, SEED};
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
    /// Active destinations carry a label and edge guidance. A completed chapter leaves only its landscape icon.
    pub label: Option<String>,
    pub symbol: Symbol,
}

pub fn destinations(world: &cw_world::World) -> Vec<Destination> {
    if world.seeds.seed() != SEED || !world.campaign_terrain {
        return Vec::new();
    }
    let progress = world.progress;
    let mut markers = Vec::with_capacity(3 * progress.chapter.min(CHAPTERS.len()) + 4);
    let mut mark = |[x, y]: [i32; 2], label, symbol| {
        // The checkpoint approach may be graded below a hillside or raised over
        // water. Match the loaded map surface, including a raised inn or boss pier.
        let z = world
            .column(x, y)
            .map_or_else(
                || world.base_height(x, y),
                |column| {
                    let depth = column.blocks.iter().rposition(|b| b[3] & 31 != 0).map_or(0, |i| i + 1);
                    (column.height + depth as i32) as f32
                },
            )
            .max(0.0);
        markers.push(Destination {
            position: [i64::from(x) << 16, i64::from(y) << 16, (z * 65536.0) as i64],
            label,
            symbol,
        });
    };
    for finished in CHAPTERS.iter().take(progress.chapter) {
        for dungeon in &finished.dungeons {
            mark(dungeon.entrance(), None, Symbol::Cleared);
        }
    }
    let Some(chapter) = CHAPTERS.get(progress.chapter) else { return markers };
    if progress.revealed {
        for (i, dungeon) in chapter.dungeons.iter().enumerate() {
            let cleared = progress.cleared & (1 << i) != 0;
            let mut label = format!("{} (Lv. {})", dungeon.name, dungeon.level);
            if cleared {
                label.push_str(" - Cleared");
            }
            mark(
                dungeon.entrance(),
                Some(label),
                if cleared { Symbol::Cleared } else { Symbol::Swords },
            );
        }
    }
    if progress.summoned {
        mark(
            chapter.arena,
            Some(format!("{} (Lv. {})", BOSS_NAMES[progress.chapter], chapter.boss_level)),
            Symbol::Boss,
        );
    } else if !progress.revealed || progress.cleared == 7 {
        mark(
            cw_world::campaign_encounter::hub_position(world, progress.chapter),
            Some(format!("{} innkeeper", chapter.name)),
            Symbol::Inn,
        );
    }
    markers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swords_pin_to_the_graded_entrance_in_a_loaded_zone() {
        let mut world = cw_world::World::new(SEED);
        let dungeon = CHAPTERS[0].dungeons[0];
        let [x, y] = dungeon.entrance();
        let mut zone = cw_world::zone::Zone::new(dungeon.zone[0], dungeon.zone[1]);
        let column = zone.column_mut(x, y);
        column.height = 23;
        column.blocks = vec![[80, 120, 100, 1], [0, 0, 0, 0]];
        world.insert_zone(Box::new(zone));
        world.progress.revealed = true;
        assert_eq!(destinations(&world)[0].position[2], 24 << 16);
    }

    #[test]
    fn inn_briefing_and_returns_update_the_map_for_each_chapter() {
        let mut world = cw_world::World::new(SEED);
        for (index, chapter) in CHAPTERS.iter().enumerate() {
            world.progress = Default::default();
            world.progress.chapter = index;
            let marks = destinations(&world);
            let (history, marks) = marks.split_at(3 * index);
            assert!(history.iter().all(|m| m.symbol == Symbol::Cleared && m.label.is_none()));
            assert_eq!(marks.len(), 1);
            assert_eq!(marks[0].symbol, Symbol::Inn);
            assert_eq!(marks[0].position[0] >> 16, i64::from(chapter.hub[0]));

            world.progress.revealed = true;
            world.progress.cleared = 1;
            let marks = destinations(&world);
            let marks = &marks[index * 3..];
            assert_eq!(marks.len(), 3);
            for (i, mark) in marks.iter().enumerate() {
                let d = &chapter.dungeons[i];
                assert_eq!(mark.symbol, if i == 0 { Symbol::Cleared } else { Symbol::Swords });
                assert!(mark.label.as_ref().unwrap().contains(&format!("Lv. {}", d.level)));
                assert_eq!(
                    [mark.position[0] >> 16, mark.position[1] >> 16],
                    d.entrance().map(i64::from)
                );
            }

            world.progress.cleared = 7;
            assert_eq!(destinations(&world).last().unwrap().symbol, Symbol::Inn);
            world.progress.summoned = true;
            assert_eq!(destinations(&world).last().unwrap().symbol, Symbol::Boss);
        }
        world.progress.chapter = CHAPTERS.len();
        let history = destinations(&world);
        assert_eq!(history.len(), 18);
        for (mark, dungeon) in history.iter().zip(CHAPTERS.iter().flat_map(|c| &c.dungeons)) {
            assert_eq!([mark.position[0] >> 16, mark.position[1] >> 16], dungeon.entrance().map(i64::from));
            assert!(mark.symbol == Symbol::Cleared && mark.label.is_none());
        }
        world.campaign_terrain = false;
        assert!(destinations(&world).is_empty());
        assert!(destinations(&cw_world::World::new(7)).is_empty());
    }
}
