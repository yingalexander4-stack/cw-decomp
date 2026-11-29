//! The hull and boarding plank share a berth with a surveyed maximum seabed
//! height. The same profile is applied before planting and before construction.

use crate::zone::{WATER_BLOCK, Zone};

pub(super) fn dredge(zone: &mut Zone, [cx, cy]: [i32; 2], [w, h]: [i32; 2], floor: i32) {
    let approach = h + (126 - w.max(h)).clamp(1, 36);
    let bed = (floor - 11).min(-1);
    let [zx, zy] = [zone.x * 256, zone.y * 256];
    for y in (cy - approach).max(zy)..=(cy + h + 1).min(zy + 255) {
        let width = if y < cy - h { 6 } else { w + 1 };
        for x in (cx - width).max(zx)..=(cx + width).min(zx + 255) {
            let c = zone.column_mut(x, y);
            if c.height > bed {
                // Later creature and decoration passes start their ground
                // search at f14. Move it down with a cut island column.
                c.f14 += bed - c.height;
                c.height = bed;
                c.blocks.clear();
            }
            c.blocks.truncate((bed + 1 - c.height).max(0) as usize);
            c.blocks.resize((1 - c.height) as usize, WATER_BLOCK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{World, campaign::chapters, generate::Stage};

    #[test]
    fn opening_a_berth_preserves_deep_seabed_and_the_banks_of_the_boarding_lane() {
        let mut zone = Zone::new(0, 0);
        let native = [73, 66, 58, 1];
        let [cx, cy] = [128, 128];
        for (x, y, height) in [(cx, cy, 14), (cx + 1, cy, -18), (cx + 7, cy - 23, 15)] {
            let col = zone.column_mut(x, y);
            col.height = height;
            col.f14 = height - 8;
            col.blocks = vec![native; 3];
        }
        dredge(&mut zone, [cx, cy], [31, 21], 10);
        let island = zone.column(cx, cy).clone();
        assert_eq!((island.height, island.f14), (-1, -9));
        assert_eq!(zone.block(cx, cy, 0), WATER_BLOCK);
        assert_eq!(zone.block(cx + 1, cy, -16), native);
        assert_eq!(zone.block(cx + 1, cy, -15), WATER_BLOCK);
        assert_eq!(zone.block(cx + 7, cy - 23, 15), native);
        dredge(&mut zone, [cx, cy], [31, 21], 10);
        assert_eq!(zone.column(cx, cy), &island);
    }

    #[test]
    fn seed_twelve_shipping_channel_is_already_open_before_planting() {
        let seed = 12;
        let mut world = World::new(seed);
        let ship = chapters(seed)[4].dungeons[1];
        let [cx, cy] = ship.center();
        // A native islet protruded above the water beside this ship's bow.
        let (x, y) = (cx - 39, cy - 61);
        let mut surveyed = Vec::new();
        world.generate_zone_stages(ship.zone[0], ship.zone[1], &mut |stage, zone| {
            if matches!(stage, Stage::Terrain | Stage::Trees) {
                assert_eq!(zone.block(x, y, 0)[3] & 31, 2, "{stage:?}");
                assert!(
                    (1..=8).all(|z| zone.block(x, y, z)[3] & 31 == 0),
                    "{stage:?}"
                );
                surveyed.push(stage);
            }
        });
        assert_eq!(surveyed, [Stage::Terrain, Stage::Trees]);
        let zone = world.zone(ship.zone[0], ship.zone[1]).unwrap();
        assert!(zone.campaign_site.is_some());
        let [x, y, z] = crate::campaign_dungeon::arrival(zone, &ship).map(|v| (v >> 16) as i32);
        assert!(!matches!(zone.block(x, y, z - 1)[3] & 31, 0 | 2));
    }
}
