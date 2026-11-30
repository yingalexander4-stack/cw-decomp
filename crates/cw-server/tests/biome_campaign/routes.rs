//! Sample the actual walking choices as a player advances from the signed entrance.
//! Roofs, detours through the landscape and unrelated stories are legal bypasses.
use super::{layout_seeds, walk_ground};
use cw_world::{World, campaign::chapters, campaign_dungeon};

#[test]
fn at_least_half_the_catalogue_has_guided_routes_and_settlements_keep_their_streets() {
    let mut guided = 0;
    for chapter in 0..6 {
        for slot in 0..3 {
            for variant in 0..cw_world::campaign::DESIGNS_PER_SLOT {
                if campaign_dungeon::guided_route(chapter, slot, variant) {
                    assert!(!campaign_dungeon::village(chapter, slot, variant));
                    guided += 1;
                }
            }
        }
    }
    assert!(guided >= 36, "only {guided} guided layouts");
}

#[test]
#[ignore = "walks each guided layout and tests which encounter floors can be entered first"]
fn guided_dungeons_offer_an_ordered_approach_through_their_encounters() {
    let mut failures = Vec::new();
    for (site, variants) in layout_seeds().into_iter().enumerate() {
        let (chapter, slot) = (site / 3, site % 3);
        for (variant, seed) in variants.into_iter().enumerate() {
            if !campaign_dungeon::guided_route(chapter, slot, variant) {
                continue;
            }
            let mut world = World::new(seed);
            let dungeon = chapters(seed)[chapter].dungeons[slot];
            let [x, y] = dungeon.zone;
            world.generate_zone(x, y);
            let zone = world.zone(x, y).unwrap();
            let start = campaign_dungeon::arrival(zone, &dungeon).map(|v| (v >> 16) as i32);
            let geometry = zone.campaign_site.as_deref().unwrap();
            let count = campaign_dungeon::room_count(chapter, slot) - 1;
            let rooms: Vec<_> = (0..count)
                .map(|room| geometry.room_bounds(room).unwrap())
                .collect();

            let room_at = |[px, py, pz]: [i32; 3]| {
                (0..count).find(|&r| {
                    let floor = rooms[r].0[2];
                    (floor + 1..=floor + 4).contains(&pz)
                        && geometry.room_interior_xy(r, px, py)
                })
            };
            let mut normal = vec![usize::MAX; count];
            walk_ground(zone, start, |p, distance| {
                if let Some(room) = room_at(p) {
                    normal[room] = normal[room].min(distance);
                }
                true
            });
            assert!(
                normal.iter().all(|d| *d < usize::MAX),
                "unreachable encounter in {}",
                dungeon.name
            );

            // Check both arrival and mid-route. Going round the ramparts is a
            // legitimate shortcut if the player has to go significantly out of
            // their way. Count it as a free choice only when its extra walking
            // costs less than half the width of one of the site's combat rooms.
            for prefix in [0, count / 2] {
                let mut circumvent = vec![usize::MAX; count];
                walk_ground(zone, start, |p, distance| {
                    if let Some(room) = room_at(p).filter(|r| *r >= prefix) {
                        circumvent[room] = circumvent[room].min(distance);
                        return false;
                    }
                    true
                });
                let choices = (prefix..count)
                    .filter(|&r| {
                        let half_width = rooms[r].1.into_iter().min().unwrap() as usize;
                        circumvent[r] < normal[r] + half_width
                    })
                    .count();
                // A mid-route junction can reveal a pair of wings and the
                // guardian approach together. Initial exploration should still
                // meaningfully narrow the set of rooms reachable next.
                let max_choices = if prefix == 0 { count.div_ceil(2) } else { 3 };
                if circumvent[prefix] == usize::MAX || choices > max_choices {
                    failures.push(format!(
                        "{} (seed {seed}, site {site}/{variant}) after {prefix} rooms: {choices} easy choices; shortest {normal:?}, detours {circumvent:?}",
                        dungeon.name
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A centreline for the party and camera. It must stay wide enough to pass a
/// defender and must not send the player back through a cleared encounter.
fn check_onward_gate(dungeon: cw_world::campaign::Dungeon, seed: i32, yard: usize, radius: i32) {
    let mut world = World::new(seed);
    let [zx, zy] = dungeon.zone;
    world.generate_zone(zx, zy);
    let zone = world.zone_mut(zx, zy).unwrap();
    campaign_dungeon::set_boss_gate(zone, true);
    let geometry = zone.campaign_site.as_ref().unwrap();
    let boss = campaign_dungeon::room_count(dungeon.chapter, dungeon.slot) - 1;
    let rooms: Vec<_> = (0..boss).map(|r| geometry.room_bounds(r).unwrap()).collect();
    let [gx, gy, gz] = geometry.gate_center;
    let [cx, cy, z] = rooms[yard].0;
    let limit = 2 * (cx.abs_diff(gx) + cy.abs_diff(gy)) as usize + 32;
    let furniture = super::blocking_statics(zone);
    let mut reached = false;
    walk_ground(zone, [cx, cy, z + 1], |[x, y, feet], steps| {
        if reached || steps > limit || rooms.iter().enumerate().any(|(r, (p, _))| {
            r != yard && (feet - p[2] - 1).abs() < 4 && geometry.room_interior_xy(r, x, y)
        }) {
            return false;
        }
        if !(-radius..=radius).all(|dx| (-radius..=radius).all(|dy| {
            let kind = |h| zone.block(x + dx, y + dy, h)[3] & 31;
            (feet - 1..=feet + 1).any(|floor| {
                !matches!(kind(floor - 1), 0 | 2)
                    && (floor..floor + 4).all(|h| {
                        kind(h) == 0 && !furniture.contains(&[x + dx, y + dy, h])
                    })
            })
        })) {
            return false;
        }
        reached = x.abs_diff(gx) + y.abs_diff(gy) <= 2 && feet == gz + 1;
        true
    });
    assert!(reached, "{} seed {seed}: no onward walking route from room {} to guardian", dungeon.name, yard + 1);
}

#[test]
fn forest_fort_stockyards_have_a_broad_onward_gate_to_the_chief() {
    let seed = cw_world::campaign::SEED;
    let dungeon = chapters(seed)[0].dungeons[1];
    assert_eq!(dungeon.variant, 0);
    let boss = campaign_dungeon::room_count(0, 1) - 1;
    for yard in [boss - 2, boss - 1] {
        check_onward_gate(dungeon, seed, yard, 2);
    }
}

#[test]
fn tightly_packed_wards_join_the_guardian_approach_without_retracing_rooms() {
    for (seed, chapter, slot, variant) in [(0, 1, 1, 3), (0, 2, 0, 0), (0, 4, 1, 2), (4, 4, 1, 3)] {
        let dungeon = chapters(seed)[chapter].dungeons[slot];
        assert_eq!(dungeon.variant, variant);
        let last_ward = campaign_dungeon::room_count(chapter, slot) - 2;
        check_onward_gate(dungeon, seed, last_ward, 1);
    }
}
