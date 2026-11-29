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
                rooms.iter().position(|&([cx, cy, floor], [rx, ry])| {
                    (px - cx).abs() < rx
                        && (py - cy).abs() < ry
                        && (floor + 1..=floor + 4).contains(&pz)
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
