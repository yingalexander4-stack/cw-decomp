//! Inspect the finished solids after ward clearance and terrain draping.
use super::super::{THEMES, terrain_surface};
use crate::{World, campaign};

#[test]
fn forest_stockade_towers_have_load_bearing_walls_down_to_their_feet() {
    for seed in [6, 26879] {
        let fort = campaign::chapters(seed)[0].dungeons[1];
        assert_eq!(fort.variant, 0);
        let mut world = World::new(seed);
        world.generate_zone(fort.zone[0], fort.zone[1]);
        let zone = world.zone(fort.zone[0], fort.zone[1]).unwrap();
        let [cx, cy] = fort.center();
        for side in [-1, 1] {
            let (x, y) = (cx + side * 97, cy + 32);
            // At the centre the finial ends 46 blocks above the tower footing.
            let floor = terrain_surface(zone, x, y) - 46;
            assert_eq!(zone.block(x, y, floor + 24), THEMES[1].accent);
            for dx in [-6, 6] {
                for dy in [-6, 6] {
                    for z in 1..=24 {
                        assert_ne!(
                            zone.block(x + dx, y + dy, floor + z)[3] & 31,
                            0,
                            "seed {seed}: the flank tower on side {side} has no support at {dx},{dy},{z}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_watchtower_roof_and_mill_drum_meet_their_lower_storeys() {
    for (seed, dx, dy, from, to) in [(26879, 10, 10, 10, 31), (9, 12, 5, 10, 15)] {
        let watch = campaign::chapters(seed)[0].dungeons[0];
        let mut world = World::new(seed);
        world.generate_zone(watch.zone[0], watch.zone[1]);
        let zone = world.zone(watch.zone[0], watch.zone[1]).unwrap();
        let [x, y, floor] = zone.campaign_site.as_ref().unwrap().gate_center;
        for height in from..=to {
            assert_ne!(
                zone.block(x + dx, y + dy, floor + height)[3] & 31,
                0,
                "{} has a gap below its roof at height {height}",
                watch.name
            );
        }
    }
}

#[test]
fn the_timber_village_cottages_stand_on_the_original_riverbed() {
    let village = campaign::chapters(15)[0].dungeons[1];
    assert_eq!(village.variant, 1);
    let mut world = World::new(15);
    world.generate_zone(village.zone[0], village.zone[1]);
    let zone = world.zone(village.zone[0], village.zone[1]).unwrap();
    let [cx, cy] = village.center();
    for [dx, dy] in [[-72, -65], [82, 68]] {
        let (x, y) = (cx + dx, cy + dy);
        let column = zone.column(x, y);
        let floor = column.height
            + column
                .blocks
                .iter()
                .position(|block| *block == super::shade(super::PLANK, -15))
                .expect("the cottage has its plank floor") as i32;
        for below in 1..=12 {
            assert!(
                !matches!(zone.block(x, y, floor - below)[3] & 31, 0 | 2 | 7 | 8),
                "unsupported cottage at {dx},{dy}: gap {below} blocks below the floor"
            );
        }
    }
}

#[test]
fn the_low_quarry_bench_and_its_haul_road_are_open_to_the_sky() {
    let quarry = campaign::chapters(23)[0].dungeons[1];
    assert_eq!(quarry.variant, 2);
    let mut world = World::new(23);
    world.generate_zone(quarry.zone[0], quarry.zone[1]);
    let zone = world.zone(quarry.zone[0], quarry.zone[1]).unwrap();
    let [cx, cy] = quarry.center();
    let ([_, _, floor], _) = zone.campaign_site.as_ref().unwrap().room_bounds(5).unwrap();
    // One point lies in the fighting court. The other is on the road between
    // benches, where the same stratum extended beyond the encounter boundary.
    for [dx, dy] in [[-15, 62], [-3, 64]] {
        for h in 1..=20 {
            assert_eq!(
                zone.block(cx + dx, cy + dy, floor + h)[3] & 31,
                0,
                "hanging quarry rock at {dx},{dy} height {h}"
            );
        }
    }
}
