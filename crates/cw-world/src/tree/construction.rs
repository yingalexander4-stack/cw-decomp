//! Keep a native tree together when a campaign site grades its terrain.
//! Tree generation still runs at its original point in the RNG stream. The
//! build lifts only its own trees, then plants complete crowns on the new grade.
use crate::surface::Block;
use crate::zone::{Prop, Zone};
use std::collections::HashMap;
use std::ops::Range;

#[derive(Clone, Debug, Default)]
pub(crate) struct Stand {
    pub(crate) drawing: Option<TreePaint>,
    trees: Vec<Tree>,
}

#[derive(Clone, Debug)]
struct Tree {
    root: [i32; 3],
    columns: Vec<Paint>,
    soil_kind: u8,
    original_ground: i32,
    original_props: Range<usize>,
    props: Vec<Prop>,
}

#[derive(Clone, Debug)]
struct Paint {
    column: u16,
    original_top: i32,
    blocks: Vec<(i32, Block, Block)>,
}

/// Draw history is temporary. Coalesce repeated brush writes to the same
/// voxel, including identical paint where the crowns of two trees touch.
#[derive(Default, Clone, Debug)]
pub(crate) struct TreePaint(HashMap<u16, Paint>);

impl TreePaint {
    pub(crate) fn voxel(&mut self, index: u16, top: i32, z: i32, before: Block, after: Block) {
        if matches!(after[3] & 31, 7 | 8) {
            self.0
                .entry(index)
                .or_insert_with(|| Paint {
                    column: index,
                    original_top: top,
                    blocks: Vec::new(),
                })
                .blocks
                .push((z, before, after));
        }
    }
}

impl Stand {
    pub(super) fn finish_tree(&mut self, root: [i32; 3], soil_kind: u8, props: Range<usize>) {
        let draw = self.drawing.take().unwrap();
        let columns = draw
            .0
            .into_values()
            .map(|mut paint| {
                // Stable ordering keeps the first underlying block and the last
                // color applied by this tree, independently of its neighbours.
                paint.blocks.sort_by_key(|&(z, _, _)| z);
                paint.blocks.dedup_by(|later, earlier| {
                    if later.0 != earlier.0 {
                        return false;
                    }
                    earlier.2 = later.2;
                    true
                });
                paint
            })
            .collect();
        self.trees.push(Tree {
            root,
            columns,
            soil_kind,
            original_ground: root[2] - 1,
            original_props: props,
            props: Vec::new(),
        });
    }

    /// Undo native paint in reverse draw order, so overlapping trees restore
    /// one another before uncovering the soil. Native scenery drawn later wins.
    pub(crate) fn lift(&mut self, zone: &mut Zone) {
        if self.trees.is_empty() {
            return;
        }
        let mut owners = vec![None; zone.props.len()];
        for (i, tree) in self.trees.iter().enumerate() {
            for p in tree.original_props.clone() {
                owners[p] = Some(i);
            }
        }
        let mut native = Vec::with_capacity(zone.props.len());
        for (prop, owner) in std::mem::take(&mut zone.props).into_iter().zip(owners) {
            if let Some(i) = owner {
                self.trees[i].props.push(prop);
            } else {
                native.push(prop);
            }
        }
        zone.props = native;
        for tree in self.trees.iter_mut().rev() {
            for paint in &mut tree.columns {
                let col = &mut zone.columns[usize::from(paint.column)];
                paint.blocks.retain(|&(z, before, after)| {
                    let i = z - col.height;
                    if i < 0 {
                        return false;
                    }
                    if let Some(v) = col.blocks.get_mut(i as usize)
                        && *v == after
                    {
                        *v = before;
                        true
                    } else {
                        false
                    }
                });
                while col.height + col.blocks.len() as i32 > paint.original_top
                    && col.blocks.last().is_some_and(|b| b[3] & 31 == 0)
                {
                    col.blocks.pop();
                }
            }
        }
        // The Alpha can plant under a natural overhang or partway into a bank.
        // Preserve that relationship when the ground above it remains native.
        for tree in &mut self.trees {
            let c = zone.column(tree.root[0], tree.root[1]);
            tree.original_ground = c
                .blocks
                .iter()
                .rposition(ground_block)
                .map_or(c.height - 1, |i| c.height + i as i32);
        }
    }

    pub(crate) fn plant(
        self,
        zone: &mut Zone,
        site: Option<&crate::campaign::Foundation>,
        landings: &[crate::campaign_encounter::Landing],
    ) {
        for tree in self.trees {
            let [x, y, z] = tree.root;
            let col = zone.column(x, y);
            let ground = col
                .blocks
                .iter()
                .rposition(ground_block)
                .map_or(col.height - 1, |i| col.height + i as i32);
            let lift = ground - tree.original_ground;
            if col.block_at(z - 1 + lift - col.height)[3] & 31 != tree.soil_kind {
                continue;
            }
            // Trees never overhang the signed approach, a door or a battle
            // station. Marks describe the actual graded plots, including those
            // on municipal streets in the surrounding eight zones.
            if tree.columns.iter().any(|paint| {
                let i = usize::from(paint.column);
                let x = zone.x * 256 + (i % 256) as i32;
                let y = zone.y * 256 + (i / 256) as i32;
                let construction = zone
                    .campaign_site
                    .as_ref()
                    .is_some_and(|s| s.built_column(i))
                    || landings.iter().any(|l| l.reserves(x, y))
                    || site.is_some_and(|plan| {
                        let [cx, cy] = plan.zone.map(|z| z * 256 + 128);
                        let (px, py) = (x - cx, y - cy);
                        plan.driveway.windows(2).any(|p| {
                            (p[0][0].min(p[1][0]) - 5..=p[0][0].max(p[1][0]) + 5).contains(&px)
                                && (p[0][1].min(p[1][1]) - 5..=p[0][1].max(p[1][1]) + 5)
                                    .contains(&py)
                        })
                    });
                let col = &zone.columns[i];
                construction
                    || paint.blocks.iter().any(|&(height, before, _)| {
                        let actual = col.block_at(height + lift - col.height);
                        height > z + 2 && ground_block(&actual) && actual != before
                    })
            }) {
                continue;
            }
            for paint in tree.columns {
                let col = &mut zone.columns[usize::from(paint.column)];
                for (height, _, block) in paint.blocks {
                    col.set_raw(height + lift - col.height, block);
                }
            }
            zone.props.extend(tree.props.into_iter().map(|mut p| {
                p.z += i64::from(lift) << 16;
                p
            }));
        }
    }
}

fn ground_block(block: &Block) -> bool {
    !matches!(block[3] & 31, 0 | 2 | 7 | 8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{World, campaign};
    use std::collections::BTreeMap;

    // The real tree painter can overlap its own canopy and put roots below
    // the surface. Compare every voxel of the complete native model.
    fn tree_voxels(zone: &Zone) -> BTreeMap<[i32; 3], Block> {
        let mut voxels = BTreeMap::new();
        for (i, c) in zone.columns.iter().enumerate() {
            for (j, &b) in c.blocks.iter().enumerate() {
                if matches!(b[3] & 31, 7 | 8) {
                    voxels.insert([(i % 256) as i32, (i / 256) as i32, c.height + j as i32], b);
                }
            }
        }
        voxels
    }

    #[test]
    fn seed_zero_jungle_arena_has_no_suspended_crowns_at_its_edge() {
        use std::collections::HashSet;
        let [x, y] = campaign::chapters(0)[3].arena;
        let mut world = World::new(0);
        world.generate_zone(x >> 8, y >> 8);
        let zone = world.zone(x >> 8, y >> 8).unwrap();
        let mut seen = HashSet::new();
        for xx in x - 25..=x + 25 {
            for yy in y - 25..=y + 25 {
                let col = zone.column(xx, yy);
                for (i, b) in col.blocks.iter().enumerate() {
                    let start = [xx, yy, col.height + i as i32];
                    if !matches!(b[3] & 31, 7 | 8) || !seen.insert(start) {
                        continue;
                    }
                    // Follow the entire crown beyond the edge of the clearing.
                    let mut pending = vec![start];
                    let mut grounded = false;
                    while let Some([px, py, pz]) = pending.pop() {
                        grounded |= ground_block(&zone.block(px, py, pz - 1));
                        for nx in px - 1..=px + 1 {
                            for ny in py - 1..=py + 1 {
                                if !zone.contains(nx, ny) {
                                    continue;
                                }
                                for nz in pz - 1..=pz + 1 {
                                    if matches!(zone.block(nx, ny, nz)[3] & 31, 7 | 8)
                                        && seen.insert([nx, ny, nz])
                                    {
                                        pending.push([nx, ny, nz]);
                                    }
                                }
                            }
                        }
                    }
                    assert!(grounded, "suspended canopy at {start:?}");
                }
            }
        }
        assert!(!seen.is_empty(), "expected woodland beside the arena");
    }

    #[test]
    fn a_native_crown_is_replanted_whole_or_removed_with_its_root() {
        let seed = 8;
        let d = campaign::chapters(seed)[0].dungeons[1];
        // Exercise a street in an outlying zone, as at the Timber Village.
        let [zx, zy] = [d.zone[0] - 1, d.zone[1]];
        let foundation = campaign::foundation(seed, zx, zy).unwrap();
        let mut zone = Zone::new(zx, zy);
        let (x, y) = (zx * 256 + 150, zy * 256 + 150);
        for c in &mut zone.columns {
            c.height = 38;
            c.blocks = vec![[124, 103, 82, 6]; 3];
            c.blocks[2] = [102, 166, 84, 4];
        }
        zone.site_trees = Some(Box::default());
        let mut world = World::new(seed);
        world.generate_tree(&mut zone, x, y, 41, 13, 20, 0);
        let before = tree_voxels(&zone);
        assert!(before.len() > 200);
        let mut stand = zone.site_trees.take().unwrap();
        stand.lift(&mut zone);
        assert!(tree_voxels(&zone).is_empty());
        let mut paved = zone.clone();
        let mut obstructed = zone.clone();
        // The road replaces only the trunk's soil; all leaf positions above
        // the new road still have air and must be cleared as part of the tree.
        paved.column_mut(x, y).blocks[2] = [156, 132, 98, 1];
        stand.clone().plant(&mut paved, Some(&foundation), &[]);
        assert!(tree_voxels(&paved).is_empty());
        // A tower can also clip the crown when the trunk is outside its lot.
        let (&[vx, vy, vz], _) = before
            .iter()
            .find(|(p, b)| (p[0] - 150).abs() > 5 && b[3] & 31 == 8)
            .unwrap();
        let c = obstructed.column_mut(zx * 256 + vx, zy * 256 + vy);
        c.set_raw(vz - c.height, [98, 97, 90, 1]);
        stand.clone().plant(&mut obstructed, Some(&foundation), &[]);
        assert!(tree_voxels(&obstructed).is_empty());
        // Re-seat the entire tree on a rising or falling slope. The canopy
        // crosses several different column grades while the root moves once.
        for rise in [-6, 4] {
            let mut slope = zone.clone();
            for (n, c) in slope.columns.iter_mut().enumerate() {
                c.height += rise + (((n % 256) as i32 - 150) / 5).clamp(-2, 2);
            }
            stand.clone().plant(&mut slope, Some(&foundation), &[]);
            let expected = before
                .iter()
                .map(|(&[x, y, z], &b)| ([x, y, z + rise], b))
                .collect();
            assert_eq!(tree_voxels(&slope), expected);
        }
    }
}
