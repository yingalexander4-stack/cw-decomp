//! Read-only expedition notes shown with the Escape menu and its system panel.
use super::{FrameInputs, FrameOutput, GameUi, start_menu::MenuItem};
use cw_world::{campaign, campaign_encounter::BOSS_NAMES, campaign_progress::Progress};
use glam::Vec2;

struct Entry {
    title: String,
    task: String,
    detail: String,
}

fn journal(seed: i32, progress: Progress, known: u32) -> Entry {
    let route = campaign::chapters(seed);
    let Some(chapter) = route.get(progress.chapter) else {
        return Entry {
            title: "Main quest - Complete".into(),
            task: "You defeated all six biome champions.".into(),
            detail: "The lands beyond the six biomes await.".into(),
        };
    };
    let count = progress.cleared.count_ones();
    let (task, detail) = if progress.summoned {
        (
            format!("Defeat the {}.", BOSS_NAMES[progress.chapter]),
            format!(
                "Find the champion's mark on your map (Lv. {}).",
                chapter.boss_level
            ),
        )
    } else if count == 3 {
        (
            format!(
                "Bring word of your victories to the {} innkeeper.",
                chapter.name
            ),
            "Site guardians defeated 3/3".into(),
        )
    } else if !progress.revealed {
        let task = if progress.chapter == 0 {
            "Speak to the Grasslands innkeeper.".into()
        } else {
            format!("Travel to the {} and speak to its innkeeper.", chapter.name)
        };
        let detail = if count > 0 {
            format!("Site guardians defeated {count}/3")
        } else {
            "Look for the inn on your map.".into()
        };
        (task, detail)
    } else {
        let site = chapter
            .dungeons
            .iter()
            .filter(|d| progress.cleared & (1 << d.slot) == 0)
            .min_by_key(|d| d.level)
            .expect("a current chapter with an uncleared guardian");
        let name = if known & (1 << (3 * progress.chapter + site.slot)) != 0 {
            site.name.to_string()
        } else {
            "Unexplored site".into()
        };
        (
            format!("Defeat the guardians at the marked sites ({count}/3)."),
            format!("Suggested visit - {name} (Lv. {})", site.level),
        )
    };
    Entry {
        title: format!("Main quest - {}", chapter.name),
        task,
        detail,
    }
}

impl Entry {
    fn rows(&self, width: f32, measure: &dyn Fn(&str, f32) -> f32) -> (Vec<MenuItem>, f32) {
        let mut items = Vec::new();
        let mut y = 8.;
        for (text, size, color) in [
            (&self.title, 15., [1., 0.84, 0.44, 1.]),
            (&self.task, 13., [1.; 4]),
            (&self.detail, 11., [0.77, 0.84, 0.86, 1.]),
        ] {
            let mut line = String::new();
            let mut push = |text: String| {
                y += size + 3.;
                items.push(MenuItem {
                    text: text.into(),
                    pos: Vec2::new(width / 2., y),
                    size,
                    outline: 2.,
                    color,
                });
            };
            for word in text.split_whitespace() {
                let combined = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && measure(&combined, size) > width - 24. {
                    push(std::mem::take(&mut line));
                    line.push_str(word);
                } else {
                    line = combined;
                }
            }
            push(line);
            y += 3.;
        }
        (items, y + 8.)
    }
}

pub(super) fn update(ui: &mut GameUi, input: &FrameInputs<'_>, out: &mut FrameOutput) {
    let open = (ui.system_menu || ui.visible(ui.m.system_panel))
        && !ui.visible(ui.m.options_panel)
        && !ui.visible(ui.m.dragon_travel_panel);
    let state = input.expedition.filter(|_| open).zip(input.world);
    ui.set_visible(ui.m.main_quest_panel, state.is_some());
    let Some(((progress, known), world)) = state else {
        return;
    };
    let Some(panel) = ui.m.main_quest_panel.and_then(|n| ui.gui.nodes[n].widget) else {
        return;
    };
    let screen = input.client.as_vec2();
    // Above the centered system menu on ordinary windows. On short widescreen
    // windows the left margin leaves room for both panels and the bottom shortcuts.
    let flank = screen.y < 420. && screen.x >= 700.;
    let width = if flank {
        (screen.x - 150.) * 0.5 - 22.
    } else {
        screen.x - 16.
    }
    .clamp(1., 408.);
    let entry = journal(world.seeds.seed(), progress, known);
    let (rows, height) = entry.rows(width, &|text, size| ui.fonts.measure(text, size, 2.));
    let size = Vec2::new(width, height);
    let pos = if flank {
        Vec2::new(
            (screen.x - 150.) * 0.5 - width - 10.,
            (screen.y - height) * 0.5,
        )
    } else {
        Vec2::new(
            (screen.x - width) * 0.5,
            ((screen.y - 120.) * 0.5 - height - 12.).max(4.),
        )
    };
    for widget in [Some(panel), ui.m.main_quest].into_iter().flatten() {
        if ui.gui.get_size(widget) != size {
            ui.gui.set_size(widget, size, true);
        }
    }
    if ui.gui.get_position(panel) != pos {
        ui.gui.set_position_xy(panel, pos.x, pos.y, true);
    }
    out.main_quest = rows;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{GameView, flow, members::NoPlx};
    use cw_ui::widget::Gui;
    use glam::IVec2;

    #[test]
    fn main_quest_wraps_long_discovered_names_inside_the_panel() {
        let entry = Entry {
            title: "Main quest - Lavalands".into(),
            task: "Defeat the guardians at the marked sites (2/3).".into(),
            detail: "Suggested visit - Arumor Obsidian Cathedral (Lv. 65)".into(),
        };
        let measure = |s: &str, size| s.len() as f32 * size * 0.6;
        let (rows, height) = entry.rows(230., &measure);
        assert!(rows.len() > 3);
        assert!(rows.iter().all(|line| measure(&line.text, line.size) <= 206.));
        assert!(rows.windows(2).all(|pair| pair[1].pos.y - pair[0].pos.y >= pair[1].size));
        assert!(rows.last().unwrap().pos.y + 4. <= height);
    }

    #[test]
    fn main_quest_follows_the_current_chapter_even_if_guardians_die_out_of_order() {
        for seed in [0, 26879] {
            let chapters = campaign::chapters(seed);
            let mut p = Progress::default();
            assert!(journal(seed, p, 0).task.contains("Grasslands innkeeper"));
            for (i, chapter) in chapters.iter().enumerate() {
                p = Progress {
                    chapter: i,
                    ..Default::default()
                };
                if i > 0 {
                    let travel = journal(seed, p, 0);
                    assert!(
                        travel.task.contains("Travel to") && travel.task.contains(chapter.name)
                    );
                }
                p.cleared = 0b010;
                assert!(journal(seed, p, 0).detail.contains("1/3"));
                p = p.after_inn_visit(i);
                let unreached = journal(seed, p, 0);
                assert!(
                    unreached.task.contains("1/3") && unreached.detail.contains("Unexplored site")
                );
                assert!(
                    !unreached
                        .detail
                        .contains(&chapter.dungeons[0].name.to_string())
                );
                assert!(
                    journal(seed, p, 1 << (i * 3))
                        .detail
                        .contains(&chapter.dungeons[0].name.to_string())
                );
                p.cleared = 7;
                assert!(journal(seed, p, 0).task.contains("innkeeper"));
                p = p.after_inn_visit(i);
                assert!(journal(seed, p, 0).task.contains(BOSS_NAMES[i]));
            }
            p = Progress {
                chapter: chapters.len(),
                ..Default::default()
            };
            assert!(journal(seed, p, 0).title.ends_with("Complete"));
        }
    }

    #[test]
    fn main_quest_is_read_only_for_every_class_and_hides_when_the_menu_closes() {
        let world = cw_world::World::new(26879);
        for dragon in [false, true] {
            let mut game = GameView::default();
            let mut ui = GameUi::new(Gui::new(), &mut NoPlx, &game);
            let m = ui.m.clone();
            ui.set_visible(m.start_root, false);
            ui.set_visible(m.gui_root, true);
            if dragon {
                game.dragon_routes = Some((26879, 0));
                game.player.0[0x54..0x58].copy_from_slice(&cw_world::dragon::ENTITY.to_le_bytes());
                game.player.0[0x15c..0x160].copy_from_slice(&10000f32.to_le_bytes());
            }
            let mut rng = world.rng;
            let mut input = FrameInputs::basic(&mut rng, 1., 16, IVec2::new(320, 480));
            input.expedition = Some((world.progress, 0));
            input.world = Some(&world);
            assert!(flow::on_key_down(&mut ui, &mut game, 0x1b));
            assert_eq!(ui.visible(m.system_panel), dragon);
            let mut out = FrameOutput::default();
            update(&mut ui, &input, &mut out);
            assert!(!out.main_quest.is_empty() && ui.visible(m.main_quest_panel));
            let panel = m.main_quest_panel.unwrap();
            let widget = ui.gui.nodes[panel].widget.unwrap();
            let corner = ui.gui.get_position(widget);
            let size = ui.gui.get_size(widget);
            assert!(corner.x >= 0. && corner.x + size.x <= 320.);
            assert!(corner.y + size.y < (480. - 120.) / 2.);
            assert!(ui.gui.hit_test(panel, corner + size / 2., 0).is_none());
            input.expedition = None;
            update(&mut ui, &input, &mut FrameOutput::default());
            assert!(!ui.visible(m.main_quest_panel));
            input.expedition = Some((world.progress, 0));
            assert!(flow::on_key_down(&mut ui, &mut game, 0x1b));
            update(&mut ui, &input, &mut FrameOutput::default());
            assert!(!ui.visible(m.main_quest_panel));
        }
    }
}
