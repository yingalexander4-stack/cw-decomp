//! Survey candidate zones before the innkeeper publishes any destination. Only the
//! native region records and terrain functions are needed, not a generated voxel zone.
use super::{Chapter, Dungeon, biome_center, region, regional_chapter};
use crate::{World, campaign_dungeon::footprint};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

#[derive(Clone, Copy)]
pub(crate) struct Foundation {
    pub zone: [i32; 2],
    pub half_size: [i32; 2],
    pub floor: i32,
    /// Nine by nine native height samples, 32 blocks apart. Rigid monuments
    /// instead use a single masonry datum.
    grades: Option<[i16; 81]>,
}

impl Foundation {
    pub(crate) fn follows_terrain(&self) -> bool {
        self.grades.is_some()
    }

    /// Absolute surface elevation at a local block; the same deterministic survey
    /// is shared by buildings, roads, encounter records, and neighbouring zones.
    pub(crate) fn floor_at(&self, x: i32, y: i32) -> i32 {
        let Some(samples) = &self.grades else {
            return self.floor;
        };
        let axis = |n: i32| {
            let offset = (n + 128).clamp(0, 256);
            let i = (offset / 32).min(7);
            (i as usize, (offset - i * 32) as f32 / 32.0)
        };
        let (i, fx) = axis(x);
        let (j, fy) = axis(y);
        let a = j * 9 + i;
        let lerp = |k: usize| f32::from(samples[k]) * (1.0 - fx) + f32::from(samples[k + 1]) * fx;
        (lerp(a) * (1.0 - fy) + lerp(a + 9) * fy).round() as i32
    }

    /// A loose surface rock crossing a future enclosure would leave half a rock
    /// sticking through the outer wall when the builder grades its interior.
    pub(crate) fn intersects_rock(self, x: i32, y: i32, rx: i32, ry: i32) -> bool {
        let [cx, cy] = self.zone.map(|z| z * 256 + 128);
        (x - cx).abs() <= self.half_size[0] + rx + 6 && (y - cy).abs() <= self.half_size[1] + ry + 6
    }
}

pub(super) struct Atlas {
    pub chapters: [Chapter; 6],
    foundations: [[Foundation; 3]; 6],
    pub(super) towns: [Option<super::FrontierTown>; 5],
}

// The simulation, generator and renderer ask about the same seed. The fast path
// needs no lock and the shared history is bounded when switching worlds.
type CachedAtlas = Arc<OnceLock<Atlas>>;
thread_local! { static LAST: RefCell<Option<(i32, CachedAtlas)>> = const { RefCell::new(None) }; }
static RECENT: LazyLock<Mutex<VecDeque<(i32, CachedAtlas)>>> = LazyLock::new(Mutex::default);

pub(super) fn with_atlas<R>(seed: i32, read: impl FnOnce(&Atlas) -> R) -> R {
    LAST.with_borrow_mut(|last| {
        if !matches!(last, Some((s, _)) if *s == seed) {
            let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
            let atlas = if let Some((_, atlas)) = recent.iter().find(|(s, _)| *s == seed) {
                Arc::clone(atlas)
            } else {
                let atlas = CachedAtlas::default();
                if recent.len() == 8 {
                    recent.pop_front();
                }
                recent.push_back((seed, Arc::clone(&atlas)));
                atlas
            };
            *last = Some((seed, atlas));
        }
        read(last.as_ref().unwrap().1.get_or_init(|| survey(seed)))
    })
}

/// The shoulder of a large foundation can continue into the next native zone.
/// Sites are separated by several zones, so at most one can intersect a zone.
pub(crate) fn foundation(seed: i32, zx: i32, zy: i32) -> Option<Foundation> {
    let [rx, ry] = super::biome_region_at(zx * 256 + 128, zy * 256 + 128);
    // A shoulder can cross the stored biome edge even when the nearest
    // climate point of the entire building is still its assigned biome.
    if (rx - super::STARTER_BIOME).abs() > 5 || (ry - super::STARTER_BIOME).abs() > 5 {
        return None;
    }
    with_atlas(seed, |a| {
        a.foundations.iter().flatten().copied().find(|site| {
            let [w, h] = site.half_size;
            let [x, y] = site.zone;
            (zx - x).abs() * 256 <= w + SHOULDER + 128 && (zy - y).abs() * 256 <= h + SHOULDER + 128
        })
    })
}

pub(crate) const SHOULDER: i32 = 72;

fn survey(seed: i32) -> Atlas {
    // World::new only establishes the fixed Ocean bays; it does not need an atlas.
    let mut world = World::without_frontiers(seed, true);
    let mut chapters: [Chapter; 6] = std::array::from_fn(|i| regional_chapter(seed, i));
    let towns = std::array::from_fn(|i| {
        let town = super::towns::locate(&mut world, i + 1, &chapters);
        if let Some(t) = town {
            chapters[i + 1].hub = t.hub();
        }
        town
    });
    // The dungeon survey reads the same town cells and shore as actual terrain.
    let mut world = World::without_frontiers(seed, true);
    world.install_frontiers(towns);
    let foundations = std::array::from_fn(|chapter| {
        let center = biome_center(seed, chapter);
        let mut used = chapters[chapter].dungeons.map(|d| d.zone);
        std::array::from_fn(|slot| {
            let dungeon = chapters[chapter].dungeons[slot];
            let extent = footprint(chapter, slot, dungeon.variant);
            let mut site = Foundation {
                zone: dungeon.zone,
                half_size: extent,
                floor: 0,
                grades: None,
            };
            // The ship already has a permanent deepwater anchorage. Survey the
            // other Ocean designs against the actual coastline and shallow banks.
            if chapter == 4 && slot == 1 {
                site.floor = 10;
            } else {
                site = choose(
                    &mut world,
                    dungeon,
                    extent,
                    center,
                    &used,
                    chapters[chapter].arena,
                    chapters[chapter].hub,
                );
                used[slot] = site.zone;
                chapters[chapter].dungeons[slot].zone = site.zone;
            }
            site
        })
    });
    Atlas {
        chapters,
        foundations,
        towns,
    }
}

fn squared([x, y]: [i32; 2]) -> i32 {
    x * x + y * y
}

/// Preserve three separate sectors of the biome, with the inn inside their triangle.
fn spaced(candidate: [i32; 2], slot: usize, used: &[[i32; 2]; 3], center: [i32; 2]) -> bool {
    let mut p = *used;
    p[slot] = candidate;
    let p = p.map(|[x, y]| [x * 256 + 128 - center[0], y * 256 + 128 - center[1]]);
    let mut signs = [0; 3];
    for i in 0..3 {
        let [x, y] = p[i];
        let [u, v] = p[(i + 1) % 3];
        if squared([x - u, y - v]) < 2900 * 2900 {
            return false;
        }
        signs[i] = x * v - y * u;
    }
    signs.iter().all(|x| x.signum() == signs[0].signum())
        && signs.iter().sum::<i32>().abs() >= 10_000_000
}

pub(super) fn ground(world: &World, x: i32, y: i32) -> f32 {
    let base = world.base_height(x, y);
    let mountain = world.mountain_factor(x, y);
    // Same macroscopic relief as the voxel terrain pass. Its remaining fine-scale
    // ridge term is small on the low-mountain terrain favoured by this survey.
    let relief = cw_math::value_noise_2d(x as f64 * 0.01 + 34432.0, y as f64 * 0.01 + 8992.0);
    base + ((relief as f64 + 1.5) * 60.0) as f32 * mountain + 5.0 * mountain
}

/// The Alpha explicitly marks canyons as cell kind 6. Its warped footprint
/// can reach 256 blocks beyond the cell radius in either direction. Exclude the
/// full build and apron from that range, including across a cell boundary.
pub(super) fn overlaps_canyon(world: &World, x: i32, y: i32, [w, h]: [i32; 2]) -> bool {
    let wx = w + SHOULDER;
    let wy = h + SHOULDER;
    for dx in [-wx, wx] {
        for dy in [-wy, wy] {
            if let Some(cell) = world.cell_at_block(x + dx, y + dy)
                && cell.kind == 6
            {
                let a = (((cell.x >> 16) as i32 - x).abs() - wx - 256).max(0);
                let b = (((cell.y >> 16) as i32 - y).abs() - wy - 256).max(0);
                if (a * a + b * b) as f32 <= cell.radius * cell.radius {
                    return true;
                }
            }
        }
    }
    false
}

/// Inhabited districts, open working landscapes and hillside trails can follow
/// the land. Ships, fitted stone hall complexes and pyramids need level courses.
fn open_landscape(d: Dungeon) -> bool {
    let site = d.chapter * 3 + d.slot;
    crate::campaign_dungeon::village(d.chapter, d.slot, d.variant)
        || matches!(
            (site, d.variant),
            (1 | 9, _) | (4 | 11, 1) | (15 | 16, 2) | (6 | 15 | 16, 3)
        )
}

fn native_grades(world: &World, zone: [i32; 2], shore: bool) -> [i16; 81] {
    let [cx, cy] = zone.map(|v| v * 256 + 128);
    let mut samples = std::array::from_fn(|i| {
        let x = cx + (i as i32 % 9 - 4) * 32;
        let y = cy + (i as i32 / 9 - 4) * 32;
        // In a fishing village the bottom landing is a pier above mean tide.
        (ground(world, x, y).round() as i16).max(if shore { 1 } else { i16::MIN })
    });
    // A high point may be a tiny rock outcrop. Limit its contribution to the
    // grade of a street (one rise per four blocks), leaving that outcrop among
    // the undisturbed verges. Two raster sweeps compute the neighbour envelope.
    for i in 0..81 {
        if i % 9 > 0 {
            samples[i] = samples[i].min(samples[i - 1] + 8);
        }
        if i >= 9 {
            samples[i] = samples[i].min(samples[i - 9] + 8);
        }
    }
    for i in (0..81).rev() {
        if i % 9 < 8 {
            samples[i] = samples[i].min(samples[i + 1] + 8);
        }
        if i < 72 {
            samples[i] = samples[i].min(samples[i + 9] + 8);
        }
    }
    samples
}

fn choose(
    world: &mut World,
    dungeon: Dungeon,
    extent: [i32; 2],
    center: [i32; 2],
    used: &[[i32; 2]; 3],
    arena: [i32; 2],
    hub: [i32; 2],
) -> Foundation {
    let [ax, ay] = dungeon.zone;
    let biome = region(world.seeds.seed(), dungeon.chapter);
    let mut coarse = Vec::new();
    let [w, h] = extent;
    let follows = open_landscape(dungeon);
    for radius in [5i32, 10, 24] {
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                let [zx, zy] = [ax + dx, ay + dy];
                let [x, y] = [zx * 256 + 128, zy * 256 + 128];
                let apart = if radius < 24 {
                    spaced([zx, zy], dungeon.slot, used, center)
                } else {
                    // On a very constrained coast, relax the ideal triangle before
                    // ever considering a reserved canyon, town, or boss clearing.
                    used.iter().enumerate().all(|(slot, [a, b])| {
                        slot == dungeon.slot || squared([zx - a, zy - b]) >= 9 * 9
                    })
                };
                if squared([x - arena[0], y - arena[1]]) < 512 * 512
                    || squared([x - hub[0], y - hub[1]]) < 1150 * 1150
                    || !apart
                {
                    continue;
                }
                world.create_region(zx >> 6, zy >> 6);
                let r = world.region(zx >> 6, zy >> 6).unwrap();
                if r.zones[((zx & 63) * 64 + (zy & 63)) as usize].kind != 0 {
                    continue;
                }
                if let Some(cell) = world.cell_at_block(x, y)
                    && cell.kind != 0
                    && (cell.x >> 24, cell.y >> 24) == (zx as i64, zy as i64)
                {
                    continue;
                }
                if super::biome_region_at(x, y) != biome {
                    continue;
                }
                for a in [-w - SHOULDER, w + SHOULDER] {
                    for b in [-h - SHOULDER, h + SHOULDER] {
                        world.create_region((x + a) >> 14, (y + b) >> 14);
                    }
                }
                if overlaps_canyon(world, x, y, extent) {
                    continue;
                }
                let corners = [[-w, -h], [w, -h], [-w, h], [w, h]];
                if ![[-127, -127], [127, -127], [-127, 127], [127, 127]]
                    .iter()
                    .all(|[a, b]| {
                        world.nearest_climate_region(x + a, y + b) == (biome[0], biome[1])
                    })
                {
                    continue;
                }
                let mut low = ground(world, x, y);
                let mut high = low;
                for [a, b] in corners {
                    let height = ground(world, x + a, y + b);
                    low = low.min(height);
                    high = high.max(height);
                }
                let mut beside_landmark = false;
                for nx in -1i32..=1 {
                    for ny in -1i32..=1 {
                        if (nx * 256).abs() > w + SHOULDER + 128
                            || (ny * 256).abs() > h + SHOULDER + 128
                        {
                            continue;
                        }
                        let [px, py] = [zx + nx, zy + ny];
                        world.create_region(px >> 6, py >> 6);
                        let r = world.region(px >> 6, py >> 6).unwrap();
                        beside_landmark |= r.zones[((px & 63) * 64 + (py & 63)) as usize].kind != 0;
                    }
                }
                let elevation = if dungeon.chapter == 4 {
                    // Prefer the intertidal band; allow shallow water when the
                    // entire sector is ocean, without picking a mountainous island.
                    high.abs() * 0.65 + (high - 12.0).max(0.0) + (-20.0 - low).max(0.0)
                } else {
                    (5.0 - low).max(0.0) * 20.0
                };
                let relief = if follows {
                    // Small settlements can use a hillside. Save the exceptionally
                    // flat patches for the monuments which actually need one.
                    (high - low - 16.0).abs()
                } else {
                    high - low
                };
                let score = relief + elevation + (dx * dx + dy * dy) as f32 * 0.08;
                coarse.push((score + if beside_landmark { 240.0 } else { 0.0 }, [zx, zy]));
            }
        }
        if !coarse.is_empty() {
            break;
        }
    }
    coarse.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = None;
    let shortlist = if follows || (dungeon.chapter == 0 && dungeon.slot < 2) || dungeon.chapter == 4
    {
        28
    } else {
        10
    };
    for &(coarse_score, zone) in coarse.iter().take(shortlist) {
        let [x, y] = zone.map(|v| v * 256 + 128);
        let mut heights = [0.0; 25];
        let mut lake_samples = 0;
        for (i, z) in heights.iter_mut().enumerate() {
            let px = x + (i as i32 % 5 - 2) * w / 2;
            let py = y + (i as i32 / 5 - 2) * h / 2;
            *z = ground(world, px, py);
            if world.cell_at_block(px, py).is_some_and(|c| {
                c.kind == 4 && c.norm_distance(i64::from(px) << 16, i64::from(py) << 16) < 0.28
            }) {
                lake_samples += 1;
            }
        }
        let steepest = (0..25)
            .map(|i: usize| {
                let dx = if i % 5 > 0 {
                    (heights[i] - heights[i - 1]).abs()
                } else {
                    0.0
                };
                let dy = if i >= 5 {
                    (heights[i] - heights[i - 5]).abs()
                } else {
                    0.0
                };
                dx.max(dy)
            })
            .fold(0.0, f32::max);
        heights.sort_by(f32::total_cmp);
        let downslope = [[-200, 0], [200, 0], [0, -200], [0, 200]]
            .map(|[dx, dy]| ground(world, x + dx, y + dy));
        let hill = (ground(world, x, y) - downslope.iter().sum::<f32>() * 0.25).clamp(-24.0, 24.0);
        let trees = [[-w, 0], [w, 0], [0, -h], [0, h]]
            .map(|[dx, dy]| world.tree_density(x + dx, y + dy))
            .iter()
            .sum::<f32>()
            / 4.0;
        let ecology = match (dungeon.chapter, dungeon.slot, dungeon.variant) {
            // Lookouts command the surrounding approaches. Retain a gently
            // sloped crown even when a nearby crag is technically higher.
            (0, 0, _) | (5, 0, 0) => (5.0 - hill).max(0.0) * 3.0 - hill * 0.7,
            (0, 1, _) | (3, 0, _) => (0.45 - trees).max(0.0) * 80.0 - trees * 14.0,
            // Oasis courtyards and the volcanic harbour favour low terraces.
            (1, 0, _) | (5, 0, 1) => 0.4 * hill,
            // Holds, quarries and mines work well on shoulders above a valley.
            (2, 0, _) | (1, 1, _) | (5, 1, _) => -0.14 * hill,
            _ => 0.0,
        };
        let elevation = if dungeon.chapter == 4 {
            // A lighthouse or tide court needs a low island shelf with water
            // immediately beyond it. The harbour itself can sit a little higher.
            let shelf = (heights[23] - 3.0).abs() * 0.65;
            let sea = downslope.iter().copied().fold(f32::INFINITY, f32::min);
            let dry_bank = if follows {
                (5.0 - heights[17]).max(0.0) * 4.0
            } else {
                0.0
            };
            shelf + sea.max(0.0) * 3.0 + (-16.0 - heights[0]).max(0.0) * 0.7 + dry_bank
        } else {
            (5.0 - heights[0]).max(0.0) * 20.0
        };
        let range = heights[24] - heights[0];
        let terrain = if follows {
            (range - 18.0).abs() + (steepest - 12.0).max(0.0) * 6.0
        } else {
            range
        };
        let score = terrain + elevation + coarse_score * 0.2 + ecology + lake_samples as f32 * 12.0;
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((
                score,
                Foundation {
                    zone,
                    grades: None,
                    half_size: extent,
                    // The Alpha layers stone and soil above its height field. Set
                    // construction near the upper shoulder of the patch, keeping
                    // an uphill wall from disappearing into a cut.
                    floor: ((heights[23] + 4.0).max(heights[24] - 2.0).round() as i32).max(2),
                },
            ));
        }
    }
    // The last search includes the entire compact biome, retaining only hard
    // exclusions and separation from its other two landmarks.
    let mut plan = best
        .expect("quest biome has unreserved terrain outside its canyons")
        .1;
    if follows {
        let samples = native_grades(world, plan.zone, dungeon.chapter == 4);
        plan.floor = i32::from(samples[4 * 9 + 4]);
        plan.grades = Some(samples);
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{generate::Stage, zone::Zone};

    fn ground_surface(z: &Zone, x: i32, y: i32) -> i32 {
        let c = z.column(x, y);
        c.height
            + c.blocks
                .iter()
                .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8))
                .map_or(-1, |i| i as i32)
    }

    #[test]
    fn grades_follow_native_relief_and_canyons_remain_unbuilt() {
        let mut border_crossings = 0;
        for seed in [26879, 1, 4, -9173, 17, 92] {
            let mut world = World::new(seed);
            for chapter in super::super::chapters(seed) {
                for site in chapter.dungeons {
                    let [zx, zy] = site.zone;
                    let [cx, cy] = site.center();
                    let f = foundation(seed, zx, zy).unwrap();
                    let [w, h] = f.half_size;
                    for a in [-w - SHOULDER, w + SHOULDER] {
                        for b in [-h - SHOULDER, h + SHOULDER] {
                            world.create_region((cx + a) >> 14, (cy + b) >> 14);
                        }
                    }
                    if (site.chapter, site.slot) != (4, 1) {
                        assert!(
                            !overlaps_canyon(&world, cx, cy, f.half_size),
                            "built in canyon on {seed} at {site:?}"
                        );
                    }
                    for a in -1i32..=1 {
                        for b in -1i32..=1 {
                            if (a * 256).abs() > w + SHOULDER + 128
                                || (b * 256).abs() > h + SHOULDER + 128
                            {
                                continue;
                            }
                            assert_eq!(foundation(seed, zx + a, zy + b).unwrap().zone, site.zone);
                            if super::super::biome_region_at(cx + a * 256, cy + b * 256)
                                != super::super::biome_region_at(cx, cy)
                            {
                                border_crossings += 1;
                            }
                        }
                    }
                    if !f.follows_terrain() {
                        continue;
                    }
                    let mut offsets = Vec::new();
                    let mut err = Vec::new();
                    for x in (-w..=w).step_by(8) {
                        for y in (-h..=h).step_by(8) {
                            let target = f.floor_at(x, y);
                            let base = ground(&world, cx + x, cy + y);
                            if site.chapter != 4 || base >= 1.0 {
                                err.push((target as f32 - base).abs());
                            }
                            offsets.push(target);
                            assert!((f.floor_at(x + 1, y) - target).abs() <= 1);
                            assert!((f.floor_at(x, y + 1) - target).abs() <= 1);
                        }
                    }
                    offsets.sort_unstable();
                    err.sort_by(f32::total_cmp);
                    let rise = offsets.last().unwrap() - offsets[0];
                    eprintln!(
                        "open seed {seed} site {}v{}: surface range {rise}; median native difference {:?}",
                        site.chapter * 3 + site.slot,
                        site.variant,
                        err.get(err.len() / 2)
                    );
                    assert!(rise >= 2, "single flat pad at {site:?} on seed {seed}");
                    if !err.is_empty() {
                        assert!(
                            err[err.len() / 2] < 8.0,
                            "landscape disconnected from native relief {site:?}"
                        );
                    }
                }
            }
        }
        assert!(
            border_crossings > 0,
            "coverage must include a cross-biome apron"
        );
    }

    #[test]
    fn grassland_watches_overlook_their_approaches_and_stockades_are_wooded() {
        for seed in [26879, 1, 4, -9173, 17, 92] {
            let chapter = super::super::chapters(seed)[0];
            let watch = chapter.dungeons[0];
            let fort = chapter.dungeons[1];
            let mut world = World::new(seed);
            for d in [watch, fort] {
                world.create_region(d.zone[0] >> 6, d.zone[1] >> 6);
            }
            let [x, y] = watch.center();
            let surroundings = [[-200, 0], [200, 0], [0, -200], [0, 200]]
                .map(|[a, b]| ground(&world, x + a, y + b));
            assert!(
                ground(&world, x, y) > surroundings.iter().sum::<f32>() / 4.0,
                "watch stands in a valley for seed {seed}"
            );
            let [x, y] = fort.center();
            let [w, h] = footprint(0, 1, fort.variant);
            let density =
                [[-w, 0], [w, 0], [0, -h], [0, h]].map(|[a, b]| world.tree_density(x + a, y + b));
            assert!(
                density.iter().sum::<f32>() / 4.0 > 0.18,
                "stockade lies in open grass for seed {seed}"
            );
        }
    }

    #[test]
    #[ignore = "builds forests, quarries, villages, sulfur works and market streets from their native terrain"]
    fn open_dungeon_actual_plots_follow_different_elevations_and_keep_their_verges() {
        use crate::campaign_dungeon::{encounter_floor_offset, room_count};
        for (seed, chapter, slot) in [
            (26879, 0, 1),
            (26879, 1, 0),
            (26879, 3, 0),
            (26879, 5, 1),
            (1, 1, 1),
            (-9173, 3, 2),
        ] {
            let mut world = World::new(seed);
            let d = super::super::chapters(seed)[chapter].dungeons[slot];
            let [zx, zy] = d.zone;
            let f = foundation(seed, zx, zy).unwrap();
            assert!(f.follows_terrain());
            let [cx, cy] = d.center();
            let [w, h] = f.half_size;
            let mut land = Vec::new();
            let mut verge = Vec::new();
            world.generate_zone_stages(zx, zy, &mut |stage, z| {
                if stage != Stage::Decor2 {
                    return;
                }
                for dx in (-w..=w).step_by(4) {
                    for dy in (-h..=h).step_by(4) {
                        land.push((dx, dy, ground_surface(z, cx + dx, cy + dy)));
                    }
                }
                for k in (-w..=w).step_by(4) {
                    if k.abs() < 12 {
                        continue;
                    }
                    for dy in [-h - 2, h + 2] {
                        verge.push(([k, dy], ground_surface(z, cx + k, cy + dy)));
                    }
                }
                for k in (-h..=h).step_by(4) {
                    for dx in [-w - 2, w + 2] {
                        verge.push(([dx, k], ground_surface(z, cx + dx, cy + k)));
                    }
                }
            });
            let z = world.zone(zx, zy).unwrap();
            let geom = z.campaign_site.as_ref().unwrap();
            let mut per_room = Vec::new();
            for room in 0..room_count(chapter, slot) {
                let ([_, _, rz], _) = geom.room_bounds(room).unwrap();
                let local = encounter_floor_offset(chapter, slot, d.variant, room);
                per_room.push(rz - local);
            }
            per_room.sort_unstable();
            let relief = per_room.last().unwrap() - per_room[0];
            let unchanged = land
                .iter()
                .filter(|(x, y, original)| ground_surface(z, cx + x, cy + y) == *original)
                .count();
            let undisturbed = verge
                .iter()
                .filter(|([x, y], original)| {
                    (ground_surface(z, cx + x, cy + y) - original).abs() <= 1
                })
                .count();
            eprintln!(
                "open built {seed}/{chapter}/{slot}: station relief {relief}, native columns {unchanged}/{}, native verge {undisturbed}/{}",
                land.len(),
                verge.len()
            );
            assert!(relief >= 2, "stations share one flat platform at {d:?}");
            assert!(
                unchanged * 100 >= land.len() * 5,
                "no ungraded native land between rooms"
            );
            assert!(
                undisturbed * 100 >= verge.len() * 95,
                "landscape does not meet its natural verge"
            );
        }
    }

    #[test]
    #[ignore = "surveys both coastal dungeons, their neighbouring shore zones, and the deepwater anchorage"]
    fn coastal_landmarks_follow_the_waterline_without_excavating_cliffs() {
        for seed in [26879, 1, 4, -9173, 17, 92] {
            let chapter = super::super::chapters(seed)[4];
            for slot in [0, 2] {
                let site = chapter.dungeons[slot];
                let [zx, zy] = site.zone;
                let [cx, cy] = site.center();
                let f = foundation(seed, zx, zy).unwrap();
                let [w, h] = f.half_size;
                let mut world = World::new(seed);
                let mut native = Vec::new();
                let mut native_rim = std::collections::HashMap::new();
                world.generate_zone_stages(zx, zy, &mut |stage, z| {
                    if stage == Stage::Decor2 {
                        for dx in (-w..=w).step_by(4) {
                            for dy in (-h..=h).step_by(4) {
                                native
                                    .push(ground_surface(z, cx + dx, cy + dy) - f.floor_at(dx, dy));
                            }
                        }
                        for dx in (-w..=w).step_by(5) {
                            for dy in [-h - 2, h + 2] {
                                native_rim.insert([dx, dy], ground_surface(z, cx + dx, cy + dy));
                            }
                        }
                        for dy in (-h..=h).step_by(5) {
                            for dx in [-w - 2, w + 2] {
                                native_rim.insert([dx, dy], ground_surface(z, cx + dx, cy + dy));
                            }
                        }
                    }
                });
                native.sort_unstable();
                let p95 = native[native.len() * 95 / 100];
                let terrain = world.zone(zx, zy).unwrap();
                let [x, y] = site.entrance();
                let arrival = ground_surface(terrain, x, y);
                let mut rim: Vec<_> = native_rim
                    .into_iter()
                    .map(|([dx, dy], original)| {
                        let expected = if f.follows_terrain() {
                            original
                        } else {
                            f.floor
                        };
                        (ground_surface(terrain, cx + dx, cy + dy) - expected).abs()
                    })
                    .collect();
                rim.sort_unstable();
                let rim95 = rim[rim.len() * 95 / 100];
                eprintln!(
                    "coast seed {seed} slot {slot}: {} {}, datum {}, native earthwork p95 {p95}, approach {arrival}, rim p95 {rim95}",
                    zx, zy, f.floor
                );
                assert!(p95 <= 8, "coastal landmark cuts into high native ground");
                assert!(rim95.abs() <= 3, "coastal landmark ends at a cliff");
                assert!(
                    (arrival - f.floor_at(x - cx, y - cy)).abs() <= 2,
                    "landing is separated from its entrance"
                );
                // At least one approach must reach real open sea beyond the
                // masonry using the generated water voxels, even on a raised reef.
                let mut water = false;
                for [a, b] in [[-1, 0], [1, 0], [0, -1], [0, 1]] {
                    world.generate_zone(zx + a, zy + b);
                    let z = world.zone(zx + a, zy + b).unwrap();
                    for d in (160..=340).step_by(8) {
                        for q in (-80..=80).step_by(16) {
                            let [x, y] = [cx + a * d + b * q, cy + b * d + a * q];
                            if z.block(x, y, 0)[3] & 31 == 2 && z.block(x, y, 1)[3] & 31 == 0 {
                                water = true;
                            }
                        }
                    }
                    if water {
                        break;
                    }
                }
                assert!(water, "inland coastal landmark on seed {seed}, slot {slot}");
            }
        }
    }

    #[test]
    #[ignore = "generates the surveyed tower zones and their original terrain on several seeds"]
    fn watchtowers_have_walkable_hillside_approaches_without_mountain_excavations() {
        for seed in [26879, 1, 4, -9173, 17, 92] {
            let dungeon = super::super::chapters(seed)[0].dungeons[0];
            let [zx, zy] = dungeon.zone;
            let [cx, cy] = dungeon.center();
            let plan = foundation(seed, zx, zy).unwrap();
            let [w, h] = plan.half_size;
            let mut world = World::new(seed);
            let mut heights = Vec::new();
            world.generate_zone_stages(zx, zy, &mut |stage, z| {
                if stage == Stage::Decor2 {
                    for dx in (-w..=w).step_by(3) {
                        for dy in (-h..=h).step_by(3) {
                            heights.push(ground_surface(z, cx + dx, cy + dy));
                        }
                    }
                }
            });
            heights.sort_unstable();
            let (lowest, highest) = (heights[0], *heights.last().unwrap());
            let p95 = heights[heights.len() * 95 / 100];
            let pin = dungeon.entrance();
            let z = world.zone(zx, zy).unwrap();
            let entrance = ground_surface(z, pin[0], pin[1]);
            eprintln!(
                "seed {seed}: location {zx},{zy}, ground {lowest}..{highest}, p95 {p95}, foundation {}, approach {entrance}",
                plan.floor
            );
            assert!(
                p95 - plan.floor <= 8,
                "tower enters mountainside on seed {seed}"
            );
            assert!(
                (entrance - plan.floor).abs() <= 2,
                "inaccessible tower entrance on seed {seed}"
            );
        }
    }
}
