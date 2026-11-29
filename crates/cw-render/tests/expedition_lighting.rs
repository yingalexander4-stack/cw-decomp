//! Exercise the actual generated masonry and the same light flood and vertex
//! sampler that a chunk build consumes. The two guardians had dark patches in
//! front of the old wall torches, especially at the centre of a sealed pyramid.
use cw_render::light::{ZoneColumns, compute_light, vertex_light};
use cw_world::{World, campaign, campaign_dungeon};

#[test]
fn castle_and_pyramid_guardians_are_visible_across_the_arena() {
    let mut world = World::new(campaign::SEED);
    for chapter in &campaign::chapters(campaign::SEED)[..2] {
        let dungeon = chapter.dungeons[2];
        let [zx, zy] = dungeon.zone;
        world.generate_zone(zx, zy);
        let zone = world.zone_mut(zx, zy).unwrap();
        campaign_dungeon::set_boss_gate(zone, true);
        let boss = campaign_dungeon::room_count(dungeon.chapter, dungeon.slot) - 1;
        let ([cx, cy, floor], [rx, ry]) = zone
            .campaign_site
            .as_ref()
            .unwrap()
            .room_bounds(boss)
            .unwrap();
        // More than the flood radius separates sampled floor from the lit bounds.
        compute_light(
            &mut ZoneColumns(zone),
            cx - rx - 20,
            cy - ry - 20,
            cx + rx + 21,
            cy + ry + 21,
            0,
        );
        let zone = world.zone(zx, zy).unwrap();
        let mut baked = Vec::new();
        for i in -3..=3 {
            for j in -3..=3 {
                let (x, y) = (cx + i * rx / 4, cy + j * ry / 4);
                if zone.block(x, y, floor + 1)[3] & 31 != 0
                    || matches!(zone.block(x, y, floor)[3] & 31, 0 | 2)
                {
                    continue;
                }
                baked.push(vertex_light(&world, x, y, floor + 1, [1.; 4], [0, 0, 1], false)[3]);
                // At minimum flicker radius (14.5 blocks), an emitter within 12
                // blocks can illuminate both the meshed floor and an unlit creature.
                let near = zone
                    .props
                    .iter()
                    .filter(|p| p.flags & 1 != 0 && p.f2c.iter().all(|c| *c > 0.45))
                    .any(|p| {
                        let dx = (p.x - ((i64::from(x) << 16) + 32768)) as f32 / 65536.;
                        let dy = (p.y - ((i64::from(y) << 16) + 32768)) as f32 / 65536.;
                        let dz = (p.z - (i64::from(floor + 1) << 16)) as f32 / 65536.;
                        dx * dx + dy * dy + dz * dz < 12. * 12.
                    });
                assert!(near, "{} lacks lamplight at ({i},{j})", dungeon.name);
            }
        }
        assert!(baked.len() > 32, "too little walking surface sampled");
        baked.sort_by(f32::total_cmp);
        assert!(
            baked[baked.len() / 2] > 0.12,
            "{} guardian floor is underexposed",
            dungeon.name
        );
    }
}
