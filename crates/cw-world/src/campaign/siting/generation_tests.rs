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
