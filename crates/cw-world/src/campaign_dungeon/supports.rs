//! Rooms and galleries are cut into the earlier towers, bridges and waterfront.
//! Resolve the upper pieces left by those cuts against the finished walking surfaces.
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
};

use super::{THEMES, footprint};
use crate::campaign::Dungeon;
use crate::{
    surface::Finish,
    zone::{AIR_BLOCK, Zone},
};

#[derive(Clone, Copy)]
struct Run {
    x: i32,
    y: i32,
    lo: i32,
    hi: i32,
    root: usize,
}
fn root(runs: &mut [Run], mut i: usize) -> usize {
    while i != runs[i].root {
        let p = runs[runs[i].root].root;
        runs[i].root = p;
        i = p;
    }
    i
}

fn link(runs: &mut [Run], mut a: std::ops::Range<usize>, mut b: std::ops::Range<usize>) {
    // Stepped roof courses, diagonal stays and tree limbs touch along voxel edges.
    while !a.is_empty() && !b.is_empty() {
        let (r, s) = (runs[a.start], runs[b.start]);
        if r.lo <= s.hi.saturating_add(1) && s.lo <= r.hi.saturating_add(1) {
            let (i, j) = (root(runs, a.start), root(runs, b.start));
            runs[i.max(j)].root = i.min(j);
        }
        if r.hi <= s.hi {
            a.start += 1;
        }
        if s.hi <= r.hi {
            b.start += 1;
        }
    }
}

fn islands(zone: &Zone, d: Dungeon) -> Vec<Vec<Run>> {
    let [w, h] = footprint(d.chapter, d.slot, d.variant).map(|v| v + 6);
    let [cx, cy] = d.center();
    let x0 = (cx - zone.x * 256 - w).max(0);
    let x1 = (cx - zone.x * 256 + w).min(255);
    let y0 = (cy - zone.y * 256 - h).max(0);
    let y1 = (cy - zone.y * 256 + h).min(255);
    if x0 > x1 || y0 > y1 {
        return Vec::new();
    }
    let (width, height) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
    let mut runs = vec![Run {
        x: 0,
        y: 0,
        lo: 0,
        hi: 0,
        root: 0,
    }];
    let mut ranges = Vec::<std::ops::Range<usize>>::with_capacity(width * height);
    for row in 0..height {
        for col in 0..width {
            let (x, y) = (x0 + col as i32, y0 + row as i32);
            let c = &zone.columns[(x + y * 256) as usize];
            let start = runs.len();
            runs.push(Run {
                x,
                y,
                lo: i32::MIN,
                hi: c.height - 1,
                root: 0,
            });
            let edge = col == 0 || row == 0 || col + 1 == width || row + 1 == height;
            for (k, block) in c.blocks.iter().enumerate() {
                if matches!(block[3] & 31, 0 | 2) {
                    continue;
                }
                let z = c.height + k as i32;
                let last = runs.last_mut().unwrap();
                if last.hi + 1 == z {
                    last.hi = z;
                    continue;
                }
                let floats = d.chapter == 4 && (z <= 1 || k > 0 && c.blocks[k - 1][3] & 31 == 2);
                runs.push(Run {
                    x,
                    y,
                    lo: z,
                    hi: z,
                    root: if edge || floats { 0 } else { runs.len() },
                });
            }
            let range = start..runs.len();
            let pos = ranges.len();
            if col > 0 {
                link(&mut runs, range.clone(), ranges[pos - 1].clone());
            }
            if row > 0 {
                for n in col.saturating_sub(1)..=(col + 1).min(width - 1) {
                    link(
                        &mut runs,
                        range.clone(),
                        ranges[(row - 1) * width + n].clone(),
                    );
                }
            }
            ranges.push(range);
        }
    }
    let mut loose = BTreeMap::<usize, Vec<Run>>::new();
    for i in 1..runs.len() {
        let group = root(&mut runs, i);
        if group != 0 {
            loose.entry(group).or_default().push(runs[i]);
        }
    }
    loose.into_values().collect()
}

// Preserve an already detached piece of native terrain. Only a change made during
// landmark construction justifies clearing a remnant or introducing structural piers.
fn signature(zone: &Zone, part: &[Run]) -> u64 {
    let mut h = DefaultHasher::new();
    for r in part {
        (r.x, r.y, r.lo, r.hi).hash(&mut h);
        let c = &zone.columns[(r.x + r.y * 256) as usize];
        c.blocks[(r.lo - c.height) as usize..=(r.hi - c.height) as usize].hash(&mut h);
    }
    h.finish()
}

pub(super) fn native_fragments(zone: &Zone, d: Dungeon) -> HashSet<u64> {
    islands(zone, d)
        .iter()
        .filter(|s| s.iter().map(|r| r.hi - r.lo + 1).sum::<i32>() >= 12)
        .map(|s| signature(zone, s))
        .collect()
}

// Only unmistakable construction materials warrant rebuilding a missing substructure.
// A detached treetop or apron of clipped grass must never become a roof on masonry piers.
fn is_architecture(zone: &Zone, part: &[Run], d: Dungeon) -> bool {
    let theme = THEMES[d.chapter * 3 + d.slot];
    let frame = [theme.wall, theme.trim, theme.accent, theme.light];
    let mut made = 0;
    let mut leaves = 0;
    for r in part {
        let c = &zone.columns[(r.x + r.y * 256) as usize];
        for &b in &c.blocks[(r.lo - c.height) as usize..=(r.hi - c.height) as usize] {
            let kind = b[3] & 31;
            if matches!(kind, 7 | 8)
                || (b[1] as i16 > b[0] as i16 + 20 && b[1] as i16 > b[2] as i16 + 20)
            {
                leaves += 1;
            }
            // Nature and earthworks use soil/rock, trunks and canopy (6–8).
            // These remain natural even if the lighting produces a roof-palette RGB.
            if matches!(kind, 6..=8) {
                continue;
            }
            // Roofs may shade alternate courses. A shade moves all three channels equally.
            let swatch = frame.iter().any(|c| {
                let diff = c[0] as i16 - b[0] as i16;
                diff.abs() <= 22
                    && diff == c[1] as i16 - b[1] as i16
                    && diff == c[2] as i16 - b[2] as i16
            });
            if matches!(kind, 13 | 24..=28)
                || swatch
                || matches!(
                    [b[0], b[1], b[2]],
                    [143, 104, 68]
                        | [147, 107, 71]
                        | [104, 70, 45]
                        | [153, 125, 70]
                        | [157, 127, 76]
                        | [54, 51, 56]
                        | [180, 127, 69]
                )
            {
                made += 1;
            }
        }
    }
    made >= 12 && made > leaves * 2
}

// Record the projection of each defender's entire swept body, including the
// return leg of a patrol loop. Every column of a proposed pier must clear it.
fn patrol_columns(zone: &Zone) -> Vec<bool> {
    let mut blocked = vec![false; 256 * 256];
    for spawn in &zone.spawns {
        if super::guard_pack(spawn.id()).is_none() && super::village_district(spawn.id()).is_none()
        {
            continue;
        }
        let home = [spawn.x, spawn.y, spawn.z];
        let path = spawn
            .ai
            .as_ref()
            .and_then(|ai| ai.walk_path())
            .unwrap_or_default();
        let [w, d, _] = spawn.appearance.scale;
        let half = [w, d].map(|extent| ((extent + 0.998) * 0.5).floor() as i32 + 1);
        let local = |p: [i64; 3]| {
            [
                (p[0] >> 16) as i32 - zone.x * 256,
                (p[1] >> 16) as i32 - zone.y * 256,
                (p[2] >> 16) as i32,
            ]
        };
        let mut from = local(home);
        for &point in std::iter::once(&home).chain(path).chain(path.first()) {
            let to = local(point);
            let delta: [i32; 3] = std::array::from_fn(|i| to[i] - from[i]);
            let n = delta.iter().map(|v| v.abs()).max().unwrap().max(1);
            for step in 0..=n {
                let at = |i: usize| from[i] + (delta[i] * step + delta[i].signum() * (n / 2)) / n;
                for y in (at(1) - half[1]).max(0)..=(at(1) + half[1]).min(255) {
                    for x in (at(0) - half[0]).max(0)..=(at(0) + half[0]).min(255) {
                        blocked[(x + 256 * y) as usize] = true;
                    }
                }
            }
            from = to;
        }
    }
    blocked
}

fn pier_sites(
    zone: &Zone,
    part: &[Run],
    loose_tops: &HashSet<[i32; 3]>,
    patrols: &[bool],
    reserved: &impl Fn([i32; 2]) -> bool,
) -> Vec<(Run, i32)> {
    let geometry = zone.campaign_site.as_deref().unwrap();
    let xmin = part.iter().map(|r| r.x).min().unwrap();
    let xmax = part.iter().map(|r| r.x).max().unwrap();
    let ymin = part.iter().map(|r| r.y).min().unwrap();
    let ymax = part.iter().map(|r| r.y).max().unwrap();
    let mut columns = HashMap::new();
    // Consider only the underside of each column. Garden edges and vaulted floors
    // can have different local elevations even under one large roof.
    for &r in part {
        let key = [r.x, r.y];
        if columns.contains_key(&key)
            || patrols[(r.x + r.y * 256) as usize]
            || reserved([r.x - 128, r.y - 128])
        {
            continue;
        }
        let (x, y) = (zone.x * 256 + r.x, zone.y * 256 + r.y);
        let c = zone.column(x, y);
        let below = &c.blocks[..(r.lo - c.height) as usize];
        let ground = below
            .iter()
            .rposition(|b| !matches!(b[3] & 31, 0 | 2))
            .map_or(c.height - 1, |i| c.height + i as i32);
        if loose_tops.contains(&[r.x, r.y, ground]) || r.lo - ground > 48 {
            continue;
        }
        // Leave the boat channels, swimming routes, and native model footprints clear.
        if below[(ground + 1 - c.height) as usize..]
            .iter()
            .any(|b| b[3] & 31 == 2)
            || ground < 0
        {
            continue;
        }
        let near_axis =
            (0..)
                .map_while(|i| geometry.room_bounds(i))
                .any(|([cx, cy, _], [a, b])| {
                    let (dx, dy) = ((x - cx).abs(), (y - cy).abs());
                    dx <= a + 4 && dy <= b + 4 && (dx <= 6 || dy <= 6)
                });
        if near_axis
            || zone
                .spawns
                .iter()
                .any(|s| ((s.x >> 16) as i32 - x).abs() <= 4 && ((s.y >> 16) as i32 - y).abs() <= 4)
            || zone
                .statics
                .iter()
                .any(|s| ((s.x >> 16) as i32 - x).abs() <= 3 && ((s.y >> 16) as i32 - y).abs() <= 3)
        {
            continue;
        }
        columns.insert(key, (r, ground));
    }
    let breadth = if xmax - xmin > 15 && ymax - ymin > 15 {
        3
    } else {
        2
    };
    let mut candidates = [None; 4];
    for (&[x, y], &(r, ground)) in &columns {
        if !(0..breadth).all(|dx| (0..breadth).all(|dy| columns.contains_key(&[x + dx, y + dy]))) {
            continue;
        }
        let half = usize::from(x > (xmin + xmax) / 2) + 2 * usize::from(y > (ymin + ymax) / 2);
        let tx = if half % 2 == 0 {
            xmin + 2
        } else {
            xmax - 2 - breadth
        };
        let ty = if half < 2 {
            ymin + 2
        } else {
            ymax - 2 - breadth
        };
        let rank = ((x - tx).abs() + (y - ty).abs() + (r.lo - ground) / 3, x, y);
        if candidates[half].is_none_or(|candidate| rank < candidate) {
            candidates[half] = Some(rank);
        }
    }
    let mut feet: Vec<[i32; 2]> = Vec::new();
    for (_, x, y) in candidates.into_iter().flatten() {
        if feet
            .iter()
            .all(|&[px, py]| (px - x).abs().max((py - y).abs()) >= breadth + 2)
        {
            feet.push([x, y]);
        }
    }
    if feet.len() < 2 && (xmax - xmin).max(ymax - ymin) > 10 {
        return Vec::new();
    }
    let mut sites = Vec::new();
    for [x, y] in feet {
        for dx in 0..breadth {
            for dy in 0..breadth {
                sites.push(columns[&[x + dx, y + dy]]);
            }
        }
    }
    sites
}

pub(super) fn complete(
    zone: &mut Zone,
    d: Dungeon,
    native: &HashSet<u64>,
    reserved: impl Fn([i32; 2]) -> bool,
) {
    if zone.campaign_site.is_none() {
        return;
    }
    let detached = islands(zone, d);
    let loose_tops = detached
        .iter()
        .flatten()
        .map(|r| [r.x, r.y, r.hi])
        .collect();
    let theme = THEMES[d.chapter * 3 + d.slot];
    let mut patrols = None;
    for part in detached {
        let blocks: i32 = part.iter().map(|r| r.hi - r.lo + 1).sum();
        if blocks < 12 || (!native.is_empty() && native.contains(&signature(zone, &part))) {
            continue;
        }
        // A broad roof or a surviving mast is worth carrying down to its base.
        // Small detached stubs left by an enlarged hall are simply redundant.
        let sites = if blocks >= 400 && is_architecture(zone, &part, d) {
            pier_sites(
                zone,
                &part,
                &loose_tops,
                patrols.get_or_insert_with(|| patrol_columns(zone)),
                &reserved,
            )
        } else {
            Vec::new()
        };
        if !sites.is_empty() {
            for (r, ground) in sites {
                let c = &mut zone.columns[(r.x + r.y * 256) as usize];
                let timber = matches!(d.chapter, 3 | 4);
                let shaft = if timber {
                    Finish::Planks.apply([106, 79, 54, 1])
                } else {
                    theme.wall
                };
                for z in ground + 1..r.lo {
                    c.blocks[(z - c.height) as usize] = if z == ground + 1 || z == r.lo - 1 {
                        theme.trim
                    } else {
                        shaft
                    };
                }
            }
        } else {
            for r in part {
                let c = &mut zone.columns[(r.x + r.y * 256) as usize];
                c.blocks[(r.lo - c.height) as usize..=(r.hi - c.height) as usize].fill(AIR_BLOCK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::chapters;

    fn write(zone: &mut Zone, x: i32, y: i32, z: i32, b: [u8; 4]) {
        let c = &mut zone.columns[((128 + x) + (128 + y) * 256) as usize];
        c.set_raw(z - c.height, b);
    }

    #[test]
    fn excavation_keeps_native_islands_and_bears_a_broad_roof_outside_the_walkway() {
        let d = chapters(26879)[4].dungeons[0];
        let mut zone = Zone::new(d.zone[0], d.zone[1]);
        for c in &mut zone.columns {
            c.height = 1;
        }
        let wall = THEMES[12].wall;
        let rock = [wall[0], wall[1], wall[2], 0x26];
        for x in -30..=-24 {
            for y in -15..=-8 {
                write(&mut zone, x, y, 12, rock);
            }
        }
        for x in 0..=20 {
            for y in 0..=20 {
                write(&mut zone, x, y, 12, wall);
            }
        }
        for z in 1..12 {
            write(&mut zone, 4, 4, z, wall);
        }
        let natural = islands(&zone, d);
        assert_eq!(natural.len(), 1);
        assert!(!is_architecture(&zone, &natural[0], d));
        let native = native_fragments(&zone, d);
        for z in 1..12 {
            write(&mut zone, 4, 4, z, AIR_BLOCK);
        }
        super::super::gate::record_outskirts(&mut zone, (4, 0), vec![u64::MAX; 1024], 0);
        complete(&mut zone, d, &native, |p| (7..=13).contains(&p[0]));
        let [cx, cy] = d.center();
        assert_eq!(zone.block(cx - 28, cy - 10, 12), rock);
        assert_eq!(zone.block(cx - 28, cy - 10, 11)[3] & 31, 0);
        assert_eq!(zone.block(cx + 10, cy + 10, 12), wall);
        for x in 7..=13 {
            for y in 0..=20 {
                assert_eq!(zone.block(cx + x, cy + y, 6)[3] & 31, 0);
            }
        }
        let footings = (0..=20)
            .flat_map(|x| (0..=20).map(move |y| (x, y)))
            .filter(|&(x, y)| zone.block(cx + x, cy + y, 5)[3] & 31 != 0)
            .count();
        assert!(
            footings >= 18,
            "wide roof should have at least two three-block-square piers"
        );
        let remaining = islands(&zone, d);
        assert_eq!(remaining.len(), 1);
        assert!(native.contains(&signature(&zone, &remaining[0])));
    }
}
