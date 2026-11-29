//! Visual provenance for the original Alpha city houses. No voxel bytes are changed.
use super::{House, Model, World, Zone};
use crate::model::LoggedBlock;
use crate::region::Cell;
use crate::surface::{Block, Finish};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

type Color = [u8; 3];

#[derive(Debug, PartialEq)]
pub(super) struct NativePalette {
    wood: BTreeSet<Color>,
    stone: BTreeSet<Color>,
}

// Read structural swatches from the player's current unadorned .cub pieces.
// A recurring swatch is stronger evidence than a single trim pixel. Markers
// in placeModel always include a zero or a fully saturated component.
fn swatches(models: &[Model], ids: &[usize]) -> BTreeSet<Color> {
    let mut occurrences = BTreeMap::new();
    for model in ids.iter().filter_map(|&id| models.get(id)) {
        for &color in &model.voxels {
            if color.iter().all(|c| (1..255).contains(c)) {
                *occurrences.entry(color).or_insert(0usize) += 1;
            }
        }
    }
    occurrences
        .into_iter()
        .filter_map(|(color, n)| (n >= 4).then_some(color))
        .collect()
}

impl NativePalette {
    pub(super) fn for_settlement(models: &[Model], cell: &Cell) -> Option<Arc<Self>> {
        if cell.kind != 1 || models.is_empty() || !(0..=3).contains(&cell.variant) {
            return None;
        }
        // Plain walls from MODEL_LOADS, without windows, lamps or door furniture.
        let mut wood = swatches(models, &[2290, 2218]); // wood-wall, whitewood-wall
        let mut stone = swatches(models, &[2205]); // stone-wall
        let plaster = swatches(models, &[2231, 2246]); // clay-wall, whiteclay-wall
        if cell.variant == 0 {
            // A framework house can use a separate stained-timber palette.
            // Only warm wood used in both its plain wall AND floor is eligible.
            let framework_wall = swatches(models, &[2192]);
            let framework_floor = swatches(models, &[2190]);
            wood.extend(framework_wall.intersection(&framework_floor).copied());
            wood.retain(|&[r, g, b]| r.saturating_sub(g) >= 12 && g.saturating_sub(b) >= 5);
        }
        // A color shared by masonry and wood or by the plaster insets is
        // ambiguous. Preserve it. The source RGB and its block kind stay native.
        let ambiguous: BTreeSet<_> = wood.intersection(&stone).copied().collect();
        wood.retain(|color| !ambiguous.contains(color) && !plaster.contains(color));
        stone.retain(|color| !ambiguous.contains(color) && !plaster.contains(color));
        if cell.variant != 3 {
            stone.clear();
        }
        (!wood.is_empty() || !stone.is_empty()).then(|| Arc::new(Self { wood, stone }))
    }

    fn finish(&self, [r, g, b, tag]: Block) -> Option<Finish> {
        if tag != 0x46 {
            return None;
        }
        let rgb = [r, g, b];
        if self.wood.contains(&rgb) {
            Some(Finish::Planks)
        } else if self.stone.contains(&rgb) {
            Some(Finish::Ashlar)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct HouseFinishes {
    palette: Arc<NativePalette>,
    extent: [usize; 3],
    stamped: Vec<u64>,
}

impl HouseFinishes {
    pub(super) fn new(house: &House, palette: Arc<NativePalette>) -> Self {
        Self {
            palette,
            extent: [
                (1 + house.dim_x() * 13) as usize,
                (1 + house.dim_y() * 13) as usize,
                (house.dim_z() * 7) as usize,
            ],
            stamped: Vec::new(),
        }
    }

    fn index(&self, [x, y, z]: [i32; 3]) -> Option<usize> {
        let [w, d, h] = self.extent;
        let (x, y, z) = (x as usize, y as usize, z as usize);
        (x < w && y < d && z < h).then(|| x + w * (y + d * z))
    }
}

/// Find one candidate per mesh column. The 13-block room cells share their
/// outer column, while the separate original town plots never overlap.
pub fn house_at_column(houses: &[House], bx: i32, by: i32) -> Option<&House> {
    houses.iter().find(|h| {
        h.finishes.as_ref().is_some_and(|f| {
            !f.stamped.is_empty()
                && ((bx - h.pos[0]) as usize) < f.extent[0]
                && ((by - h.pos[1]) as usize) < f.extent[1]
        })
    })
}

impl House {
    /// Ask which surface was stamped here by an occupied room's native wall or
    /// floor prefab. A later block edit or another material keeps its own style.
    pub fn finish_at(&self, bx: i32, by: i32, z: i32, block: Block) -> Option<Finish> {
        if block[3] != 0x46 {
            return None;
        }
        let f = self.finishes.as_ref()?;
        let bit = f.index([bx - self.pos[0], by - self.pos[1], z - self.pos[2]])?;
        if f.stamped.get(bit / 64)? & (1 << (bit % 64)) == 0 {
            return None;
        }
        f.palette.finish(block)
    }

    fn occupied(&self, [x, y, z]: [i32; 3]) -> bool {
        // The last column of a cell is the first column of its neighbour.
        // House::cell applies the original rotation and mirror transform.
        ((x - 1).div_euclid(13)..=x.div_euclid(13)).any(|i| {
            ((y - 1).div_euclid(13)..=y.div_euclid(13))
                .any(|j| self.cell(i, j, z.div_euclid(7)).t == 1)
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn stamp_wall_or_floor(
        &mut self,
        world: &mut World,
        zone: &mut Zone,
        model: Option<&Model>,
        pos: [i32; 3],
        rot: i32,
        kind: i32,
        writes: &mut Vec<LoggedBlock>,
    ) {
        let Some(model) = model else { return };
        if self.finishes.is_none() {
            world.place_model(zone, model, pos, rot, 6, kind, false, [0; 4]);
            return;
        }
        writes.clear();
        world.place_model_logged(zone, model, pos, rot, 6, kind, false, [0; 4], Some(writes));
        for w in writes.iter() {
            let local = [w.x - self.pos[0], w.y - self.pos[1], w.z - self.pos[2]];
            if w.block[3] != 0x46 || !self.occupied(local) {
                continue;
            }
            let f = self.finishes.as_mut().unwrap();
            let Some(bit) = f.index(local) else { continue };
            if f.palette.finish(w.block).is_some() {
                if f.stamped.is_empty() {
                    f.stamped
                        .resize(f.extent.iter().product::<usize>().div_ceil(64), 0);
                }
                f.stamped[bit / 64] |= 1 << (bit % 64);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated_room_finishes_only_its_own_successfully_stamped_native_swatches() {
        let timber = [117, 76, 44];
        let masonry = [115, 116, 120];
        let plaster = [211, 205, 184];
        let shared = [104, 96, 83];
        let sign = [166, 108, 92];
        let solid = |c: Color| [c[0], c[1], c[2], 0x46];
        let mut refs = vec![Model::default(); 2291];
        refs[2290] = Model::new(
            [4, 3, 1],
            [timber, plaster, shared]
                .into_iter()
                .flat_map(|c| [c; 4])
                .collect(),
            true,
        );
        refs[2205] = Model::new(
            [4, 2, 1],
            [masonry, shared].into_iter().flat_map(|c| [c; 4]).collect(),
            true,
        );
        refs[2231] = Model::new([4, 1, 1], vec![plaster; 4], true);
        let palette = NativePalette::for_settlement(
            &refs,
            &Cell {
                kind: 1,
                variant: 3,
                ..Cell::EMPTY
            },
        )
        .unwrap();
        let mut house = House::new(3, 3, 4);
        house.pos = [100, 100, 30];
        house.set_t(1, 0, 1, 1);
        house.dir = 1;
        house.mirror = true;
        assert_eq!(house.cell(2, 1, 1).t, 1);
        house.finishes = Some(Box::new(HouseFinishes::new(&house, palette)));

        let mut zone = Zone::new(0, 0);
        let mut world = World::with_campaign(8, false);
        // A previous model already owns the front voxel. Another cell with a
        // matching color is empty, and the last column of the real room is shared.
        let piece = Model::new(
            [7, 1, 1],
            vec![timber, masonry, plaster, sign, shared, timber, timber],
            true,
        );
        let mut log = Vec::new();
        crate::zone::set_block(&world, &mut zone, 139, 121, 39, solid(timber));
        let mut reference = zone.clone();
        for pos in [[139, 115, 39], [110, 115, 39]] {
            world.place_model(&mut reference, &piece, pos, 1, 6, 1, false, [0; 4]);
            house.stamp_wall_or_floor(&mut world, &mut zone, Some(&piece), pos, 1, 1, &mut log);
        }
        assert!(zone.columns == reference.columns, "raw block parity");
        let houses = [house];
        let house = house_at_column(&houses, 139, 115).unwrap();
        assert!(house_at_column(&houses, 140, 115).is_none());
        let finish = |x, y| house.finish_at(x, y, 39, zone.block(x, y, 39));
        assert_eq!(finish(139, 121), None);
        assert_eq!(finish(139, 120), Some(Finish::Ashlar));
        for y in 117..=119 {
            assert_eq!(finish(139, y), None);
        }
        assert_eq!(finish(139, 115), Some(Finish::Planks));
        assert_eq!(zone.block(139, 115, 39), solid(timber));
        assert_eq!(finish(110, 115), None);
        for tag in [0, 1, 6, 0x4e] {
            assert_eq!(house.finish_at(139, 115, 39, [117, 76, 44, tag]), None);
        }
        assert_eq!(house.finish_at(139, 115, 39, solid(sign)), None);
    }
}
