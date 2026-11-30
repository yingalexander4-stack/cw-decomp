//! Small inhabited bays in the northern halls and desert burial complexes.
//! Keep enough room to see these from a doorway and to fight past them.
use super::{
    BRASS, Builder, FurnishingSpace, IRON, Joinery, Object, PLANK, WOOD, fits, install, rot,
};
use crate::surface::{Block, Finish};

#[derive(Clone, Copy)]
pub(super) enum Fitting {
    OfferingTable,
    Bier,
    ShieldStand,
    FeastTable,
    MapCabinet,
}

impl Fitting {
    pub(super) fn size(self) -> [f32; 3] {
        match self {
            Self::OfferingTable => [9., 3., 5.],
            Self::Bier => [9., 3., 5.],
            Self::ShieldStand => [9., 3., 6.],
            Self::FeastTable => [11., 5., 4.],
            Self::MapCabinet => [9., 3., 6.],
        }
    }

    pub(super) fn build(
        self,
        put: &mut impl FnMut(i32, i32, i32, i32, i32, i32, Block),
        stone: Block,
        cloth: Block,
    ) {
        let plank = Finish::Planks.apply(PLANK);
        let iron = Finish::Iron.apply(IRON);
        let linen = [216, 199, 155, 1];
        match self {
            Self::OfferingTable => {
                // Low altar with an ochre runner, two shallow bowls and a tiered lamp.
                for x in [-3, 3] {
                    put(x, -1, 0, x, 1, 1, stone);
                }
                put(-4, -1, 2, 4, 1, 2, stone);
                put(-1, -1, 2, 1, 1, 2, cloth);
                for x in [-3, 3] {
                    put(x - 1, 0, 3, x + 1, 0, 3, BRASS);
                    put(x, 0, 3, x, 0, 3, [135, 62, 39, 1]);
                }
                put(0, -1, 3, 0, -1, 3, BRASS);
                put(0, -1, 4, 0, -1, 4, [241, 179, 82, 1]);
            }
            Self::Bier => {
                // Long carrying poles extend past a shrouded figure. Each crossbar
                // belongs to an actual trestle supporting the linen-covered bier.
                for x in [-2, 2] {
                    for y in [-1, 1] {
                        put(x, y, 0, x, y, 1, WOOD);
                    }
                    put(x, -1, 1, x, 1, 1, WOOD);
                }
                for y in [-1, 1] {
                    put(-4, y, 2, 4, y, 2, plank);
                }
                put(-3, -1, 2, 3, 1, 2, linen);
                put(-2, -1, 3, 1, 1, 3, linen);
                put(2, 0, 3, 2, 0, 4, [192, 168, 119, 1]);
                for x in [-2, 0] {
                    put(x, -1, 3, x, 1, 3, cloth);
                }
            }
            Self::ShieldStand => {
                // A braced rail carries three distinct shields with iron bosses.
                for x in [-4, 4] {
                    put(x, -1, 0, x, 1, 0, WOOD);
                    put(x, -1, 1, x, -1, 5, plank);
                }
                put(-4, -1, 3, 4, -1, 4, WOOD);
                for (x, pigment) in [(-3, cloth), (0, [148, 66, 49, 1]), (3, cloth)] {
                    put(x - 1, 0, 2, x + 1, 0, 4, pigment);
                    put(x, 0, 1, x, 0, 1, pigment);
                    put(x, 1, 3, x, 1, 3, iron);
                }
            }
            Self::FeastTable => {
                // Bread, pewter dishes and a runner sit on a joined trestle board.
                for x in [-3, 3] {
                    put(x, -1, 0, x, 1, 1, WOOD);
                    for y in [-2, 2] {
                        put(x, y, 0, x, y, 0, WOOD);
                    }
                }
                put(-5, -1, 2, 5, 1, 2, plank);
                put(-4, -2, 1, 4, -2, 1, plank);
                put(-4, 2, 1, 4, 2, 1, plank);
                put(-1, -1, 2, 1, 1, 2, cloth);
                for x in [-3, 3] {
                    put(x, 1, 3, x, 1, 3, iron);
                }
                put(0, 0, 3, 1, 0, 3, [198, 143, 76, 1]);
            }
            Self::MapCabinet => {
                // The astronomer's plans fill pigeonholes above an open chart desk.
                put(-4, -1, 0, -4, 1, 4, WOOD);
                put(4, -1, 0, 4, 1, 4, WOOD);
                put(-4, -1, 2, 4, 1, 2, plank);
                put(-4, -1, 4, 4, -1, 4, plank);
                for x in [-3, 0, 3] {
                    put(x, -1, 5, x, -1, 5, linen);
                    put(x, -1, 3, x, -1, 3, linen);
                }
                put(-2, 0, 3, 1, 1, 3, linen);
                put(2, 0, 3, 2, 0, 3, BRASS);
            }
        }
    }
}

pub(super) fn furnish(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    room: usize,
    space: &FurnishingSpace,
) {
    use Fitting::*;
    let fitting = match (site, variant) {
        (4, 0) | (5, _) => [Bier, OfferingTable][(room + variant) % 2],
        (7, 0..=2) => [FeastTable, ShieldStand][room % 2],
        (8, 3) => MapCabinet,
        (6, 0) | (8, 0..=2) => [ShieldStand, MapCabinet][(room + variant) % 2],
        _ => return,
    };
    let object = Object::Built(Joinery::Bay(fitting));
    // Prefer the middle of a solid wall, which is visible across the room and
    // leaves the corner stations free. Rotate the preferred wall between rooms.
    for i in 0..4 {
        let side = (room + variant + i) % 4;
        if space.gallery_doors[side] {
            continue;
        }
        let yaw = (side as i32 + 1) % 4;
        let tangent = space.radii[1 - side % 2];
        for along in [0, tangent / 2, -tangent / 2] {
            let normal = space.shape.wall_depth(space.radii, side, along);
            for inset in [4, 3, 5, 6] {
                let [dx, dy] = rot(along, inset - normal, yaw);
                let [x, y, z] = space.center;
                let position = [x + dx, y + dy, z + 1];
                if fits(b, position, object, yaw, space) {
                    install(b, position, object, yaw, site);
                    return;
                }
            }
        }
    }
}
