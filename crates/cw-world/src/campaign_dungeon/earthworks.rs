//! Build a landmark's underlying landscape as part of terrain generation. The
//! signed distances below use site coordinates even in neighbouring voxel zones.
use super::{district_center, harbour_bed, room_count, station, terrain_surface, village};
use crate::{
    campaign::{self, Foundation},
    zone::{WATER_BLOCK, Zone},
};

/// Inland shoulders have to meet the finished Alpha river terrace, which is cut
/// after the initial soil and rock passes. Keep the early survey in the same
/// coordinate system until that last height change is known.
#[derive(Default)]
pub(crate) struct Earthworks {
    pub(crate) shifts: Vec<i32>,
    banks: Vec<Bank>,
    earth: [u8; 4],
    castle: Option<(usize, [i32; 2])>,
}

struct Bank {
    index: usize,
    surface: i32,
    native_water: Option<i32>,
    influence: f32,
}

pub(crate) fn prepare_ground(seed: i32, zone: &mut Zone, plan: &Foundation) -> Earthworks {
    let [sx, sy] = plan.zone;
    let Some((chapter, slot)) = campaign::dungeon_at(seed, sx, sy) else {
        return Earthworks::default();
    };
    let site = campaign::chapters(seed)[chapter].dungeons[slot];
    let [cx, cy] = site.center();
    if (chapter, slot) == (4, 1) {
        if [zone.x, zone.y] == plan.zone {
            harbour_bed::dredge(zone, [cx, cy], plan.half_size, 10);
        }
        return Earthworks::default();
    }
    // The pearl fishery builds its quays on the actual shoreline. A rectangular
    // island here would fill the harbour around its oyster beds.
    if (chapter, slot, site.variant) == (4, 0, 3) || zone.record.kind != 0 {
        return Earthworks::default();
    }

    let terraced = plan.follows_terrain();
    let keep = (chapter, slot) == (0, 2) && matches!(site.variant, 0 | 3);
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
    let mut banks = Vec::new();
    for y in y0.max(-h - shoulder)..=(y0 + 255).min(h + shoulder) {
        for x in x0.max(-w - shoulder)..=(x0 + 255).min(w + shoulder) {
            let bx = cx + x;
            let by = cy + y;
            let top = terrain_surface(zone, bx, by);
            let idx = ((bx & 255) + (by & 255) * 256) as usize;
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
                let d = if keep {
                    super::castle_plan::foundation_distance(site.variant, x, y)
                } else {
                    ((dx * dx + dy * dy) as f32).sqrt()
                };
                if d >= shoulder as f32 {
                    continue;
                }
                let portion = bank_influence(d, bx, by);
                let shift = ((plan.floor - top) as f32 * portion).round() as i32;
                if chapter != 4 && portion > 0. {
                    banks.push(Bank {
                        index: idx,
                        surface: top + shift,
                        native_water: super::landscape::waterline(zone.column(bx, by), top),
                        influence: portion,
                    });
                }
                shift
            };
            if delta == 0 {
                continue;
            }
            let col = zone.column_mut(bx, by);
            // Sea-level water is global. Lift or lower only the seabed, then
            // refill the water column to its original waterline.
            let wet = super::landscape::waterline(col, top);
            if let Some(water) = wet {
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
            super::landscape::shift_bed(col, top, delta, wet);
            if wet.is_none() && chapter == 4 && top + delta < 0 {
                col.blocks
                    .resize((1 - col.height).max(0) as usize, WATER_BLOCK);
            }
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
    Earthworks {
        shifts,
        banks,
        earth,
        castle: ((chapter, slot) == (0, 2)).then_some((site.variant, [cx, cy])),
    }
}

impl Earthworks {
    /// Never slice a surface boulder in half against a future ward. Keep rocks
    /// elsewhere on the hillside, including inside the castle's bounding box.
    pub(crate) fn clear_for_rock(&self, x: i32, y: i32, rx: i32, ry: i32) -> bool {
        self.castle.is_none_or(|(variant, [cx, cy])| {
            super::castle_plan::foundation_distance(variant, x - cx, y - cy) > rx.max(ry) as f32
        })
    }

    pub(crate) fn finish_riverbanks(&self, zone: &mut Zone, terrace_rocks: &mut [(i32, i32, i32)]) {
        for bank in &self.banks {
            let i = bank.index;
            let x = zone.x * 256 + (i % 256) as i32;
            let y = zone.y * 256 + (i / 256) as i32;
            let bed = terrain_surface(zone, x, y);
            let col = &mut zone.columns[i];
            let water = super::landscape::waterline(col, bed);
            // A terrace written against the shifted terrain must meet the actual
            // absolute surface of the river. Native lakes already use that datum.
            let waterline = water.map(|z| {
                if bank.native_water == Some(z) {
                    z
                } else {
                    z - self.shifts[i]
                }
            });
            let shore = bed + ((bank.surface - bed) as f32 * bank.influence).round() as i32;
            // Taper a slightly raised lip into the wet side of a low site. The
            // backslope descends gently to the courtyard before the walls start.
            let crown = 4. * bank.influence * (1. - bank.influence);
            let shore = waterline.map_or(shore, |z| {
                shore + (((z + 1 - shore).max(0) as f32) * crown).round() as i32
            });
            // The crest reaches the river at half influence. Its landward
            // slope may descend below the waterline but is outside the river.
            let waterline = waterline.filter(|&z| z > shore && bank.influence < 0.5);
            let cap = col.block_at(bed - col.height);
            let layer = if bed < col.height || matches!(cap[3] & 31, 0 | 2) {
                self.earth
            } else {
                cap
            };
            // Take the cut/fill from the actual bed. Do not push an entire
            // column of terrace water or a suspended grass cap up a hillside.
            // Keep the side of a cut bank visible down to native soil.
            // Columns can otherwise finish at the implicit, uncoloured bedrock.
            let depth = (col.height - (shore - 5)).max(0);
            if depth > 0 {
                col.resize(col.blocks.len() as i32 + depth, depth);
                col.blocks[..depth as usize].fill(self.earth);
            }
            let len = (shore + 1 - col.height) as usize;
            col.blocks.resize(len, self.earth);
            let fill =
                ((bank.surface.min(shore).min(bed) - col.height - 5).max(0) as usize).min(len);
            for b in &mut col.blocks[fill..] {
                if matches!(b[3] & 31, 0 | 2) {
                    *b = self.earth;
                }
            }
            col.blocks[len - 1] = layer;
            col.f14 = col.f14.min(shore);
            if let Some(water) = waterline {
                col.blocks
                    .resize((water + 1 - col.height) as usize, WATER_BLOCK);
            }
        }
        if self.banks.is_empty() {
            return;
        }
        // Rock seeds were recorded when the native terrace was cut. Set them
        // on the finished bed before the later rock painter consumes its RNG.
        for (x, y, z) in terrace_rocks {
            let index = ((*x & 255) + 256 * (*y & 255)) as usize;
            if self
                .banks
                .binary_search_by_key(&index, |bank| bank.index)
                .is_ok()
            {
                *z = terrain_surface(zone, *x, *y);
            }
        }
    }
}

/// Fraction of a rigid foundation's height carried into the adjoining soil.
pub(super) fn bank_influence(distance: f32, bx: i32, by: i32) -> f32 {
    if distance == 0. {
        return 1.;
    }
    if distance >= campaign::SHOULDER as f32 {
        return 0.;
    }
    let ripple = cw_math::value_noise_2d(f64::from(bx) / 52., f64::from(by) / 52.);
    let radius = campaign::SHOULDER as f32 * (0.88 + 0.12 * ripple);
    1. - smooth(distance / radius)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use crate::{World, campaign, generate::Stage};

    #[test]
    fn native_rock_blobs_leave_castle_walls_clear() {
        // These boulders used to form staircases straight over the Abbey's
        // south wall, a castle herb court and the back of a barracks.
        for (seed, x, y) in [(9, -59, -3), (17, 99, 13), (26, -108, 4)] {
            let mut world = World::new(seed);
            let site = campaign::chapters(seed)[0].dungeons[2];
            let [cx, cy] = site.center();
            let [zx, zy] = site.zone;
            world.generate_zone(zx, zy);
            let zone = world.zone(zx, zy).unwrap();
            let floor = zone.campaign_site.as_ref().unwrap().room_bounds(0).unwrap().0[2];
            for dx in -2..=2 {
                for dy in -2..=2 {
                    for h in floor + 2..=floor + 11 {
                        assert_ne!(zone.block(cx + x + dx, cy + y + dy, h)[3] & 0x3f, 0x26,
                            "native boulder breaches {} at ({}, {}, {h})", site.name, x + dx, y + dy);
                    }
                }
            }
        }
    }

    #[test]
    fn river_terracing_leaves_solid_ground_under_the_hill_castle() {
        let mut world = World::new(8);
        let site = campaign::chapters(8)[0].dungeons[2];
        let [cx, cy] = site.center();
        let [zx, zy] = site.zone;
        world.generate_zone_stages(zx, zy, &mut |stage, zone| {
            if stage != Stage::Terraces {
                return;
            }
            // Includes the verge where the original cap used to float seven
            // blocks above a lake. A relocated site can have dry land here.
            for x in cx - 25..=cx + 25 {
                for y in cy + 100..=cy + 119 {
                    let bed = super::terrain_surface(zone, x, y);
                    for z in bed - 4..=bed {
                        assert!(
                            !matches!(zone.block(x, y, z)[3] & 31, 0 | 2),
                            "hollow ground at {x},{y},{z}"
                        );
                    }
                }
            }
        });
    }

    #[test]
    fn ikoden_retains_the_hillside_outside_its_eastern_range() {
        let seed = 26879;
        let site = campaign::chapters(seed)[0].dungeons[2];
        let [zx, zy] = site.zone;
        let [cx, cy] = site.center();
        let plan = campaign::foundation(seed, zx, zy).unwrap();
        let mut verge = Vec::new();
        World::new(seed).generate_zone_stages(zx, zy, &mut |stage, zone| match stage {
            Stage::NativeTerrain => {
                for x in 99..=114 {
                    for y in -114..=-99 {
                        let h = super::terrain_surface(zone, cx + x, cy + y);
                        if h.abs_diff(plan.floor) >= 2 {
                            verge.push((x, y, h));
                        }
                    }
                }
            }
            Stage::Full => {
                let retained = verge
                    .iter()
                    .filter(|&&(x, y, h)| {
                        let ground = super::terrain_surface(zone, cx + x, cy + y);
                        ground.abs_diff(h) <= 1
                    })
                    .count();
                assert!(
                    verge.len() > 30 && retained * 10 >= verge.len() * 9,
                    "{retained}/{} native hillside columns survived",
                    verge.len()
                );
            }
            _ => {}
        });
    }

    #[test]
    fn terrace_water_meets_the_native_river_and_cannot_float_beside_a_ward() {
        use super::{Bank, Earthworks};
        use crate::zone::{WATER_BLOCK, Zone};
        let mut zone = Zone::new(0, 0);
        let earth = [110, 89, 66, 6];
        let mut works = Earthworks {
            shifts: vec![12; 3],
            banks: Vec::new(),
            earth,
            castle: None,
        };
        for (index, (surface, influence)) in
            [(151, 1.), (151, 0.1), (143, 0.94)].into_iter().enumerate()
        {
            let col = &mut zone.columns[index];
            // The late water pass placed an inland river at z=162 after a
            // 12-block earthwork uplift. The native water datum was z=150.
            col.height = 135;
            col.blocks.resize(11, earth);
            col.blocks.resize(28, WATER_BLOCK);
            works.banks.push(Bank {
                index,
                surface,
                native_water: None,
                influence,
            });
        }
        let mut rocks = [(0, 0, 162), (1, 0, 162), (3, 0, 170)];
        works.finish_riverbanks(&mut zone, &mut rocks);
        assert_eq!(rocks[0].2, 151);
        assert_eq!(rocks[1].2, super::terrain_surface(&zone, 1, 0));
        assert_eq!(rocks[2].2, 170);
        assert_eq!(zone.block(0, 0, 152)[3] & 31, 0);
        for z in 145..=151 {
            assert_eq!(zone.block(0, 0, z)[3] & 31, 6);
        }
        assert_eq!(zone.block(1, 0, 150)[3] & 31, 2);
        assert_eq!(zone.block(1, 0, 151)[3] & 31, 0);
        // A lower castle on the sheltered side of the lip remains dry.
        let bed = super::terrain_surface(&zone, 2, 0);
        assert!(bed < 150);
        assert_eq!(zone.block(2, 0, bed + 1)[3] & 31, 0);
    }
}
