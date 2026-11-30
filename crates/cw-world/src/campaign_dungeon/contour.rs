//! Fit the authored buildings and their connecting streets to the surveyed terrain.
//! A house foundation, patrol ground or bridge deck must remain level while the
//! ground in between follows the hillside.
use super::{Builder, terrain_surface};
use crate::zone::{Column, SpawnAi, Zone};

#[derive(Clone, Copy)]
pub(super) struct Lot {
    center: [i32; 2],
    radii: [i32; 2],
    water: bool,
}

impl Lot {
    fn distance(self, other: Self) -> i32 {
        (0..2)
            .map(|i| {
                ((self.center[i] - other.center[i]).abs() - self.radii[i] - other.radii[i]).max(0)
            })
            .max()
            .unwrap()
    }

    fn to_point(self, x: i32, y: i32) -> i32 {
        ((x - self.center[0]).abs() - self.radii[0])
            .max((y - self.center[1]).abs() - self.radii[1])
            .max(0)
    }
}

impl Builder<'_> {
    pub(super) fn level_lot(&mut self, center: [i32; 2], radii: [i32; 2]) {
        self.lots.push(Lot {
            center,
            radii,
            water: false,
        });
    }

    /// Multiple rectangles may describe a single bending bank or an irregular bay.
    /// Their water surfaces share one elevation even when separated by a bridge.
    pub(super) fn level_water(&mut self, center: [i32; 2], radii: [i32; 2]) {
        self.lots.push(Lot {
            center,
            radii,
            water: true,
        });
    }

    pub(super) fn drape(
        &mut self,
        native: Vec<Column>,
        survey: impl Fn(i32, i32) -> i32,
        extent: [i32; 2],
        native_props: usize,
        native_statics: usize,
        stations: &mut [[i32; 3]],
    ) -> usize {
        let heights = lot_heights(&self.lots, &survey);
        let mut shifts = vec![0i32; 256 * 256];
        let mut ground_shifts = vec![0i32; 256 * 256];
        let marks = self.marked.as_ref().unwrap();
        for (i, (col, original)) in self.zone.columns.iter_mut().zip(native).enumerate() {
            let x = (i % 256) as i32 - 128;
            let y = (i / 256) as i32 - 128;
            let raw = survey(x, y);
            let mut low = i32::MIN;
            let mut high = i32::MAX;
            for (&lot, &z) in self.lots.iter().zip(&heights) {
                let d = (lot.to_point(x, y) + 1) / 2;
                low = low.max(z - d);
                high = high.min(z + d);
            }
            let lift = raw.clamp(low, high.max(low));
            shifts[i] = lift;
            let applied = if marks[i / 64] & (1 << (i % 64)) != 0 {
                lift
            } else {
                *col = original;
                // Only ease the edge of an adjoining plot. Elsewhere the original
                // column, including native soil, plants and microrelief, stays intact.
                let margin = (extent[0] - x.abs()).min(extent[1] - y.abs()).max(0) / 2;
                (lift - raw).clamp(-margin, margin)
            };
            ground_shifts[i] = applied;
            col.height += applied;
            col.f14 += applied;
        }
        let at = |x, y| shifts[((x + 128) + 256 * (y + 128)) as usize];
        for p in stations {
            p[2] += at(p[0], p[1]);
        }
        let lift = |x: i64, y: i64| {
            i64::from(at((x >> 16) as i32 - self.x, (y >> 16) as i32 - self.y)) << 16
        };
        for p in &mut self.zone.props[native_props..] {
            p.z += lift(p.x, p.y);
        }
        for p in &mut self.zone.statics[native_statics..] {
            p.z += lift(p.x, p.y);
        }
        fit_native(
            self.zone,
            marks,
            &ground_shifts,
            native_props,
            native_statics,
        )
    }

    /// Join the signposted map entrance to the first authored street, with a
    /// short landing where the native approach crosses a shore or low bank.
    pub(super) fn stitch_approach(&mut self, inner: i32, street: i32, half_width: i32) {
        let outer = -126;
        let land = terrain_surface(self.zone, self.x, self.y + outer).max(0);
        for y in outer..=inner {
            let z = land
                + ((street - land) as f32 * (y - outer) as f32 / (inner - outer) as f32).round()
                    as i32;
            for x in -half_width..=half_width {
                self.grade(x, y, z, self.t.trim);
            }
        }
    }
}

/// Preserve the native spawn and static slots used by saves and AI. Shift residents
/// and their world-space schedules off construction, keeping every new home inside
/// its original zone. Return the surviving native prop prefix for a later build pass.
pub(super) fn fit_native(
    zone: &mut Zone,
    marks: &[u64],
    ground_shifts: &[i32],
    native_props: usize,
    native_statics: usize,
) -> usize {
    let clear = |x: i32, y: i32| {
        ((y - 2).max(0)..=(y + 2).min(255)).all(|yy| {
            ((x - 2).max(0)..=(x + 2).min(255)).all(|xx| {
                let i = (xx + 256 * yy) as usize;
                marks[i / 64] & (1 << (i % 64)) == 0
            })
        })
    };
    let lift =
        |x: i32, y: i32| i64::from(*ground_shifts.get((x + 256 * y) as usize).unwrap_or(&0)) << 16;
    let home = [zone.x, zone.y];
    let columns = &zone.columns;
    let relocate = |x: &mut i64, y: &mut i64, z: &mut i64| {
        // A native wanderer can have a route extending into a separate zone.
        if [(*x >> 24) as i32, (*y >> 24) as i32] != home {
            return;
        }
        let (xx, yy) = ((*x >> 16) as i32 & 255, (*y >> 16) as i32 & 255);
        if clear(xx, yy) {
            *z += lift(xx, yy);
            return;
        }
        for r in (3..255).step_by(3) {
            for (dx, dy) in [
                (0, -r),
                (-r, 0),
                (r, 0),
                (0, r),
                (-r, -r),
                (r, r),
                (-r, r),
                (r, -r),
            ] {
                let (px, py) = (xx + dx, yy + dy);
                if !(2..254).contains(&px) || !(2..254).contains(&py) || !clear(px, py) {
                    continue;
                }
                let c = &columns[(px + 256 * py) as usize];
                let top = c
                    .blocks
                    .iter()
                    .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8))
                    .map_or(c.height - 1, |i| c.height + i as i32);
                *x += i64::from(dx) << 16;
                *y += i64::from(dy) << 16;
                *z = i64::from(top.max(0) + 1) << 16;
                return;
            }
        }
    };
    for s in &mut zone.statics[..native_statics] {
        relocate(&mut s.x, &mut s.y, &mut s.z);
    }
    for s in &mut zone.spawns {
        if super::actor_site(s.id()).is_some() {
            continue;
        }
        relocate(&mut s.x, &mut s.y, &mut s.z);
        match s.ai.as_mut() {
            Some(
                SpawnAi::Sentry { path }
                | SpawnAi::Patrol { path }
                | SpawnAi::DungeonFollower { path, .. }
                | SpawnAi::Camp { path }
                | SpawnAi::GroupLeader { path }
                | SpawnAi::Wanderer { path }
                | SpawnAi::WandererFollower { path, .. },
            ) => {
                for [x, y, z] in path {
                    relocate(x, y, z);
                }
            }
            Some(SpawnAi::Villager { schedule }) => {
                for stop in schedule {
                    let [x, y, z] = &mut stop.pos;
                    relocate(x, y, z);
                }
            }
            _ => {}
        }
    }
    for item in &mut zone.items {
        relocate(&mut item.x, &mut item.y, &mut item.z);
    }
    let generated = zone.props.len() - native_props;
    let mut index = 0;
    zone.props.retain_mut(|p| {
        index += 1;
        if index > native_props {
            return true;
        }
        let (x, y) = ((p.x >> 16) as i32 & 255, (p.y >> 16) as i32 & 255);
        p.z += lift(x, y);
        clear(x, y)
    });
    zone.props.len() - generated
}

/// Distance available for a grade between foundations. A chain of touching houses
/// shares a level, and water plots agree exactly. Differences can be made up by a
/// walking slope of at most one block every two blocks between plots.
fn lot_heights(lots: &[Lot], survey: &impl Fn(i32, i32) -> i32) -> Vec<i32> {
    // Multi-source shortest paths give the tightest bound from any rigid plot.
    // Fitting all heights needs just three passes over the complete lot graph.
    let envelope = |mut value: Vec<i32>| {
        let mut done = vec![false; lots.len()];
        for _ in lots {
            let Some(i) = (0..lots.len())
                .filter(|&i| !done[i] && value[i] != i32::MAX)
                .min_by_key(|&i| value[i])
            else {
                break;
            };
            done[i] = true;
            for (j, plot) in lots.iter().enumerate() {
                let rise = (lots[i].distance(*plot) + 1) / 2;
                value[j] = value[j].min(value[i] + rise);
            }
        }
        value
    };
    let water = envelope(
        lots.iter()
            .map(|l| if l.water { 0 } else { i32::MAX })
            .collect(),
    );
    let desired: Vec<_> = lots
        .iter()
        .zip(water)
        .map(|(l, bound)| survey(l.center[0], l.center[1]).clamp(-bound, bound))
        .collect();
    let lower = envelope(desired.iter().map(|v| -v).collect());
    envelope(desired)
        .into_iter()
        .zip(lower)
        .map(|(hi, minus_low)| (hi - minus_low).div_euclid(2))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_across_a_seam_moves_only_native_residents_within_their_home_zone() {
        use crate::zone::{Prop, Spawn, Static};
        let mut zone = Zone::new(4, 5);
        let [x, y, z] = [(4 << 24) + 32768, (5 << 24) + (128 << 16) + 32768, 9 << 16];
        let guard = super::super::guard_id(1, 0, 0, 0);
        let road = Spawn {
            x,
            y,
            z,
            ai: Some(SpawnAi::Camp {
                path: vec![[x, y, z]],
            }),
            ..Spawn::NEW
        };
        zone.spawns = vec![
            road.clone(),
            Spawn {
                f38: [0, u32::MAX, 0, 0, guard as u32, (guard >> 32) as u32],
                ..road
            },
        ];
        let lamp = Static {
            x,
            y,
            z,
            ..Static::NEW
        };
        zone.statics = vec![lamp.clone(), lamp.clone()];
        let prop = Prop {
            x,
            y,
            z,
            ..Prop::NEW
        };
        zone.props = vec![prop.clone(), prop.clone()];
        let mut marks = vec![0; 1024];
        marks[128 * 256 / 64] = 1;
        assert_eq!(fit_native(&mut zone, &marks, &[], 1, 1), 0);
        let spawn = &zone.spawns[0];
        let moved = [spawn.x, spawn.y, spawn.z];
        assert_ne!(moved, [x, y, z]);
        assert_eq!(spawn.ai.as_ref().unwrap().walk_path().unwrap(), &[moved]);
        assert!(zone.contains((spawn.x >> 16) as i32, (spawn.y >> 16) as i32));
        assert_eq!(zone.spawns[1].id(), guard);
        assert_eq!(
            [zone.spawns[1].x, zone.spawns[1].y, zone.spawns[1].z],
            [x, y, z]
        );
        assert_eq!(
            [zone.statics[0].x, zone.statics[0].y, zone.statics[0].z],
            moved
        );
        assert_eq!(zone.statics[1], lamp);
        assert_eq!(zone.props, vec![prop]);
    }

    #[test]
    fn separate_houses_follow_the_hill_and_connected_water_stays_level() {
        let lot = |x, radius, water| Lot {
            center: [x, 0],
            radii: [radius, 4],
            water,
        };
        let plots = [
            lot(-75, 6, false),
            lot(-25, 5, false),
            lot(24, 6, true),
            lot(34, 8, true),
            lot(70, 5, false),
        ];
        let z = lot_heights(&plots, &|x, _| x / 4);
        assert!(z[0] + 6 < z[1]);
        assert_eq!(&z[2..4], &[0, 0]);
        assert!(z[4] >= 8);
    }

    #[test]
    fn overlapping_foundations_agree_even_when_their_centers_are_far_apart() {
        let plots: Vec<_> = (0..5)
            .map(|i| Lot {
                center: [i * 8, 0],
                radii: [4, 3],
                water: false,
            })
            .collect();
        let z = lot_heights(&plots, &|x, _| x / 4);
        assert!(z.windows(2).all(|w| w[0] == w[1]));
    }
}
