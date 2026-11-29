//! The native writer rolls one stone palette per dungeon. Keep that palette as
//! presentation metadata so the renderer can identify stone without editing voxels.
use crate::surface::{Block, Finish};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DungeonMasonry {
    finish: Finish,
    wall: [u8; 3],
    floor: [u8; 3],
    roof: [u8; 3],
    carpet: [u8; 3],
    border: [u8; 3],
    trim_shades: u32,
}

/// `dungeon_fill` adds the same 0..19 to red and blue. Only the green is
/// blended towards 120 by native moss. Blue never clips for these styles,
/// even on the pyramid whose base red is already 255.
fn stone_shade(base: [u8; 3], [r, g, b]: [u8; 3]) -> Option<u8> {
    let j = b.checked_sub(base[2])?;
    let green = u16::from(base[1]) + u16::from(j);
    let g = u16::from(g);
    (j < 20 && base[0].saturating_add(j) == r && (green.min(120)..=green.max(120)).contains(&g))
        .then_some(j)
}

impl DungeonMasonry {
    pub(super) fn new(
        style: i32,
        wall: [u8; 3],
        floor: [u8; 3],
        roof: [u8; 3],
        carpet: [u8; 3],
        border: [u8; 3],
        trim_voxels: &[[u8; 3]],
    ) -> Option<Self> {
        let finish = match style {
            0..=2 => Finish::Ashlar,
            5 => Finish::Sandstone,
            _ => return None,
        };
        // Ceiling trim comes from model 2544/2545. It carries the same native
        // flag as the masonry, so reserve any matching shade once per zone.
        let mut trim_shades = 0;
        for &rgb in trim_voxels {
            if let Some(j) = stone_shade(wall, rgb) {
                trim_shades |= 1 << j;
            }
        }
        Some(Self {
            finish,
            wall,
            floor,
            roof,
            carpet,
            border,
            trim_shades,
        })
    }

    /// On a side face only. Flat carpet/border, the roof, floor and stairs,
    /// emissive blocks and native terrain all keep their original finishes.
    pub fn finish(self, [r, g, b, kind]: Block) -> Option<Finish> {
        if kind & !0x80 != 0x46 {
            return None;
        }
        let rgb = [r, g, b];
        let j = stone_shade(self.wall, rgb)?;
        (self.trim_shades & (1 << j) == 0
            && rgb != self.carpet
            && rgb != self.border
            && stone_shade(self.floor, rgb).is_none()
            && stone_shade(self.roof, rgb).is_none())
        .then_some(self.finish)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_wall_tints_keep_their_material_and_exclude_other_writers() {
        let wall = [60, 70, 82];
        let make = |style| {
            DungeonMasonry::new(
                style,
                wall,
                [70, 60, 92],
                [68, 64, 90],
                [61, 75, 83],
                [62, 80, 84],
                &[[63, 76, 85], [224, 180, 33]],
            )
            .unwrap()
        };
        for style in 0..=2 {
            let stone = make(style);
            assert_eq!(stone.finish([60, 70, 82, 0x46]), Some(Finish::Ashlar));
            assert_eq!(stone.finish([65, 114, 87, 0xc6]), Some(Finish::Ashlar));
            for block in [
                [60, 70, 82, 6],
                [60, 70, 82, 0x4d],
                [60, 70, 82, 0xcd],
                [61, 75, 83, 0x46],
                [62, 80, 84, 0x46],
                [63, 76, 85, 0x46],
                [70, 80, 92, 0x46],
                [68, 80, 90, 0x46],
                [68, 45, 90, 0x46],
                [66, 92, 97, 0x46],
                [80, 100, 102, 0x46],
            ] {
                assert_eq!(stone.finish(block), None, "incorrect masonry for {block:?}");
            }
        }
    }

    #[test]
    fn pyramid_matches_the_clamped_red_channel() {
        let pyramid = DungeonMasonry::new(
            5,
            [255, 210, 130],
            [200, 180, 80],
            [30, 50, 60],
            [50, 64, 80],
            [90, 85, 33],
            &[],
        )
        .unwrap();
        assert_eq!(
            pyramid.finish([255, 165, 148, 0x46]),
            Some(Finish::Sandstone)
        );
        assert_eq!(pyramid.finish([250, 165, 148, 0x46]), None);
        assert_eq!(pyramid.finish([255, 165, 151, 0x46]), None);
    }
}
