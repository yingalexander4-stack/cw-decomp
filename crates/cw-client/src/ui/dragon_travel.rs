//! The playtest dragon's travel board. Row hits use the same panel-local
//! coordinates as their labels, including after a resize or GUI scaling.
use super::{GameUi, GameView, UiAction, start_menu::MenuItem};
use glam::Vec2;

pub(super) const SIZE: Vec2 = Vec2::new(608., 390.);
const TOP: f32 = 52.;
const GROUP: f32 = 104.;
const ROW: f32 = 19.;
const WHITE: [f32; 4] = [1.; 4];
const GOLD: [f32; 4] = [1., 0.84, 0.44, 1.];
const HOVER: [f32; 4] = [0.2, 1., 1., 1.];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Dungeon(usize, usize),
    Inn(usize),
    Close,
}

fn target(cursor: Vec2, width: f32) -> Option<Target> {
    if cursor.x < 5. || cursor.x >= width - 5. {
        return None;
    }
    if (SIZE.y - 32. ..SIZE.y - 5.).contains(&cursor.y) {
        return ((cursor.x - width / 2.).abs() < 38.).then_some(Target::Close);
    }
    let col = usize::from(cursor.x >= width / 2.);
    for group in 0..3 {
        let header = TOP + group as f32 * GROUP;
        let inn = header + 4. * ROW;
        if (inn - 14. ..inn + 5.).contains(&cursor.y) {
            return Some(Target::Inn(group * 2 + col));
        }
        for slot in 0..3 {
            let y = header + (slot + 1) as f32 * ROW;
            if (y - 14. ..y + 5.).contains(&cursor.y) {
                return Some(Target::Dungeon(group * 2 + col, slot));
            }
        }
    }
    None
}

pub(super) fn rows(
    seed: i32,
    known: u32,
    cursor: Vec2,
    width: f32,
    measure: &dyn Fn(&str, f32) -> f32,
) -> Vec<MenuItem> {
    let hovered = target(cursor, width);
    let mut items = Vec::with_capacity(32);
    let mut label = |text: String, x: f32, y: f32, size: f32, color| {
        items.push(MenuItem {
            text: text.into(),
            pos: Vec2::new(x, y),
            size,
            outline: 2.,
            color,
        })
    };
    label("Dragon travel".into(), width * 0.5, 27., 17., GOLD);
    for (chapter, region) in cw_world::campaign::chapters(seed).iter().enumerate() {
        let x = width * (0.25 + 0.5 * (chapter % 2) as f32);
        let y = TOP + GROUP * (chapter / 2) as f32;
        label(region.name.to_owned(), x, y, 13., GOLD);
        for (slot, site) in region.dungeons.iter().enumerate() {
            let name = if known & (1 << (chapter * 3 + slot)) != 0 {
                site.name.to_string()
            } else {
                "Unexplored site".to_owned()
            };
            let color = if hovered == Some(Target::Dungeon(chapter, slot)) {
                HOVER
            } else {
                WHITE
            };
            let caption = format!("{}. {}   ·   Lv. {}", slot + 1, name, site.level);
            let inner_width = width * 0.5 - 16.;
            let mut size = 10.5;
            // The engine pixel-snaps glyph advances. Measure each smaller size
            // directly so rounding or a wider installed face cannot cross the gutter.
            while size > 4. && measure(&caption, size) > inner_width {
                size -= 0.5;
            }
            label(caption, x, y + (slot + 1) as f32 * ROW, size, color);
        }
        let color = if hovered == Some(Target::Inn(chapter)) {
            HOVER
        } else {
            WHITE
        };
        label("Innkeeper".into(), x, y + 4. * ROW, 11., color);
    }
    label(
        "Close".into(),
        width * 0.5,
        SIZE.y - 14.,
        12.,
        if hovered == Some(Target::Close) {
            HOVER
        } else {
            WHITE
        },
    );
    items
}

pub(super) fn available(game: &GameView) -> bool {
    game.dragon_routes.is_some() && cw_sim::dragon::living(&game.player)
}

pub(super) fn show(ui: &mut GameUi, game: &mut GameView) {
    if !available(game) {
        return;
    }
    let m = ui.m.clone();
    // A shortcut can open the board during an attack or drag. The board owns
    // subsequent pointer releases and must not leave a hidden widget captured.
    ui.gui.release_capture();
    ui.gui.left_down = false;
    ui.gui.right_down = false;
    game.map_open = false;
    ui.system_menu = false;
    ui.flag_8008f0 = false;
    ui.skills_open = false;
    for panel in [
        m.system_panel,
        m.options_panel,
        m.skills_panel,
        m.inventory_panel,
        m.crafting_panel,
        m.craft_preview_panel,
        m.enchant_panel,
        m.voxel_panel,
        m.adaption_panel,
        m.shop_panel,
        m.help,
    ] {
        ui.set_visible(panel, false);
    }
    ui.travel_pressed = None;
    ui.set_visible(m.dragon_travel_panel, true);
}

pub(super) fn close(ui: &mut GameUi) {
    ui.travel_pressed = None;
    ui.set_visible(ui.m.dragon_travel_panel, false);
}

pub(super) fn pointer(ui: &GameUi) -> Option<Target> {
    let w = ui.m.dragon_travel?;
    target(ui.local_cursor(Some(w)), ui.gui.width(w))
}

pub(super) fn release(ui: &mut GameUi, game: &GameView, button: i32) -> Vec<UiAction> {
    if button != 0 {
        return Vec::new();
    }
    let pressed = ui.travel_pressed.take();
    if !available(game) {
        close(ui);
        return Vec::new();
    }
    if pressed.is_none() || pressed != pointer(ui) {
        return Vec::new();
    }
    close(ui);
    match pressed {
        Some(Target::Dungeon(chapter, slot)) => vec![UiAction::DragonTravel { chapter, slot }],
        Some(Target::Inn(chapter)) => vec![UiAction::DragonTravel {
            chapter,
            slot: usize::from(cw_net::packet::DRAGON_INN_SLOT),
        }],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_fonts_fit_both_columns_in_a_narrow_window() {
        let width = 456.;
        let measure = |text: &str, size: f32| text.chars().count() as f32 * size.ceil();
        let items = rows(-9173, u32::MAX, Vec2::ZERO, width, &measure);
        let mut fitted = false;
        for chapter in 0..6 {
            for slot in 0..3 {
                let item = &items[2 + chapter * 5 + slot];
                assert!(measure(&item.text, item.size) <= width * 0.5 - 16.);
                fitted |= item.size < 10.5;
            }
        }
        assert!(fitted);
    }

    #[test]
    fn all_dungeons_and_inns_select_the_displayed_destination_and_preserve_discovery() {
        let seed = 26879;
        let visited = (1 << 4) | (1 << 17);
        let rows = rows(seed, visited, Vec2::ZERO, SIZE.x, &|_, _| 0.);
        let route = cw_world::campaign::chapters(seed);
        for (chapter, region) in route.iter().enumerate() {
            assert_eq!(rows[1 + chapter * 5].text, region.name);
            let inn = &rows[5 + chapter * 5];
            assert_eq!(inn.text, "Innkeeper");
            assert_eq!(target(inn.pos, SIZE.x), Some(Target::Inn(chapter)));
            for (slot, site) in region.dungeons.iter().enumerate() {
                let item = &rows[2 + chapter * 5 + slot];
                assert_eq!(
                    target(item.pos, SIZE.x),
                    Some(Target::Dungeon(chapter, slot))
                );
                assert_eq!(
                    item.text.contains(&site.name.to_string()),
                    visited & (1 << (chapter * 3 + slot)) != 0
                );
                assert!(item.text.contains(&format!("Lv. {}", site.level)));
            }
        }
        assert_eq!(
            target(rows.last().unwrap().pos, SIZE.x),
            Some(Target::Close)
        );
        assert_eq!(target(rows[1].pos, SIZE.x), None);
    }
}
