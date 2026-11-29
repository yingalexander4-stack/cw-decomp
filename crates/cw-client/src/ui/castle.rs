//! The marked castle on the starting-village exploration route.
use std::sync::OnceLock;

use cw_world::World;

const SEED: i32 = 26879;
const CASTLE_CELL: [i32; 2] = [4099, 4100];
const INN_CELL: [i32; 2] = [4100, 4100];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Castle {
    pub position: [i64; 3],
    name_seed: u32,
}

impl Castle {
    pub fn name(self) -> String {
        format!("{} Castle", super::names::generate_name(self.name_seed, -1))
    }

    pub fn in_cell(self, cx: i32, cy: i32) -> bool {
        [self.position[0] >> 27, self.position[1] >> 27] == [i64::from(cx), i64::from(cy)]
    }
}

fn from_region(world: &World) -> Option<Castle> {
    let [cx, cy] = CASTLE_CELL;
    let cell = world.cell(cx, cy)?;
    if crate::names::landscape_key(cell.kind, cell.variant) != "Castle" {
        return None;
    }
    let [bx, by] = [cell.x, cell.y].map(|v| (v >> 16) as i32);
    // Region generation snaps this cell to the centre of the zone that builds the castle.
    let region = world.region(bx >> 14, by >> 14)?;
    let zone = &region.zones[(((bx >> 8) & 63) * 64 + ((by >> 8) & 63)) as usize];
    if (zone.kind, zone.sub) != (3, 0) {
        return None;
    }
    Some(Castle {
        position: [cell.x, cell.y, (world.base_height(bx, by) * 65536.0) as i64],
        name_seed: cell.id as u32,
    })
}

pub fn landmark(world: &World) -> Option<Castle> {
    if world.seeds.seed() != SEED {
        return None;
    }
    let [cx, cy] = CASTLE_CELL;
    // The starting region may be unloaded, especially when resuming a distant save.
    // Survey it once with its neighbours for a stable terrain height and leave the
    // live world's regions and random stream alone.
    static START: OnceLock<Option<Castle>> = OnceLock::new();
    *START.get_or_init(|| {
        let mut survey = World::new(SEED);
        let [rx, ry] = [cx >> 3, cy >> 3];
        for x in rx - 1..=rx + 1 {
            for y in ry - 1..=ry + 1 {
                survey.create_region(x, y);
            }
        }
        from_region(&survey)
    })
}

pub fn innkeeper_clue(world: &World, inn: [i64; 3]) -> Option<String> {
    if [inn[0] >> 27, inn[1] >> 27] != INN_CELL.map(i64::from) {
        return None;
    }
    Some(format!(
        "Open your map with M. The crossed gold swords mark {}.",
        landmark(world)?.name()
    ))
}
