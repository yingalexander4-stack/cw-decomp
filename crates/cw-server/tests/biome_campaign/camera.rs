//! Walk through the dungeon while reserving space beside and above the player.
//! This catches a doorway or corner that narrows an otherwise broad promenade.
use super::{blocking_statics, layout_seeds, reachable_floor};
use cw_world::{World, campaign, campaign_dungeon, zone::Zone};
use std::collections::{HashMap, HashSet, VecDeque};

type FloorTiles = HashSet<[i32; 3]>;

fn camera_floors(zone: &Zone, start: [i32; 3]) -> (FloorTiles, FloorTiles) {
    let furniture = blocking_statics(zone);
    let mut floor = reachable_floor(zone, start);
    floor.retain(|&[x, y, h]| {
        (h + 3..h + 5).all(|z| zone.block(x, y, z)[3] & 31 == 0 && !furniture.contains(&[x, y, z]))
    });
    let tall = floor.clone();
    // Erode a standable floor three times to reserve a seven-block square
    // about each path tile. Its edges can rise with the steps of a staircase.
    for _ in 0..3 {
        floor = floor
            .iter()
            .copied()
            .filter(|&[x, y, h]| {
                (-1..=1).all(|dx| {
                    (-1..=1).all(|dy| {
                        [h, h - 1, h + 1]
                            .into_iter()
                            .any(|z| floor.contains(&[x + dx, y + dy, z]))
                    })
                })
            })
            .collect();
    }
    (floor, tall)
}

#[test]
#[ignore = "generates the four grassland castles and a selection of multistorey dungeons"]
fn principal_wings_allow_room_for_the_third_person_camera() {
    let seeds = layout_seeds();
    let mut faults = Vec::new();
    let layouts = [
        (2, 0),
        (2, 1),
        (2, 2),
        (2, 3),
        (4, 0),
        (5, 0),
        (5, 3),
        (7, 3),
        (10, 0),
        (13, 0),
        (17, 3),
    ];
    // The Abbey and the Bridge Castle dress their L-shaped wards
    // differently at these plot coordinates.
    let fixtures = layouts.into_iter().map(|(site, variant)| (site, seeds[site][variant]))
        .chain([(2, 9), (2, 51)]);
    for (site, seed) in fixtures {
        let (chapter, slot) = (site / 3, site % 3);
        let d = campaign::chapters(seed)[chapter].dungeons[slot];
        let mut world = World::new(seed);
        let [zx, zy] = d.zone;
        world.generate_zone(zx, zy);
        let zone = world.zone(zx, zy).unwrap();
        let geometry = zone.campaign_site.as_ref().unwrap();
        let arrival = campaign_dungeon::arrival(zone, &d).map(|v| (v >> 16) as i32);
        if site == 2 {
            let mut round = false;
            let mut elbow = false;
            let mut oblong = false;
            for room in 0..campaign_dungeon::room_count(chapter, slot) - 1 {
                let ([cx, cy, _], [rx, ry]) = geometry.room_bounds(room).unwrap();
                let mut missing = 0;
                for sx in [-1, 1] {
                    for sy in [-1, 1] {
                        if !geometry.room_contains_xy(room, cx + sx * (rx - 2), cy + sy * (ry - 2))
                        {
                            missing += 1;
                        }
                    }
                }
                round |= missing == 4;
                elbow |= missing == 1;
                oblong |= missing == 0 && 4 * rx.max(ry) >= 5 * rx.min(ry);
            }
            if !(round && elbow && oblong) {
                faults.push(format!(
                    "{} room outlines: round {round}, elbow {elbow}, oblong {oblong}",
                    d.name
                ));
            }
        }
        let (broad, tall) = camera_floors(zone, arrival);
        let ([cx, cy, base], _) = geometry.room_bounds(0).unwrap();
        let start = broad
            .iter()
            .filter(|&&[x, y, z]| z == base + 1 && geometry.room_interior_xy(0, x, y))
            .min_by_key(|&&[x, y, _]| ((x - cx).pow(2) + (y - cy).pow(2), x, y));
        let Some(&start) = start else {
            faults.push(format!(
                "{} lacks camera space in the starting room",
                d.name
            ));
            continue;
        };
        // A two-block-thick jamb or pillar can overlap the seven-wide
        // envelope for up to eight successive center positions (3+2+3).
        // The next broad landing must be reached within that span. Castles
        // use galleries sized to keep the complete envelope throughout.
        let limit = if site == 2 { 0 } else { 8 };
        let mut queue = VecDeque::from([start]);
        let mut narrow_steps = HashMap::from([(start, 0)]);
        while let Some([x, y, h]) = queue.pop_front() {
            let previous = narrow_steps[&[x, y, h]];
            for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for z in [h, h - 1, h + 1] {
                    let p = [x + dx, y + dy, z];
                    if !tall.contains(&p) {
                        continue;
                    }
                    let steps = if broad.contains(&p) { 0 } else { previous + 1 };
                    if steps <= limit && narrow_steps.get(&p).is_none_or(|&best| steps < best) {
                        narrow_steps.insert(p, steps);
                        queue.push_back(p);
                    }
                }
            }
        }
        for room in 0..campaign_dungeon::room_count(chapter, slot) - 1 {
            let ([cx, cy, base], [rx, ry]) = geometry.room_bounds(room).unwrap();
            if !narrow_steps.keys().any(|&[x, y, h]| {
                h == base + 1
                    && (x - cx).abs() <= rx / 2
                    && (y - cy).abs() <= ry / 2
                    && geometry.room_interior_xy(room, x, y)
            }) {
                faults.push(format!(
                    "{} (seed {seed}) has no broad approach to encounter {}",
                    d.name,
                    room + 1
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
