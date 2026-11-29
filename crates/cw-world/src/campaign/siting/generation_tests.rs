use super::{foundation, tests::ground_surface};
use crate::{World, campaign, generate::Stage};

#[test]
fn cathedral_ground_is_prepared_before_native_features_in_either_zone_order() {
    let seed = 0;
    let site = campaign::chapters(seed)[5].dungeons[2];
    assert_eq!(site.variant, 3);
    let [cx, cy] = site.center();
    let [zx, zy] = site.zone;
    let plan = foundation(seed, zx, zy).unwrap();
    let neighbor = foundation(seed, zx + 1, zy).unwrap();
    assert_eq!(neighbor.zone, site.zone);
    let mut worlds = Vec::new();
    for order in [[0, 1], [1, 0]] {
        let mut world = World::new(seed);
        let mut samples = std::collections::BTreeMap::new();
        for offset in order {
            let columns: &[i32] = if offset == 0 {
                &[-48, 0, 48, 126, 127]
            } else {
                &[128, 129, 145, 200]
            };
            world.generate_zone_stages(zx + offset, zy, &mut |stage, zone| {
                if !matches!(stage, Stage::NativeTerrain | Stage::Terrain | Stage::Full) {
                    return;
                }
                for &x in columns {
                    for y in [-20, 0, 20] {
                        let h = ground_surface(zone, cx + x, cy + y);
                        let cap = zone.block(cx + x, cy + y, h);
                        samples.insert((stage, x, y), (h, cap));
                        if stage == Stage::Terrain && x.abs() <= 48 {
                            assert_eq!(h, plan.floor, "ungraded cathedral interior at ({x},{y})");
                            for depth in 0..4 {
                                let b = zone.block(cx + x, cy + y, h - depth);
                                assert!(!matches!(b[3] & 31, 0 | 2), "hollow foundation");
                            }
                            assert_eq!(zone.block(cx + x, cy + y, h + 1)[3] & 31, 0);
                            assert!(
                                zone.campaign_site.is_none(),
                                "masonry installed before features"
                            );
                        }
                    }
                }
            });
        }
        let h = |stage, x, y| samples[&(stage, x, y)].0;
        assert_ne!(h(Stage::NativeTerrain, 0, 0), plan.floor);
        for y in [-20, 0, 20] {
            // The same shoulder continues across the 127/128 zone boundary and
            // rejoins the original hill well before the opposite edge of the shard.
            let a = h(Stage::Terrain, 127, y);
            let b = h(Stage::Terrain, 128, y);
            assert!((a - b).abs() <= 1, "seam in cathedral approach at y={y}");
            assert!(
                b > h(Stage::NativeTerrain, 128, y),
                "shoulder lost in neighbor"
            );
            assert_eq!(
                samples[&(Stage::NativeTerrain, 200, y)],
                samples[&(Stage::Terrain, 200, y)]
            );
        }
        worlds.push(samples);
    }
    assert_eq!(worlds[0], worlds[1], "load order changed the approach");
}

#[test]
fn ikodens_front_court_and_road_stand_on_a_dry_native_bank() {
    let seed = campaign::SEED;
    let d = campaign::chapters(seed)[0].dungeons[2];
    let previous = [32807, 32809];
    assert_eq!(d.variant, 0);
    assert!(campaign::river_relocations(seed).contains(&(2, previous)));
    assert_ne!(d.zone, previous);
    let [ox, oy] = previous.map(|v| v * 256 + 128);
    assert!(campaign::former_inland_approach(seed, 2, ox + 6, oy - 160));
    assert!(!campaign::former_inland_approach(
        seed,
        2,
        ox + 32,
        oy - 160
    ));
    let [cx, cy] = d.center();
    let [zx, zy] = d.zone;
    let plan = foundation(seed, zx, zy).unwrap();
    let threshold = plan.driveway[0][2];
    assert!(
        (plan.floor - threshold).abs() <= 8,
        "castle earthworks bury the gate approach"
    );
    let mut world = World::new(seed);
    let mut bank = std::collections::BTreeMap::new();
    let mut carriageway = std::collections::BTreeMap::new();
    for z in [zy - 1, zy] {
        world.generate_zone_stages(zx, z, &mut |stage, zone| {
            // Sample before and after laying the carriage track, across both
            // sides of the zone boundary. A walkable road could still cut a
            // five-block-deep trench into this otherwise gentle natural bank.
            if matches!(stage, Stage::Decor2 | Stage::Full) {
                let profile = if stage == Stage::Decor2 {
                    &mut bank
                } else {
                    &mut carriageway
                };
                for y in -174..=-118 {
                    if zone.contains(cx, cy + y) {
                        profile.insert(y, ground_surface(zone, cx, cy + y));
                    }
                }
            }
            if stage != Stage::Terraces {
                return;
            }
            // Include the two shoulders and the country beyond the last tread.
            for y in -210..=-110 {
                for x in -55..=55 {
                    if !zone.contains(cx + x, cy + y) {
                        continue;
                    }
                    let col = zone.column(cx + x, cy + y);
                    assert!(
                        !col.blocks.iter().any(|b| b[3] & 31 == 2),
                        "river intersects Ikoden grounds at ({x},{y})"
                    );
                }
            }
        });
    }
    assert_eq!(carriageway.len(), 57);
    let mut previous = None;
    for (y, road) in carriageway {
        assert!(
            road.abs_diff(bank[&y]) <= 1,
            "carriageway cuts or rises off its bank at y={y}"
        );
        if let Some(last) = previous {
            assert!(road.abs_diff(last) <= 1, "step in the carriageway at y={y}");
        }
        previous = Some(road);
    }
}
