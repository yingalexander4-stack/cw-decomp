//! Build a landmark's underlying landscape as part of terrain generation. The
//! signed distances below use site coordinates even in neighbouring voxel zones.
use super::{district_center, harbour_bed, room_count, station, terrain_surface, village};
use crate::{
    campaign::{self, Foundation},
    zone::{WATER_BLOCK, Zone},
};

pub(crate) fn prepare_ground(seed: i32, zone: &mut Zone, plan: &Foundation) -> Vec<i32> {
    let [sx, sy] = plan.zone;
    let Some((chapter, slot)) = campaign::dungeon_at(seed, sx, sy) else {
        return Vec::new();
    };
    let site = campaign::chapters(seed)[chapter].dungeons[slot];
    let [cx, cy] = site.center();
    if (chapter, slot) == (4, 1) {
        if [zone.x, zone.y] == plan.zone {
            harbour_bed::dredge(zone, [cx, cy], plan.half_size, 10);
        }
        return Vec::new();
    }
    // The pearl fishery builds its quays on the actual shoreline. A rectangular
    // island here would fill the harbour around its oyster beds.
    if (chapter, slot, site.variant) == (4, 0, 3) || zone.record.kind != 0 {
        return Vec::new();
    }

    let terraced = plan.follows_terrain();
    let mut courts = Vec::new();
    if terraced {
        for room in 0..room_count(chapter, slot) {
            let [x, y, _] = station(chapter, slot, site.variant, room);
            courts.push([x, y]);
        }
        if village(chapter, slot, site.variant) {
            courts.extend((0..4).map(|ward| district_center(chapter, slot, site.variant, ward)));
        }
    }
    let [w, h] = plan.reserved_half_size;
    let shoulder = campaign::SHOULDER;
    let earth = [
        [128, 98, 65, 6],
        [172, 126, 75, 6],
        [132, 144, 160, 6],
        [106, 80, 56, 6],
        [153, 132, 95, 6],
        [87, 66, 72, 6],
    ][chapter];
    let [x0, y0] = [zone.x * 256 - cx, zone.y * 256 - cy];
    let mut shifts = vec![0i32; 256 * 256];
    for y in y0.max(-h - shoulder)..=(y0 + 255).min(h + shoulder) {
        for x in x0.max(-w - shoulder)..=(x0 + 255).min(w + shoulder) {
            let bx = cx + x;
            let by = cy + y;
            let top = terrain_surface(zone, bx, by);
            let delta = if terraced {
                // Keep the hillside and each village's distinct street levels.
                // Only take the roughness out of the ground around a future
                // occupied court. Waterfronts and wetlands retain their water.
                if top <= 0 {
                    continue;
                }
                let d = courts
                    .iter()
                    .map(|&[a, b]| (x - a).abs().max((y - b).abs()))
                    .min()
                    .unwrap_or(i32::MAX);
                if d >= 28 {
                    continue;
                }
                let portion = 1.0 - smooth((d - 12).max(0) as f32 / 16.0);
                ((plan.floor_at(x, y) - top).clamp(-8, 8) as f32 * portion).round() as i32
            } else {
                let dx = (x.abs() - w).max(0);
                let dy = (y.abs() - h).max(0);
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d >= shoulder as f32 {
                    continue;
                }
                // Feather cuts and fills over the neighbouring hills. A broad,
                // seeded variation in the outer bank breaks up square contours.
                let ripple = if d == 0.0 {
                    0.0
                } else {
                    cw_math::value_noise_2d(f64::from(bx) / 52.0, f64::from(by) / 52.0)
                };
                let radius = shoulder as f32 * (0.88 + 0.12 * ripple);
                let portion = 1.0 - smooth(d / radius);
                ((plan.floor - top) as f32 * portion).round() as i32
            };
            if delta == 0 {
                continue;
            }
            let col = zone.column_mut(bx, by);
            // Sea-level water is global. Lift or lower only the seabed, then
            // refill the water column to its original waterline.
            let wet = col
                .blocks
                .iter()
                .rposition(|b| b[3] & 31 == 2)
                .map(|k| col.height + k as i32)
                .filter(|&z| z > top)
                .or_else(|| (top < 0).then_some(0));
            if let Some(water) = wet {
                col.blocks.truncate((top + 1 - col.height).max(0) as usize);
                // Below an inland lake, leave the outer water at the survey's
                // waterline too, rather than raising the entire lake as land.
                let bed = top + delta;
                if bed >= water && chapter == 4 {
                    col.set_raw(top - col.height, [183, 162, 119, 1]);
                }
            }
            let depth = (col.height - (top - 6)).clamp(0, 7);
            if depth > 0 {
                col.resize(col.blocks.len() as i32 + depth, depth);
                col.blocks[..depth as usize].fill(earth);
            }
            col.height += delta;
            col.f14 += delta;
            if let Some(water) = wet.filter(|&z| z > top + delta) {
                col.blocks
                    .resize((water + 1 - col.height).max(0) as usize, WATER_BLOCK);
            } else if chapter == 4 && top + delta < 0 {
                col.blocks
                    .resize((1 - col.height).max(0) as usize, WATER_BLOCK);
            }
            let idx = ((bx & 255) + (by & 255) * 256) as usize;
            shifts[idx] = delta;
        }
    }
    // The base terrain pass can already have left fish or cave marks in this
    // zone. Vegetation and surface features run after us and need no translation.
    let lift = |x: i32, y: i32| shifts[((x & 255) + (y & 255) * 256) as usize];
    for spawn in &mut zone.spawns {
        spawn.z += i64::from(lift((spawn.x >> 16) as i32, (spawn.y >> 16) as i32)) << 16;
    }
    for item in &mut zone.items {
        item.z += i64::from(lift((item.x >> 16) as i32, (item.y >> 16) as i32)) << 16;
    }
    for prop in &mut zone.statics {
        prop.z += i64::from(lift((prop.x >> 16) as i32, (prop.y >> 16) as i32)) << 16;
    }
    for (x, y, z) in &mut zone.marks {
        *z += lift(*x, *y);
    }
    shifts
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use crate::{World, campaign, generate::Stage};

    #[test]
    fn hill_castle_terracing_keeps_the_native_wetland_on_solid_ground() {
        let mut world = World::new(8);
        let [zx, zy] = campaign::chapters(8)[0].dungeons[2].zone;
        let [x, y] = [zx * 256 + 115, zy * 256 + 241];
        let mut raised = None;
        world.generate_zone_stages(zx, zy, &mut |stage, zone| {
            if stage == Stage::Terrain {
                let c = zone.column(x, y);
                raised = Some(c.height + c.blocks.len() as i32 - 1);
            }
            if stage == Stage::Terraces {
                let cap = raised.unwrap();
                // On the old height field the bank at z138 was left in the
                // sky, with seven blocks of air below and water underneath.
                assert_eq!(zone.block(x, y, cap)[3] & 31, 0);
                let bed = super::terrain_surface(zone, x, y);
                assert_eq!(zone.block(x, y, bed + 1)[3] & 31, 2);
                assert!(!matches!(zone.block(x, y, bed - 1)[3] & 31, 0 | 2));
            }
        });
    }
}
