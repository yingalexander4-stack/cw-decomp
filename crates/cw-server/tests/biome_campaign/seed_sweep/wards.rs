//! Follow the linked village streets with actual geometry on both sides of a
//! zone boundary. A route may leave the main zone and come back by another road.
use super::super::{blocking_statics, walk_grid};
use cw_world::{World, campaign::Dungeon, campaign_dungeon as sites};
use std::collections::HashSet;

pub(super) fn walk(world: &mut World, d: &Dungeon) -> (HashSet<[i32; 3]>, Vec<String>) {
    let [cx, cy] = d.center();
    let [w, h] = sites::footprint(d.chapter, d.slot, d.variant);
    let [left, right, bottom, top] = [cx - w - 2, cx + w + 2, cy - h - 2, cy + h + 2];
    let [zx0, zx1, zy0, zy1] = [left >> 8, right >> 8, bottom >> 8, top >> 8];
    let stride = (zx1 - zx0 + 1) as usize;
    for zy in zy0..=zy1 {
        for zx in zx0..=zx1 {
            world.generate_zone(zx, zy);
        }
    }
    let tiles: Vec<_> = (zy0..=zy1)
        .flat_map(|zy| (zx0..=zx1).map(move |zx| (zx, zy)))
        .map(|(zx, zy)| world.zone(zx, zy).unwrap())
        .collect();
    let furniture = tiles
        .iter()
        .flat_map(|zone| blocking_statics(zone))
        .collect();
    let core = world.zone(d.zone[0], d.zone[1]).unwrap();
    let start = sites::arrival(core, d).map(|v| (v >> 16) as i32);
    let reached = walk_grid(
        start,
        |x, y| (left..=right).contains(&x) && (bottom..=top).contains(&y),
        |x, y, z| {
            tiles[(((y >> 8) - zy0) as usize) * stride + ((x >> 8) - zx0) as usize].block(x, y, z)
                [3]
                & 31
        },
        &furniture,
        |_, _| true,
    );
    let mut faults: Vec<_> = super::support::crossing(&tiles, d)
        .into_iter()
        .map(|issue| format!("across settlement zones: {issue}"))
        .collect();
    let mut ordinals = Vec::new();
    let mut visited = [false; 4];
    for zone in tiles {
        if [zone.x, zone.y] != d.zone {
            faults.extend(super::structural_findings(zone, d, world.seeds.seed()));
        }
        for spawn in &zone.spawns {
            let Some(ward) = sites::village_district(spawn.id()) else {
                continue;
            };
            let feet = [spawn.x, spawn.y, spawn.z].map(|v| (v >> 16) as i32);
            if !reached.contains(&feet) {
                faults.push(format!(
                    "district {} defender unreachable at {feet:?}",
                    ward + 1
                ));
            } else {
                visited[ward] = true;
            }
        }
        for (index, chest) in zone
            .statics
            .iter()
            .enumerate()
            .filter(|(_, s)| sites::treasure::owner(s) == Some((d.chapter, d.slot)))
        {
            let ordinal = sites::treasure::ordinal(chest).unwrap();
            let [dx, dy] = [[0i64, -2], [-2, 0], [0, 2], [2, 0]][chest.rotation as usize];
            let aim = [chest.x + (dx << 16), chest.y + (dy << 16), chest.z];
            let feet = aim.map(|v| (v >> 16) as i32);
            if !reached.contains(&feet)
                || cw_sim::client::nearest_static(world, aim) != (zone.x, zone.y, index as i32)
            {
                faults.push(format!(
                    "district treasure {} has no reachable interaction at {feet:?}",
                    ordinal + 1
                ));
            }
            ordinals.push(ordinal);
        }
    }
    ordinals.sort();
    let seed = world.seeds.seed();
    if ordinals != (0..sites::treasure::count(seed, d.chapter, d.slot)).collect::<Vec<_>>() {
        faults.push(format!(
            "missing or duplicate settlement chests: {ordinals:?}"
        ));
    }
    for (i, visited) in visited.into_iter().enumerate() {
        if !visited {
            faults.push(format!("district {} has no reachable patrol", i + 1));
        }
    }
    (reached, faults)
}
