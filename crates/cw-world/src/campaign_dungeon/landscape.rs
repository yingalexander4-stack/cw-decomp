//! A road to an actual piece of countryside, and native ground around the edges
//! of the masonry. A zone owns only the columns it physically contains.
use super::{Block, contour, shade, terrain_surface};
use crate::{
    campaign::{Dungeon, Foundation},
    zone::{Column, WATER_BLOCK, Zone},
};

/// Keep the original woodland or hillside around the rim of a rigid foundation.
/// Rooms and paths are marked only after grading, so their floors are protected.
pub(super) fn remember_verges(zone: &Zone, [w, h]: [i32; 2]) -> Vec<(usize, i32, Column)> {
    zone.columns
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let x = (i % 256) as i32 - 128;
            let y = (i / 256) as i32 - 128;
            let margin = (w - x.abs()).min(h - y.abs());
            ((0..25).contains(&margin) && !(x.abs() < 11 && y < -h + 17))
                .then(|| (i, margin, c.clone()))
        })
        .collect()
}
pub(super) fn restore_verges(
    zone: &mut Zone,
    marks: &[u64],
    samples: Vec<(usize, i32, Column)>,
    floor: i32,
) {
    if samples.is_empty() {
        return;
    }
    let dist = distance_to_construction(marks);
    for (i, margin, mut original) in samples {
        let d = i32::from(dist[i]);
        if d < 5 {
            continue;
        }
        let top = original
            .blocks
            .iter()
            .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8))
            .map_or(original.height - 1, |z| original.height + z as i32);
        if top < 1 {
            continue;
        }
        // Ease the bank into a walkable slope near the wall. Farther away,
        // keep the relief of the native soil and the height of its groundcover.
        let relief = (d - 4).min(margin).min(25 - margin);
        let fitted = top.clamp(floor - relief, floor + relief);
        if fitted != top {
            let water = waterline(&original, top);
            shift_bed(&mut original, top, fitted - top, water);
        }
        zone.columns[i] = original;
    }
}

fn distance_to_construction(marks: &[u64]) -> Vec<u8> {
    let mut dist: Vec<u8> = (0..256 * 256)
        .map(|i| {
            if marks[i / 64] & (1 << (i % 64)) != 0 {
                0
            } else {
                30
            }
        })
        .collect();
    for i in 0..dist.len() {
        if i % 256 > 0 {
            dist[i] = dist[i].min(dist[i - 1] + 1);
        }
        if i >= 256 {
            dist[i] = dist[i].min(dist[i - 256] + 1);
        }
    }
    for i in (0..dist.len()).rev() {
        if i % 256 < 255 {
            dist[i] = dist[i].min(dist[i + 1] + 1);
        }
        if i + 256 < dist.len() {
            dist[i] = dist[i].min(dist[i + 256] + 1);
        }
    }
    dist
}

/// Sample the actual island and seabed before the fishery's platforms go in.
/// Its approach and the packed ground directly beneath its buildings stay firm.
pub(super) fn remember_shore(zone: &Zone, [w, h]: [i32; 2]) -> Vec<(usize, Column)> {
    let mut samples = Vec::new();
    for y in -h..=h {
        for x in -w..=w {
            if x.abs() <= 5 && y < -h + 4 {
                continue;
            }
            let i = ((x + 128) + 256 * (y + 128)) as usize;
            samples.push((i, zone.columns[i].clone()));
        }
    }
    samples
}

pub(super) fn restore_shore(
    zone: &mut Zone,
    marks: &[u64],
    samples: Vec<(usize, Column)>,
    floor: i32,
) -> Vec<i32> {
    let distance = distance_to_construction(marks);
    let mut shifts = vec![0; zone.columns.len()];
    for (i, mut original) in samples {
        let d = i32::from(distance[i]);
        if d == 0 {
            continue;
        }
        let bed = original
            .blocks
            .iter()
            .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8))
            .map_or(original.height - 1, |k| original.height + k as i32);
        // A shallow apron around the active beds tapers into the original
        // seabed within eight blocks. Its water stays at sea level. Beyond the
        // quay the unworked shore, islets and deeper channels keep their shape.
        let edge = if bed < 0 { -1 } else { floor };
        let delta = if d >= 8 {
            0
        } else {
            ((edge - bed) as f32 * ((8 - d) as f32 / 8.).powi(2)).round() as i32
        };
        if delta != 0 {
            if bed < 0 {
                original
                    .blocks
                    .truncate((bed + 1 - original.height).max(0) as usize);
            }
            original.height += delta;
            original.f14 += delta;
            if bed < 0 {
                original
                    .blocks
                    .resize((1 - original.height).max(0) as usize, WATER_BLOCK);
            }
            shifts[i] = delta;
        }
        zone.columns[i] = original;
    }
    shifts
}

fn track_material(chapter: usize, at: [i32; 2], wheel_rut: bool) -> Block {
    let base = [
        [146, 120, 85, 1],
        [202, 174, 122, 1],
        [192, 203, 206, 1],
        [132, 112, 74, 1],
        [170, 150, 114, 1],
        [119, 104, 99, 1],
    ][chapter];
    let noise = (at[0] * 3 + at[1] * 7).rem_euclid(9) as i16 - 4;
    shade(base, noise - if wheel_rut { 10 } else { 0 })
}

/// Stone setts fan out to the full gate, break into patches of gravel, then
/// disappear into the existing cart track. The wheel tracks cross the joint.
fn carriage_surface(x: i32, y: i32, distance: i32, rut: bool) -> Block {
    let course = x.div_euclid(3) + 3 * y.div_euclid(2);
    if distance <= 18 + course.rem_euclid(11) {
        let grain = (course.rem_euclid(7) - 3) as i16;
        let base = if rut { [143, 139, 125, 1] } else { [163, 158, 141, 1] };
        return crate::surface::Finish::Ashlar.apply(shade(base, grain * 2));
    }
    track_material(0, [x, y], rut)
}

pub(super) fn waterline(column: &Column, bed: i32) -> Option<i32> {
    column
        .blocks
        .iter()
        .rposition(|block| block[3] & 31 == 2)
        .map(|index| column.height + index as i32)
        .filter(|&height| height > bed)
        .or_else(|| (bed < 0).then_some(0))
}

/// Move soil and its surface detail together, while keeping rivers and lakes
/// level with the adjoining ungraded columns.
pub(super) fn shift_bed(column: &mut Column, bed: i32, delta: i32, water: Option<i32>) {
    if water.is_some() {
        column
            .blocks
            .truncate((bed + 1 - column.height).max(0) as usize);
    }
    column.height += delta;
    column.f14 += delta;
    if let Some(level) = water.filter(|&z| z > bed + delta) {
        column
            .blocks
            .resize((level + 1 - column.height).max(0) as usize, WATER_BLOCK);
    }
}

/// Lay the surveyed approach before the outer wards. The first waypoint is at
/// the preexisting gate or at the village road end. The last is native dry land.
pub(super) fn driveway(
    zone: &mut Zone,
    d: &Dungeon,
    plan: &Foundation,
    native_props: usize,
) -> usize {
    let path = &plan.driveway;
    if path.len() < 2 {
        return native_props;
    }
    let [cx, cy] = d.center();
    let [zx, zy] = [zone.x * 256 - cx, zone.y * 256 - cy];
    let end = path[path.len() - 1];
    let gate_floor = if d.chapter == 4 && super::village(d.chapter, d.slot, d.variant) {
        path[0][2]
    } else {
        plan.floor_at(path[0][0], path[0][1])
    }
    .max(1);
    let castle_road = (d.chapter, d.slot) == (0, 2);
    let verge = if castle_road { 16i32 } else { 7 };
    let mut tiles = std::collections::BTreeMap::<(i32, i32), (i32, i32, i32)>::new();
    // Select the nearest centerline for each column. Adjacent bends and zone
    // edges use the same cross-section irrespective of generation order.
    for pair in path.windows(2) {
        let [x, y, z] = pair[0];
        let [xx, yy, zz] = pair[1];
        let n = (xx - x).abs().max((yy - y).abs()).max(1);
        for k in 0..=n {
            let px = x + (xx - x) * k / n;
            let py = y + (yy - y) * k / n;
            let height = (z as f32 + (zz - z) as f32 * k as f32 / n as f32).round() as i32;
            if px + verge < zx || px - verge > zx + 255 || py + verge < zy || py - verge > zy + 255 {
                continue;
            }
            for dy in -verge..=verge {
                for dx in -verge..=verge {
                    let at = (px + dx, py + dy);
                    if at.0 < zx
                        || at.0 > zx + 255
                        || at.1 < zy
                        || at.1 > zy + 255
                        || at.1 > path[0][1]
                    {
                        continue;
                    }
                    let r = dx * dx + dy * dy;
                    if r > verge * verge {
                        continue;
                    }
                    let meters = (py - path[0][1]).abs();
                    tiles
                        .entry(at)
                        .and_modify(|old| {
                            if r < old.0 {
                                *old = (r, height, meters)
                            }
                        })
                        .or_insert((r, height, meters));
                }
            }
        }
    }
    if tiles.is_empty() {
        return native_props;
    }
    // Meltwater around a Ruined Hall can stand above its surveyed road. Fit
    // the short transition onto each timber span before laying the dry treads.
    let bridge_floor = if (d.chapter, d.slot, d.variant) == (2, 1, 2) {
        let length = (end[1] - path[0][1]).unsigned_abs() as usize;
        let mut profile = vec![0; length + 1];
        for (&(x, y), &(r, _, meters)) in &tiles {
            if r > 12 {
                continue;
            }
            let (wx, wy) = (cx + x, cy + y);
            let native = terrain_surface(zone, wx, wy);
            if let Some(water) = waterline(zone.column(wx, wy), native) {
                let z = &mut profile[meters as usize];
                *z = (*z).max(water + 1);
            }
        }
        for i in 1..=length {
            profile[i] = profile[i].max(profile[i - 1] - 1);
        }
        for i in (0..length).rev() {
            profile[i] = profile[i].max(profile[i + 1] - 1);
        }
        profile
    } else {
        Vec::new()
    };
    let mut marks = vec![0u64; 1024];
    let mut shifts = vec![0; 65536];
    let mut built = false;
    for ((x, y), (r, grade, from_gate)) in tiles {
        let (wx, wy) = (cx + x, cy + y);
        let native = terrain_surface(zone, wx, wy);
        let wet = waterline(zone.column(wx, wy), native);
        let dist_to_end = (x - end[0]).abs().max((y - end[1]).abs());
        // The survey sampled the original hillside. Carry the road through the
        // same earthworks as its verges, on both sides of the zone boundary.
        let grade = if castle_road {
            let [w, h] = plan.reserved_half_size;
            let distance = if matches!(d.variant, 0 | 3) {
                super::castle_plan::foundation_distance(d.variant, x, y)
            } else {
                let dx = (x.abs() - w).max(0);
                let dy = (y.abs() - h).max(0);
                ((dx * dx + dy * dy) as f32).sqrt()
            };
            let influence = super::earthworks::bank_influence(distance, wx, wy);
            grade + ((gate_floor - grade) as f32 * influence).round() as i32
        } else {
            grade
        };
        let mut road = grade
            .max(1)
            .clamp(gate_floor - from_gate, gate_floor + from_gate);
        if let Some(water) = wet {
            road = road.max(water + 1);
        }
        // The final span eases into the real voxel heights rather than trusting
        // the interpolated terrain survey for the last step onto countryside.
        if wet.is_none() && dist_to_end < 20 {
            road = native.clamp(road - (20 - dist_to_end), road + 20 - dist_to_end);
        }
        if from_gate == 0 && (x - path[0][0]).abs() <= 4 {
            // The gate itself is the end of a finished walkable surface. The
            // exterior tread meets that same floor across the entire opening.
            road = gate_floor.max(wet.map_or(1, |h| h + 1));
        }
        if let Some(&bank) = bridge_floor.get(from_gate as usize) {
            road = road.max(bank);
        }
        let index = ((wx & 255) + 256 * (wy & 255)) as usize;
        let radius = (r as f32).sqrt();
        let half_width = if castle_road {
            3.5 + 3. * (1. - from_gate as f32 / 32.).clamp(0., 1.)
        } else {
            3.5
        };
        if radius > half_width {
            if wet.is_some() {
                continue;
            }
            let shoulder = radius as i32 - 3;
            let blend = if castle_road {
                let t = (1. - (radius - half_width) / 9.).clamp(0., 1.);
                t * t * (3. - 2. * t)
            } else {
                ((7. - radius) / 4.).clamp(0., 1.)
            };
            let height = native + ((road - native) as f32 * blend).round() as i32;
            let delta = (height - native).clamp(-12, 12);
            if delta != 0 && shoulder > 0 {
                let c = &mut zone.columns[index];
                c.height += delta;
                c.f14 += delta;
                shifts[index] = delta;
            }
            continue;
        }
        let c = &mut zone.columns[index];
        // Cross unavoidable water with a low timber deck. The space beneath it
        // stays open, with a pair of supporting piles at six-block intervals.
        if let Some(water) = wet {
            c.height = c.height.min(native);
            c.blocks.truncate((native - c.height + 1).max(0) as usize);
            c.blocks
                .resize((water + 1 - c.height).max(0) as usize, WATER_BLOCK);
            c.blocks
                .resize((road - c.height + 1) as usize, crate::zone::AIR_BLOCK);
            if (7..=12).contains(&r) && y.rem_euclid(6) == 0 {
                for h in native + 1..road {
                    c.blocks[(h - c.height) as usize] = [104, 81, 57, 1];
                }
            }
            c.blocks[(road - c.height) as usize] = if y.rem_euclid(4) == 0 {
                [142, 109, 72, 1]
            } else {
                [172, 136, 90, 1]
            };
        } else {
            c.height = c.height.min(road);
            c.blocks
                .resize((road - c.height + 1) as usize, [136, 118, 96, 1]);
            let rut = r == 4 || r == 5;
            c.blocks[(road - c.height) as usize] = if castle_road {
                carriage_surface(x, y, from_gate, rut)
            } else {
                track_material(d.chapter, [x, y], rut)
            };
        }
        marks[index / 64] |= 1 << (index % 64);
        built = true;
    }
    if !built {
        return native_props;
    }
    let n = zone
        .campaign_site
        .as_ref()
        .map_or(zone.statics.len(), |s| s.native_statics);
    contour::fit_native(zone, &marks, &shifts, native_props, n)
}

#[cfg(test)]
mod tests {
    use crate::{World, campaign, generate::Stage, zone::Column};

    #[test]
    fn ikoden_carriage_road_follows_its_graded_banks() {
        let mut world = World::new(campaign::SEED);
        let castle = campaign::chapters(campaign::SEED)[0].dungeons[2];
        let [cx, cy] = castle.center();
        let [zx, zy] = castle.zone;
        // These five cross sections span the gate-side end of the country road
        // in the neighbouring zone. A narrow walkable trench fails this check.
        world.generate_zone(zx, zy - 1);
        let verge = world.zone(zx, zy - 1).unwrap();
        for y in [-130, -140, -145, -150, -160] {
            let road = super::terrain_surface(verge, cx, cy + y);
            for x in [-12, 12] {
                let bank = super::terrain_surface(verge, cx + x, cy + y);
                assert!(bank.abs_diff(road) <= 2, "road {road}, bank {bank} at {x},{y}");
            }
        }
    }

    #[test]
    fn pearl_fishery_stays_open_to_the_native_sea() {
        let mut world = World::new(1);
        let site = campaign::chapters(1)[4].dungeons[0];
        assert_eq!(site.variant, 3);
        let [zx, zy] = site.zone;
        let mut native_water = Vec::new();
        let bed = |c: &Column| {
            c.blocks
                .iter()
                .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8))
                .map_or(c.height - 1, |i| c.height + i as i32)
        };
        world.generate_zone_stages(zx, zy, &mut |stage, zone| {
            if stage != Stage::Decor2 {
                return;
            }
            // This outer strip belongs to the original sea on the east of the
            // pearl beds. The former rectangular earthwork entirely filled it.
            for x in 77..=86 {
                for y in -66..=58 {
                    let (bx, by) = (zx * 256 + 128 + x, zy * 256 + 128 + y);
                    let top = bed(zone.column(bx, by));
                    if top < -1 {
                        native_water.push((bx, by, top));
                    }
                }
            }
        });
        let zone = world.zone(zx, zy).unwrap();
        let restored = native_water
            .iter()
            .filter(|&&(x, y, z)| bed(zone.column(x, y)) == z && zone.block(x, y, 0)[3] & 31 == 2)
            .count();
        assert!(native_water.len() > 300);
        assert!(
            restored * 10 >= native_water.len() * 9,
            "only {restored}/{} native water columns remain",
            native_water.len()
        );
    }
}
