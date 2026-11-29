use cw_world::{campaign::Dungeon, campaign_dungeon, zone::Zone};
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
};

#[derive(Copy, Clone)]
struct Span {
    bottom: i32,
    top: i32,
    parent: usize,
    finished: u32,
}

fn root(spans: &mut [Span], mut i: usize) -> usize {
    while spans[i].parent != i {
        let grandparent = spans[spans[i].parent].parent;
        spans[i].parent = grandparent;
        i = grandparent;
    }
    i
}

// Join horizontal faces without walking the often solid interior of a building.
fn join(spans: &mut [Span], a: std::ops::Range<usize>, b: std::ops::Range<usize>) {
    let (mut i, mut j) = (a.start, b.start);
    while i < a.end && j < b.end {
        let (x, y) = (spans[i], spans[j]);
        if x.bottom <= y.top.saturating_add(1) && y.bottom <= x.top.saturating_add(1) {
            let (p, q) = (root(spans, i), root(spans, j));
            if p != q {
                spans[p.max(q)].parent = p.min(q);
            }
        }
        if x.top <= y.top {
            i += 1;
        }
        if y.top <= x.top {
            j += 1;
        }
    }
}

/// Find pieces of architecture with no solid voxel contact path to the ground.
/// A pillar anywhere underneath a roof suffices. At sea a hull may rest on water;
/// rocks and roof beams which leave the inspected zone may be supported off-shard.
pub(super) fn check(zone: &Zone, d: &Dungeon) -> Vec<String> {
    let [w, h] = campaign_dungeon::footprint(d.chapter, d.slot, d.variant).map(|v| v + 5);
    let [cx, cy] = d.center();
    let west = zone.x * 256 - cx;
    let south = zone.y * 256 - cy;
    let xmin = west.max(-w);
    let xmax = (west + 255).min(w);
    let ymin = south.max(-h);
    let ymax = (south + 255).min(h);
    scan(d, [xmin, xmax, ymin, ymax], false, |x, y| {
        &zone.columns[((x - west) + (y - south) * 256) as usize]
    })
}

// A crossing component can appear supported at both ends when each shard is
// visited separately. Follow the actual spans across all nine settlement shards.
pub(super) fn crossing(tiles: &[&Zone], d: &Dungeon) -> Vec<String> {
    let [cx, cy] = d.center();
    let [w, h] = campaign_dungeon::footprint(d.chapter, d.slot, d.variant).map(|v| v + 2);
    let min_x = (cx - w) >> 8;
    let min_y = (cy - h) >> 8;
    let stride = (((cx + w) >> 8) - min_x + 1) as usize;
    scan(d, [-w, w, -h, h], true, |x, y| {
        let (wx, wy) = (cx + x, cy + y);
        tiles[((wy >> 8) - min_y) as usize * stride + ((wx >> 8) - min_x) as usize].column(wx, wy)
    })
}

fn scan<'a>(
    d: &Dungeon,
    [xmin, xmax, ymin, ymax]: [i32; 4],
    seams_only: bool,
    column: impl Fn(i32, i32) -> &'a cw_world::zone::Column,
) -> Vec<String> {
    if xmax < xmin || ymax < ymin {
        return Vec::new();
    }
    let mut spans = vec![Span {
        bottom: 0,
        top: 0,
        finished: 0,
        parent: 0,
    }];
    let mut starts = Vec::with_capacity(((xmax - xmin + 1) * (ymax - ymin + 1) + 1) as usize);
    let stride = (xmax - xmin + 1) as usize;
    for y in ymin..=ymax {
        for x in xmin..=xmax {
            let start = spans.len();
            starts.push(start);
            let c = column(x, y);
            // Zero is a common root for implicit rock below the first stored voxel.
            spans.push(Span {
                bottom: i32::MIN,
                top: c.height - 1,
                finished: 0,
                parent: 0,
            });
            let mut occupied = true;
            for (k, block) in c.blocks.iter().enumerate() {
                let kind = block[3] & 31;
                let z = c.height + k as i32;
                if matches!(kind, 0 | 2) {
                    occupied = false;
                    continue;
                }
                if !occupied {
                    let i = spans.len();
                    // The run may continue into the neighbouring, uninspected terrain.
                    let edge = x == xmin || x == xmax || y == ymin || y == ymax;
                    let afloat =
                        (z <= 1 || k > 0 && c.blocks[k - 1][3] & 31 == 2) && d.chapter == 4;
                    spans.push(Span {
                        bottom: z,
                        top: z,
                        parent: if edge || afloat { 0 } else { i },
                        finished: 0,
                    });
                }
                let span = spans.last_mut().unwrap();
                span.top = z;
                span.finished += u32::from((24..=28).contains(&kind));
                occupied = true;
            }
            let end = spans.len();
            let idx = starts.len() - 1;
            if x > xmin {
                join(&mut spans, start..end, starts[idx - 1]..start);
            }
            if y > ymin {
                if x > xmin {
                    join(
                        &mut spans,
                        start..end,
                        starts[idx - stride - 1]..starts[idx - stride],
                    );
                }
                if x < xmax {
                    join(
                        &mut spans,
                        start..end,
                        starts[idx - stride + 1]..starts[idx - stride + 2],
                    );
                }
                join(
                    &mut spans,
                    start..end,
                    starts[idx - stride]..starts[idx - stride + 1],
                );
            }
        }
    }
    starts.push(spans.len());
    let mut islands = BTreeMap::new();
    for (i, col) in starts.windows(2).enumerate() {
        let x = (i % stride) as i32 + xmin;
        let y = (i / stride) as i32 + ymin;
        for j in col[0]..col[1] {
            let p = root(&mut spans, j);
            if p == 0 {
                continue;
            }
            let s = spans[j];
            let (lo, hi, blocks, finished, known_native, fingerprint) =
                islands.entry(p).or_insert((
                    [x, y, s.bottom],
                    [x, y, s.top],
                    0u32,
                    0u32,
                    0u32,
                    DefaultHasher::new(),
                ));
            for (axis, value) in [x, y, s.bottom].iter().enumerate() {
                lo[axis] = lo[axis].min(*value);
            }
            for (axis, value) in [x, y, s.top].iter().enumerate() {
                hi[axis] = hi[axis].max(*value);
            }
            *blocks += (s.top - s.bottom + 1) as u32;
            *finished += s.finished;
            (x, y, s.bottom, s.top).hash(fingerprint);
            let c = column(x, y);
            for b in &c.blocks[(s.bottom - c.height) as usize..=(s.top - c.height) as usize] {
                b.hash(fingerprint);
                *known_native += u32::from(matches!(b[3] & 31, 6..=8));
            }
        }
    }
    islands
        .into_values()
        .filter(|(lo, hi, blocks, finished,_,_)| {
            // Single hanging lamps, loose fruit and tiny pieces of trim are decorative.
            (!seams_only || (lo[0]+128).div_euclid(256)!=(hi[0]+128).div_euclid(256)
                 || (lo[1]+128).div_euclid(256)!=(hi[1]+128).div_euclid(256)) && *blocks >= 18
                && (*finished > 0 || *blocks >= 48)
                && (hi[0] - lo[0]).max(hi[1] - lo[1]) >= 3
        })
        .map(|(lo,hi,n,f,raw,fp)|format!("detached island {lo:?}..{hi:?} ({n} voxels, {f} finished, {raw} rock/foliage, fingerprint {:016x})",fp.finish()))
        .collect()
}
