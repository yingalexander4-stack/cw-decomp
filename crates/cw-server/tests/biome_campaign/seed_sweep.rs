//! Survey every generated main dungeon in seeds 0–100 and the reference world.
//! To reproduce a smaller range set CW_AUDIT_SEEDS=0..3 or CW_AUDIT_SEEDS=26879.
//! Set CW_AUDIT_LAYOUT=5/2/3 to recheck one changed chapter/slot/variant.
//! Each worker holds a single site's terrain; run with --nocapture for per-seed progress.
#[path = "seed_sweep/route_order.rs"]
mod route_order;
#[path = "seed_sweep/support.rs"]
mod support;
#[path = "seed_sweep/wards.rs"]
mod wards;

use super::reachable_floor;
use cw_world::{
    World,
    campaign::{self, Dungeon},
    campaign_dungeon as sites,
    generate::Stage,
    zone::Zone,
};
use std::{
    collections::HashSet,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

/// A native leaf cluster can already be disconnected before the expedition
/// builder runs. Only exempt components that match the pre-stamp terrain at
/// the same absolute coordinates; report new cuts and unsupported works.
fn structural_findings(zone: &Zone, d: &Dungeon, seed: i32) -> Vec<String> {
    let mut findings = support::check(zone, d);
    if !findings.is_empty() {
        let mut native = Vec::new();
        World::new(seed).generate_zone_stages(zone.x, zone.y, &mut |stage, z| {
            if stage == Stage::Decor2 {
                native = support::check(z, d);
            }
        });
        findings.retain(|finding| {
            if native.contains(finding) {
                eprintln!(
                    "PRESERVED_NATIVE seed {seed} {} zone {},{} {finding}",
                    d.name, zone.x, zone.y
                );
                false
            } else {
                true
            }
        });
    }
    findings
}

fn dungeon_check(world: &mut World, d: &Dungeon) -> Vec<String> {
    let seed = world.seeds.seed();
    let [zx, zy] = d.zone;
    world.generate_zone(zx, zy);
    let village = sites::village(d.chapter, d.slot, d.variant);
    let settlement = village.then(|| wards::walk(world, d));
    let zone = world.zone_mut(zx, zy).unwrap();
    let start = sites::arrival(zone, d).map(|v| (v >> 16) as i32);
    let ordinary = sites::room_count(d.chapter, d.slot) - 1;
    let geometry = zone.campaign_site.as_ref().unwrap();
    let ([cx, cy, cz], _) = geometry.room_bounds(ordinary).unwrap();
    // Check the center of the arena even if this build delays its creature.
    let arena_reachable = |ground: &HashSet<[i32; 3]>| {
        (-5..=5).any(|dx| (-5..=5).any(|dy| ground.contains(&[cx + dx, cy + dy, cz + 1])))
    };
    let (arrival, mut failures) =
        settlement.unwrap_or_else(|| (reachable_floor(zone, start), Vec::new()));
    let open_initially = sites::guardian_open_on_arrival(d.chapter, d.slot, d.variant);

    if arena_reachable(&arrival) != open_initially {
        failures.push(format!(
            "guardian interior reachable on arrival={} expected={open_initially}",
            arena_reachable(&arrival)
        ));
    }
    super::check_patrol_circuits(zone, |p| arrival.contains(&p), &mut failures);
    let mut rooms = vec![false; ordinary];
    for spawn in &zone.spawns {
        let Some(room) = sites::room_of(spawn.id()) else {
            continue;
        };
        if room >= ordinary || sites::village_district(spawn.id()).is_some() {
            continue;
        }
        let pos = [spawn.x, spawn.y, spawn.z];
        let feet = pos.map(|v| (v >> 16) as i32);
        if !arrival.contains(&feet) {
            failures.push(format!("room {} sentry unreachable at {feet:?}", room + 1));
        } else if sites::visit_room(zone, d.chapter, d.slot, pos) == Some(room) {
            rooms[room] = true;
        }
    }
    for (i, visited) in rooms.into_iter().enumerate() {
        if !visited {
            failures.push(format!("room {} has no reachable visit trigger", i + 1));
        }
    }
    let unlocked = if sites::set_boss_gate(zone, true) {
        reachable_floor(zone, start)
    } else {
        arrival
    };
    if !arena_reachable(&unlocked) {
        failures.push("guardian interior unreachable after unlocking".into());
    }
    let mut interactions = Vec::new();
    for (index, chest) in zone
        .statics
        .iter()
        .enumerate()
        .filter(|(_, s)| sites::treasure::owner(s) == Some((d.chapter, d.slot)))
    {
        let [x, y, z] = [chest.x, chest.y, chest.z].map(|v| (v >> 16) as i32);
        let [dx, dy] = [[0, -2], [-2, 0], [0, 2], [2, 0]][chest.rotation as usize];
        interactions.push((
            index,
            [
                chest.x + (i64::from(dx) << 16),
                chest.y + (i64::from(dy) << 16),
                chest.z,
            ],
        ));
        if !unlocked.contains(&[x + dx, y + dy, z]) {
            failures.push(format!("unreachable chest approach at {x} {y} {z}"));
        }
    }
    if !village {
        let required = sites::treasure::count(seed, d.chapter, d.slot);
        if interactions.len() != required {
            failures.push(format!(
                "{} chests instead of {required}",
                interactions.len()
            ));
        }
    }
    failures.extend(structural_findings(zone, d, seed));
    failures.extend(route_order::check(zone, d));
    for (index, aim) in interactions {
        if cw_sim::client::nearest_static(world, aim) != (zx, zy, index as i32) {
            failures.push(format!(
                "another object intercepts interaction with chest {index}"
            ));
        }
    }
    failures
}

#[test]
fn sloping_settlements_and_canopy_trestles_connect_to_their_chests_and_defenders() {
    for (seed, chapter, slot) in [(2, 3, 0), (5, 4, 0), (15, 0, 1), (15, 3, 0), (45, 3, 2)] {
        let dungeon = campaign::chapters(seed)[chapter].dungeons[slot];
        let failures = dungeon_check(&mut World::new(seed), &dungeon);
        assert!(
            failures.is_empty(),
            "{} in seed {seed}: {failures:?}",
            dungeon.name
        );
    }
}

fn selected_seeds() -> Vec<i32> {
    let Ok(spec) = std::env::var("CW_AUDIT_SEEDS") else {
        return std::iter::once(campaign::SEED).chain(0..=100).collect();
    };
    if let Some((a, b)) = spec.split_once("..") {
        (a.parse().unwrap()..=b.parse().unwrap()).collect()
    } else {
        vec![spec.parse().unwrap()]
    }
}

#[test]
#[ignore = "generates the main dungeons of seeds 0–100 and seed 26879 and inspects their physical geometry"]
fn every_main_dungeon_in_the_seed_sweep() {
    let seeds = selected_seeds();
    let layout: Option<[usize; 3]> = std::env::var("CW_AUDIT_LAYOUT").ok().map(|s| {
        s.split('/')
            .map(|n| n.parse::<usize>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .expect("expected chapter/slot/variant")
    });
    let expected = match layout {
        None => seeds.len() * 18,
        Some([ch, sl, variant]) => {
            assert!(ch < 6 && sl < 3 && variant < campaign::DESIGNS_PER_SLOT);
            seeds
                .iter()
                .filter(|&&seed| campaign::layout_variant(seed, ch, sl) == variant)
                .count()
        }
    };
    assert!(expected > 0, "no matching dungeon in the selected seeds");
    let workers = std::env::var("CW_AUDIT_WORKERS")
        .ok()
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(3);
    let next = AtomicUsize::new(0);
    let surveyed = AtomicUsize::new(0);
    let errors = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..workers.max(1).min(seeds.len()) {
            scope.spawn(|| {
                loop {
                    let Some(&seed) = seeds.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    let mut world = World::new(seed);
                    let mut error_count = 0;
                    let mut count = 0;
                    for d in campaign::chapters(seed)
                        .into_iter()
                        .flat_map(|ch| ch.dungeons)
                    {
                        if layout.is_some_and(|key| key != [d.chapter, d.slot, d.variant]) {
                            continue;
                        }
                        count += 1;
                        let findings = dungeon_check(&mut world, &d);
                        if !findings.is_empty() {
                            let line = format!(
                                "seed {seed} site {}/{} variant {} {}: {}",
                                d.chapter,
                                d.slot,
                                d.variant,
                                d.name,
                                findings.join("; ")
                            );
                            eprintln!("FAULT {line}");
                            errors.lock().unwrap().push(line);
                            error_count += 1;
                        }
                        for (zx, zy) in world.loaded_zones() {
                            world.remove_zone(zx, zy);
                        }
                        surveyed.fetch_add(1, Ordering::Relaxed);
                    }
                    if count > 0 {
                        eprintln!("SURVEY seed {seed}: {count} sites, {error_count} flagged");
                    }
                }
            });
        }
    });
    assert_eq!(surveyed.load(Ordering::Relaxed), expected);
    let errors = errors.into_inner().unwrap();
    assert!(
        errors.is_empty(),
        "{} sites flagged across {} seeds",
        errors.len(),
        seeds.len()
    );
}
