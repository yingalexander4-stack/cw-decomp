//! Exercise loot interaction and both choices at each guided dungeon's treasure fork.
use super::{accessible_ground, blocking_statics, layout_seeds};
use cw_world::{World, campaign::chapters, campaign_dungeon};

#[test]
#[ignore = "generates every guided layout and walks past its optional treasure wing"]
fn guided_treasure_wings_are_walkable_and_optional() {
    for (site, variants) in layout_seeds().into_iter().enumerate() {
        let (chapter, slot) = (site / 3, site % 3);
        for (variant, seed) in variants.into_iter().enumerate() {
            if !campaign_dungeon::guided_route(chapter, slot, variant) {
                continue;
            }
            check_wing(seed, chapter, slot);
        }
    }
}

#[test]
fn the_ikoden_treasury_can_be_looted_or_passed_by() {
    check_wing(cw_world::campaign::SEED, 0, 2);
}

#[test]
fn exterior_walks_enter_castles_through_the_front_ward() {
    for seed in [cw_world::campaign::SEED, 0, 7, 1] {
        let mut world = World::new(seed);
        let dungeon = chapters(seed)[0].dungeons[2];
        let [zx, zy] = dungeon.zone;
        world.generate_zone(zx, zy);
        let zone = world.zone(zx, zy).unwrap();
        let site = zone.campaign_site.as_deref().unwrap();
        let entry = campaign_dungeon::arrival(zone, &dungeon).map(|p| (p >> 16) as i32);
        let rooms: Vec<_> = (0..campaign_dungeon::room_count(0, 2))
            .map(|room| site.room_bounds(room).unwrap().0[2])
            .collect();
        let mut first_rooms = std::collections::BTreeSet::new();
        // Walk around the entire castle, including any exterior steps. Stop
        // each path at the first fighting floor it reaches, even if the main
        // route through the front door would have been shorter.
        super::walk_ground(zone, entry, |[x, y, z], _| {
            if let Some(room) = rooms.iter().enumerate().position(|(i, floor)| {
                (floor + 1..=floor + 4).contains(&z) && site.room_interior_xy(i, x, y)
            }) {
                first_rooms.insert(room);
                return false;
            }
            true
        });
        assert_eq!(first_rooms, [0].into(), "{} (seed {seed})", dungeon.name);
    }
}

fn check_wing(seed: i32, chapter: usize, slot: usize) {
    let mut world = World::new(seed);
    let dungeon = chapters(seed)[chapter].dungeons[slot];
    let [zx, zy] = dungeon.zone;
    world.generate_zone(zx, zy);
    let zone = world.zone(zx, zy).unwrap();
    let site = zone.campaign_site.as_deref().unwrap();
    let label = format!("{} (seed {seed})", dungeon.name);
    let branch = site.treasure_branch.as_ref().expect(&label);
    let [mx, my, mz] = branch.mouth;
    let [cx, cy, cz] = branch.chest;
    let dx = (cx - mx).signum();
    let dy = (cy - my).signum();
    let length = (cx - mx).abs() + (cy - my).abs();
    assert!(
        length >= 8 && dx.abs() + dy.abs() == 1,
        "{label}: no distinct side passage"
    );

    for step in 1..=4 {
        for side in -5..=5 {
            let x = mx - step * dx - side * dy;
            let y = my - step * dy + side * dx;
            assert!(
                site.room_interior_xy(branch.source_room, x, y),
                "{label}: treasure entrance cuts the exterior wall at {x},{y}"
            );
        }
    }
    for room in 0..campaign_dungeon::room_count(chapter, slot) {
        let ([_, _, floor], _) = site.room_bounds(room).unwrap();
        assert!(
            (floor - cz).abs() > 5 || !site.room_contains_xy(room, cx, cy),
            "{label}: treasure chamber overlaps encounter {room}"
        );
    }

    let (index, chest) = zone
        .statics
        .iter()
        .enumerate()
        .find(|(_, s)| campaign_dungeon::treasure::ordinal(s) == Some(0))
        .expect(&label);
    let feet = [chest.x, chest.y, chest.z].map(|p| (p >> 16) as i32);
    assert_eq!(feet, [cx, cy, cz + 1], "{label}: chest misplaced");
    let [ax, ay] = [[0, -2], [-2, 0], [0, 2], [2, 0]][chest.rotation as usize];
    let aim = [
        chest.x + (i64::from(ax) << 16),
        chest.y + (i64::from(ay) << 16),
        chest.z,
    ];
    assert_eq!(
        cw_sim::client::nearest_static(&world, aim),
        (zx, zy, index as i32),
        "{label}: interact prompt"
    );

    let entry = campaign_dungeon::arrival(zone, &dungeon).map(|p| (p >> 16) as i32);
    assert!(
        super::reachable_floor(zone, entry).contains(&[cx + ax, cy + ay, cz + 1]),
        "{label}: treasury locked behind the guardian"
    );
    campaign_dungeon::set_boss_gate(world.zone_mut(zx, zy).unwrap(), true);
    let zone = world.zone(zx, zy).unwrap();
    // Block the entire cross-section of the spur past its doorway. The fight
    // route and the source end of the fork still have to be reachable on foot.
    let main_route = accessible_ground(zone, entry, |[x, y, z]| {
        let along = (x - mx) * dx + (y - my) * dy;
        let across = (x - mx) * dy - (y - my) * dx;
        !(1..=length + 3).contains(&along)
            || across.abs() > 7
            || !(mz.min(cz)..=mz.max(cz) + 6).contains(&z)
    });
    assert!(
        main_route.contains(&[mx, my, mz + 1]),
        "{label}: unreachable fork"
    );
    for spawn in zone
        .spawns
        .iter()
        .filter(|s| campaign_dungeon::room_of(s.id()).is_some())
    {
        let feet = [spawn.x, spawn.y, spawn.z].map(|p| (p >> 16) as i32);
        assert!(
            main_route.contains(&feet),
            "{label}: treasure spur is compulsory to reach {feet:?}"
        );
    }

    // Check the local walk separately. A chest reachable by an exterior
    // shortcut could otherwise hide a plugged threshold or a broken step.
    let spur = accessible_ground(zone, [mx, my, mz + 1], |[x, y, _]| {
        let along = (x - mx) * dx + (y - my) * dy;
        let across = (x - mx) * dy - (y - my) * dx;
        (0..=length + 3).contains(&along) && across.abs() <= 8
    });
    assert!(
        spur.contains(&[cx + ax, cy + ay, cz + 1]),
        "{label}: chest approach is blocked"
    );

    let occupied = blocking_statics(zone);
    for step in 0..length - 2 {
        for offset in -2..=2 {
            let x = mx + dx * step - dy * offset;
            let y = my + dy * step + dx * offset;
            assert!(
                (mz.min(cz)..=mz.max(cz)).any(|z| {
                    spur.contains(&[x, y, z + 1])
                        && (z + 1..=z + 5).all(|h| {
                            zone.block(x, y, h)[3] & 31 == 0 && !occupied.contains(&[x, y, h])
                        })
                }),
                "{label}: narrow passage at step {step}, offset {offset}"
            );
        }
    }
}
