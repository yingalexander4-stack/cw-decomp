//! Enter the authored gate from the landscape a player can actually walk across.
//! Read the natural surface before the campaign builder modifies any columns.
use super::{blocking_statics, layout_seeds};
use cw_world::{
    World,
    campaign::{self, Dungeon},
    campaign_dungeon,
    generate::Stage,
};
use std::collections::{HashMap, HashSet, VecDeque};

fn approach(seed: i32, d: Dungeon) -> Result<(), String> {
    let mut world = World::new(seed);
    let [cx, cy] = d.center();
    let [w, h] = campaign_dungeon::footprint(d.chapter, d.slot, d.variant);
    let [px, py] = d.entrance();
    let ship = (d.chapter, d.slot) == (4, 1);
    let bounds = [cx - w - 80, cx + w + 80, cy - h - 120, py + 5];
    let mut original = HashMap::new();
    let mut furniture = HashSet::new();
    for zx in (bounds[0] >> 8)..=(bounds[1] >> 8) {
        for zy in (bounds[2] >> 8)..=(bounds[3] >> 8) {
            let mut native = Vec::new();
            let mut earthworks = Vec::new();
            world.generate_zone_stages(zx, zy, &mut |stage, zone| {
                let ground = |c: &cw_world::zone::Column| {
                    c.blocks
                        .iter()
                        .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8))
                        .map_or(c.height - 1, |i| c.height + i as i32)
                };
                if stage == Stage::NativeTerrain {
                    native.extend(zone.columns.iter().map(ground));
                } else if stage == Stage::Terrain {
                    earthworks.extend(zone.columns.iter().zip(&native).map(|(c, &h)| ground(c) != h));
                }
                if stage != Stage::Decor2 {
                    return;
                }
                for y in (zy * 256).max(bounds[2])..=(zy * 256 + 255).min(bounds[3]) {
                    for x in (zx * 256).max(bounds[0])..=(zx * 256 + 255).min(bounds[1]) {
                        if (x - cx).abs() < w + 16 && y > cy - h - 16 {
                            continue;
                        }
                        // Natural terrace and boulder passes can legitimately alter the
                        // raw surface. Exclude only earthworks added by the landmark.
                        if earthworks[((x & 255) + (y & 255) * 256) as usize] {
                            continue;
                        }
                        // Cube World stores deep ocean columns sparsely. The actual
                        // Zone::block rule fills unstored water up to sea level.
                        if ship {
                            let sea = zone.block(x, y, 0);
                            if sea[3] & 31 == 2 && zone.block(x, y, 1)[3] & 31 == 0 {
                                original.insert([x, y], (0, sea));
                            }
                        } else {
                            let col = zone.column(x, y);
                            if let Some((i, &block)) = col
                                .blocks
                                .iter()
                                .enumerate()
                                .rev()
                                .find(|(_, b)| !matches!(b[3] & 31, 0 | 7 | 8))
                                && block[3] & 31 != 2
                                && (col.height + i as i32 >= 0 || zone.block(x, y, 0)[3] & 31 != 2)
                            {
                                original.insert([x, y], (col.height + i as i32, block));
                            }
                        }
                    }
                }
            });
            furniture.extend(blocking_statics(world.zone(zx, zy).unwrap()));
        }
    }
    let start = campaign_dungeon::arrival(world.zone(px >> 8, py >> 8).unwrap(), &d)
        .map(|n| (n >> 16) as i32);
    let air = |x, y, z| world.block(x, y, z)[3] & 31 == 0 && !furniture.contains(&[x, y, z]);
    let floor = |[x, y, z]: [i32; 3]| {
        let kind = world.block(x, y, z - 1)[3] & 31;
        !matches!(kind, 0 | 7 | 8) && (ship || kind != 2) && (z..=z + 2).all(|h| air(x, y, h))
    };
    let can_step = |[x, y, z]: [i32; 3], [xx, yy, hh]: [i32; 3]| {
        floor([xx, yy, hh]) && (hh <= z || air(x, y, hh + 2)) && (hh >= z || air(xx, yy, z + 2))
    };
    let pristine = |[x, y, z]: [i32; 3]| {
        original
            .get(&[x, y])
            .is_some_and(|&(ground, block)| ground + 1 == z && world.block(x, y, ground) == block)
    };
    if !floor(start) || world.block(px, py, start[2] - 1)[3] & 31 == 2 {
        return Err(format!(
            "pin {start:?} is not on a dry, standable threshold"
        ));
    }
    let mut reached = HashSet::from([start]);
    let mut frontier = VecDeque::from([start]);
    let mut natural = HashSet::new();
    let mut nearest = i32::MAX;
    let oasis = seed == campaign::SEED && (d.chapter, d.slot, d.variant) == (1, 0, 0);
    let mut primary = [false; 41];
    let mut joined = false;
    while let Some([x, y, z]) = frontier.pop_front() {
        if oasis && (x - px).abs() <= 3 && (0..=40).contains(&(py - y)) {
            primary[(py - y) as usize] = true;
        }
        // A connected exterior patch of unchanged natural surface. A separate
        // search distinguishes open wilderness from a tiny isolated shelf or pool.
        if !joined && pristine([x, y, z]) && natural.insert([x, y, z]) {
            let mut patch = vec![[x, y, z]];
            let mut size = 0;
            let mut deep_sea = false;
            while let Some(p) = patch.pop() {
                size += 1;
                if ship && world.block(p[0], p[1], p[2] - 4)[3] & 31 == 2 {
                    deep_sea = true;
                }
                if (!ship && size >= 64) || (ship && size >= 256 && deep_sea) {
                    joined = true;
                    break;
                }
                for [dx, dy] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                    let [xx, yy] = [p[0] + dx, p[1] + dy];
                    let Some(&(ground, _)) = original.get(&[xx, yy]) else {
                        continue;
                    };
                    let next = [xx, yy, ground + 1];
                    if (next[2] - p[2]).abs() <= 1
                        && !natural.contains(&next)
                        && pristine(next)
                        && can_step(p, next)
                    {
                        natural.insert(next);
                        patch.push(next);
                    }
                }
            }
        }
        if joined && (!oasis || py - y > 43) {
            break;
        }
        nearest = nearest.min(y);
        for [a, b] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let (xx, yy) = (x + a, y + b);
            if !(bounds[0]..=bounds[1]).contains(&xx) || !(bounds[2]..=bounds[3]).contains(&yy) {
                continue;
            }
            for hh in [z, z + 1, z - 1] {
                let next = [xx, yy, hh];
                if !reached.contains(&next) && can_step([x, y, z], next) {
                    reached.insert(next);
                    frontier.push_back(next);
                }
            }
        }
    }
    if !joined {
        return Err(format!(
            "pin {start:?}, reached {} voxels ({} blocks south), {} pristine {} columns, {} candidates",
            reached.len(),
            py - nearest,
            natural.len(),
            if ship { "sea" } else { "land" },
            original.len()
        ));
    }
    if oasis && primary.windows(5).any(|s| s.iter().all(|&p| !p)) {
        return Err(format!(
            "the first 40 blocks of the oasis road have a disconnected dry section: {primary:?}"
        ));
    }
    Ok(())
}

#[test]
fn playtest_oasis_has_a_dry_approach_from_the_desert() {
    let seed = campaign::SEED;
    approach(seed, campaign::chapters(seed)[1].dungeons[0]).unwrap();
}

#[test]
#[ignore = "walks every threshold back to pre-construction land or sea across native zone boundaries"]
fn all_72_landmarks_can_be_approached_from_the_natural_world() {
    let mut errors = Vec::new();
    for (site, seeds) in layout_seeds().into_iter().enumerate() {
        for (v, seed) in seeds.into_iter().enumerate() {
            let d = campaign::chapters(seed)[site / 3].dungeons[site % 3];
            if let Err(err) = approach(seed, d) {
                let message = format!("site {site} v{v} {} seed {seed}: {err}", d.name);
                eprintln!("{message}");
                errors.push(message);
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
