//! A signature room complements the large outdoor silhouette of each dungeon.
//! These are paired, functional fittings (e.g. a counterweight and a capstan
//! in a bridge control room) around a shared, traversable working floor.
use super::*;
use Feature::*;

#[derive(Clone, Copy)]
pub(super) enum Feature {
    Archery,
    Bell,
    Signal,
    Wheel,
    Sacks,
    Drum,
    Hoist,
    Cart,
    Ballista,
    Heraldry,
    Capstan,
    Dais,
    Organ,
    Fountain,
    Garden,
    Scales,
    Bales,
    Books,
    Bones,
    Tomb,
    Eggs,
    Barge,
    Sun,
    Portal,
    Beacon,
    Hearth,
    Table,
    Antlers,
    Cage,
    Prism,
    Orrery,
    Boat,
    Sluice,
    Cat,
    Birds,
    Elephant,
    Sextant,
    Oysters,
    Gun,
    Anchor,
    Trident,
    Helm,
    Chain,
    Furnace,
    Ore,
    Glass,
    Hammer,
    Trophy,
}

// Site order follows the field guide, with four authored variations per slot.
// The main villages have their own built-in civic places and street scenes.
const ROOMS: [[(Feature, Feature); 4]; 18] = [
    [
        (Archery, Heraldry),
        (Signal, Drum),
        (Capstan, Bell),
        (Wheel, Sacks),
    ], // watch, signal hill, toll bridge, mill
    [
        (Drum, Heraldry),
        (Wheel, Cart),
        (Hoist, Ore),
        (Ballista, Cart),
    ], // muster, sawmill, quarry, siege workshop
    [
        (Dais, Heraldry),
        (Chain, Capstan),
        (Table, Heraldry),
        (Organ, Bell),
    ], // audience hall, bridge controls, council, chapel choir
    [
        (Garden, Scales),
        (Fountain, Garden),
        (Scales, Bales),
        (Books, Bell),
    ], // oasis, garden fountain, caravan exchange, scriptorium
    [(Bones, Tomb), (Tomb, Hoist), (Portal, Bones), (Eggs, Cage)], // ossuary, stonecutters, mortuary gate, brood nursery
    [(Barge, Sun), (Sun, Portal), (Dais, Tomb), (Tomb, Bones)], // funerary barge chapel, sun portal, royal twins, broken burial
    [
        (Beacon, Heraldry),
        (Wheel, Chain),
        (Hearth, Antlers),
        (Hoist, Wheel),
    ], // pass beacon, meltwater winch, village hall, logging headrig
    [
        (Hearth, Table),
        (Antlers, Drum),
        (Table, Hearth),
        (Cage, Chain),
    ], // feast hall, hunting lodge, surviving mess, gaol
    [
        (Prism, Dais),
        (Capstan, Chain),
        (Heraldry, Archery),
        (Orrery, Books),
    ], // ice court, ice bridge controls, shield hall, observatory
    [
        (Birds, Signal),
        (Hoist, Barge),
        (Boat, Bales),
        (Sluice, Wheel),
    ], // falconers, river boom, boatyard, lockhouse
    [(Cat, Sun), (Bones, Fountain), (Portal, Cat), (Eggs, Birds)], // jaguar sanctuary, cenote offerings, processional arch, rookery
    [
        (Sun, Dais),
        (Scales, Bales),
        (Portal, Sun),
        (Elephant, Heraldry),
    ], // sun audience, bazaar, royal approach, ivory gatehouse
    [
        (Beacon, Sextant),
        (Hoist, Anchor),
        (Boat, Scales),
        (Oysters, Scales),
    ], // lantern house, cargo quay, fish auction, pearl factor
    [(Gun, Helm), (Anchor, Boat), (Capstan, Gun), (Chain, Gun)], // gunnery battery, wreck salvage, boarding tender, boom guard
    [
        (Trident, Fountain),
        (Trophy, Drum),
        (Sluice, Fountain),
        (Portal, Trident),
    ], // tide throne, victors' gallery, spillway, sea sanctuary
    [
        (Signal, Ore),
        (Hammer, Furnace),
        (Sun, Beacon),
        (Fountain, Hearth),
    ], // volcanic lookout, smithy, pilgrims' flame, caldarium
    [(Cart, Ore), (Wheel, Cart), (Hoist, Prism), (Glass, Furnace)], // ore loading bay, railway shop, sulfur pump, glassblowers' bench
    [
        (Hammer, Heraldry),
        (Chain, Hoist),
        (Trophy, Heraldry),
        (Organ, Prism),
    ], // forge hall, winch house, champion's gallery, cathedral
];

const BLUE: Block = [57, 112, 132, 1];
const GOLD: Block = [201, 154, 62, 1];
const CLAY: Block = [158, 84, 63, 1];
const IVORY: Block = [217, 209, 173, 1];
const GREEN: Block = [83, 130, 85, 1];
const COAL: Block = [62, 62, 65, 1];
const ICE: Block = [121, 184, 197, 1];

/// Slots for a normal-size NPC are kept in front of the workings. Every shape
/// is bounded by x=-5..5, y=-1..1, z=0..5, even on the galleon's lower decks.
pub(super) fn build(
    f: Feature,
    put: &mut impl FnMut(i32, i32, i32, i32, i32, i32, Block),
    stone: Block,
    cloth: Block,
) {
    match f {
        Archery => {
            for (x, rim) in [(-3, CLAY), (3, BLUE)] {
                put(x, 0, 0, x, 0, 5, WOOD);
                put(x - 2, -1, 2, x + 2, 0, 4, rim);
                put(x - 1, -1, 1, x + 1, 0, 5, rim);
                put(x - 1, -1, 2, x + 1, -1, 4, IVORY);
                put(x, -1, 3, x, -1, 3, CLAY);
            }
        }
        Bell => {
            for x in [-4, 4] {
                put(x, -1, 0, x, 1, 5, WOOD);
            }
            put(-4, 0, 5, 4, 0, 5, WOOD);
            put(0, 0, 4, 0, 0, 4, IRON);
            put(-1, -1, 2, 1, 1, 3, BRASS);
            put(-2, -1, 1, 2, 1, 1, GOLD);
            put(0, 0, 0, 0, 0, 0, IRON);
        }
        Signal => {
            for x in [-3, 3] {
                put(x, -1, 0, x, 1, 1, stone);
                put(x, 0, 2, x, 0, 5, WOOD);
                put(x + 1, 0, 4, x + 2, 0, 5, cloth);
            }
            put(-1, 0, 1, 1, 0, 2, IRON);
            put(-2, -1, 2, 2, 1, 2, IRON);
            put(-1, -1, 3, 1, 1, 3, CLAY);
            put(0, 0, 4, 0, 0, 5, GOLD);
        }
        Wheel => {
            put(-5, -1, 0, 5, 1, 0, WOOD);
            put(0, -1, 1, 0, 1, 3, PLANK);
            for (x, z, w) in [
                (0, 1, 2),
                (0, 5, 2),
                (-3, 2, 0),
                (3, 2, 0),
                (-3, 4, 0),
                (3, 4, 0),
            ] {
                put(x - w, -1, z, x + w, 0, z, IRON);
            }
            put(-3, -1, 3, 3, 0, 3, PLANK);
            put(0, -1, 1, 0, 0, 5, PLANK);
            put(0, -1, 3, 0, 1, 3, GOLD);
        }
        Sacks | Bales => {
            for (x, z, dye) in [(-3, 0, cloth), (1, 0, CLAY), (-1, 2, BLUE), (3, 2, GREEN)] {
                let c = if matches!(f, Sacks) { IVORY } else { dye };
                put(x - 1, -1, z, x + 1, 1, z + 1, c);
                put(x, -1, z, x, 1, z + 1, WOOD);
                put(x, -1, z + 2, x, 0, z + 2, BRASS);
            }
        }
        Drum => {
            for (x, h) in [(-3, 4), (2, 5)] {
                put(x - 1, -1, 0, x + 1, 1, 0, WOOD);
                put(x - 1, -1, 1, x + 1, 1, h - 1, CLAY);
                put(x - 1, -1, h, x + 1, 1, h, IVORY);
                put(x, -1, 1, x, -1, h - 1, IVORY);
            }
        }
        Hoist => {
            put(-4, -1, 0, -2, 1, 0, stone);
            put(-3, 0, 1, -2, 0, 5, WOOD);
            put(-3, 0, 4, 4, 0, 5, PLANK);
            put(3, 0, 1, 3, 0, 4, IRON);
            put(2, -1, 0, 4, 1, 1, PLANK);
            put(2, -1, 1, 2, -1, 1, BRASS);
        }
        Cart => {
            for (x, z) in [(-5, 0), (2, 0)] {
                put(x, 0, z, x + 2, 0, z, IRON);
            }
            put(-4, -1, 1, 4, 1, 1, WOOD);
            for y in [-1, 1] {
                put(-4, y, 2, 4, y, 3, PLANK);
            }
            for x in [-4, 4] {
                put(x, -1, 2, x, 1, 3, PLANK);
            }
            put(-1, 0, 3, 2, 0, 4, COAL);
        }
        Ballista => {
            put(-3, -1, 0, 3, 1, 0, WOOD);
            put(-1, 0, 1, 1, 0, 3, WOOD);
            put(-4, 0, 3, 4, 0, 3, PLANK);
            put(-4, -1, 3, -3, 1, 4, IRON);
            put(2, -1, 4, 3, 1, 4, PLANK);
            put(-4, 0, 4, 2, 0, 4, IRON);
            put(-5, 0, 4, -5, 0, 4, IVORY);
        }
        Heraldry => {
            for (x, c) in [(-3, cloth), (3, BLUE)] {
                put(x, 0, 0, x, 0, 5, WOOD);
                put(x - 2, 0, 4, x + 2, 0, 4, BRASS);
                put(x - 1, -1, 2, x + 1, 0, 4, c);
                put(x, -1, 1, x, 0, 1, c);
                put(x, -1, 3, x, -1, 4, GOLD);
            }
        }
        Capstan => {
            put(-3, -1, 0, 3, 1, 0, WOOD);
            put(-2, -1, 1, 2, 1, 1, IRON);
            put(-1, -1, 2, 1, 1, 3, PLANK);
            put(-2, -1, 4, 2, 1, 4, IRON);
            put(-5, 0, 4, 5, 0, 4, WOOD);
            put(0, -1, 4, 0, 1, 5, BRASS);
        }
        Dais => {
            put(-5, -1, 0, 5, 1, 0, stone);
            for x in [-2, 2] {
                put(x - 1, -1, 1, x + 1, 1, 1, BRASS);
                put(x - 1, 1, 2, x + 1, 1, 5, cloth);
                put(x, -1, 2, x, -1, 2, cloth);
                put(x, 1, 5, x, 1, 5, GOLD);
            }
        }
        Organ => {
            put(-5, -1, 0, 5, 1, 0, WOOD);
            for x in -4i32..=4 {
                let h = 2 + x.abs() * 3 / 4;
                put(x, 0, 1, x, 1, h, if x % 2 == 0 { BRASS } else { IRON });
                put(x, 0, h, x, 0, h, COAL);
                put(x, -1, 1, x, -1, 1, if x % 3 == 0 { IRON } else { IVORY });
            }
        }
        Fountain => {
            put(-4, -1, 0, 4, 1, 0, stone);
            put(-3, 0, 0, 3, 0, 0, BLUE);
            put(-1, 0, 1, 1, 0, 3, stone);
            put(-3, -1, 3, 3, 1, 3, stone);
            put(-2, 0, 3, 2, 0, 3, BLUE);
            put(0, 0, 4, 0, 0, 5, ICE);
        }
        Garden => {
            for x in [-3, 3] {
                put(x - 2, -1, 0, x + 2, 1, 0, stone);
                put(x, 0, 1, x, 0, 3, WOOD);
                put(x - 2, -1, 3, x + 2, 1, 4, GREEN);
                put(x - 1, 0, 5, x + 1, 0, 5, GREEN);
                put(x + 1, -1, 3, x + 1, -1, 3, CLAY);
            }
        }
        Scales => {
            put(-4, -1, 0, 4, 1, 0, WOOD);
            put(0, 0, 1, 0, 0, 5, BRASS);
            put(-4, 0, 4, 4, 0, 4, BRASS);
            for x in [-3, 3] {
                put(x, 0, 2, x, 0, 4, IRON);
                put(x - 1, -1, 1, x + 1, 1, 1, GOLD);
            }
        }
        Books => {
            for x in [-4, 4] {
                put(x, -1, 0, x, 1, 5, WOOD);
            }
            for z in [0, 3] {
                put(-4, 0, z, 4, 1, z, PLANK);
                for (i, c) in [CLAY, IVORY, BLUE, GREEN, cloth, PLANK, CLAY]
                    .into_iter()
                    .enumerate()
                {
                    let x = i as i32 - 3;
                    put(x, 0, z + 1, x, 1, z + 1 + (i % 3 != 0) as i32, c);
                }
            }
        }
        Bones => {
            for x in [-4, -2, 0, 2, 4] {
                let h = 1 + (x + 4) % 3;
                put(x - 1, 0, 0, x, 1, h, IVORY);
                put(x - 1, -1, h, x, -1, h, IVORY);
                put(x - 1, -1, h, x - 1, -1, h, COAL);
            }
            put(-2, 0, 3, 2, 0, 3, IVORY);
            put(1, 0, 4, 1, 0, 5, IVORY);
        }
        Tomb => {
            put(-4, -1, 0, 4, 1, 0, stone);
            put(-3, -1, 1, 3, 1, 2, stone);
            put(-4, -1, 3, 4, 1, 3, BRASS);
            put(-2, 0, 4, 2, 0, 4, IVORY);
            put(-2, -1, 4, -2, 1, 5, GOLD);
            put(-1, 0, 5, 1, 0, 5, BLUE);
        }
        Eggs | Oysters => {
            for (x, y, h) in [(-3, 0, 2), (0, 0, 3), (3, 0, 2)] {
                put(
                    x - 1,
                    -1,
                    0,
                    x + 1,
                    1,
                    0,
                    if matches!(f, Eggs) { WOOD } else { BLUE },
                );
                if matches!(f, Eggs) {
                    put(x - 1, y, 1, x + 1, 1, h, IVORY);
                    put(x, 0, h + 1, x, 1, h + 1, IVORY);
                } else {
                    put(x - 1, 1, 1, x + 1, 1, 2, stone);
                    put(x, 1, 3, x, 1, 3, IVORY);
                    put(x, -1, 1, x, 0, 1, IVORY);
                }
            }
        }
        Barge | Boat => {
            for x in -5i32..=5 {
                let bow = x.abs() >= 4;
                let y = if bow { 0 } else { 1 };
                put(x, -y, i32::from(bow), x, y, 1 + i32::from(bow), WOOD);
                if bow {
                    put(x, 0, 2, x, 0, 2 + (x.abs() == 5) as i32, BRASS);
                } else {
                    for v in [-1, 1] {
                        put(x, v, 2, x, v, 2, PLANK);
                    }
                }
            }
            if matches!(f, Barge) {
                put(-2, -1, 3, -2, 1, 5, GOLD);
                put(2, -1, 3, 2, 1, 5, GOLD);
                put(-2, -1, 5, 2, 1, 5, cloth);
            } else {
                put(0, 0, 2, 0, 0, 5, WOOD);
                put(1, 0, 3, 2, 0, 4, IVORY);
            }
        }
        Sun | Orrery => {
            put(-3, -1, 0, 3, 1, 0, stone);
            put(0, 0, 1, 0, 0, 2, BRASS);
            for (x, z, width) in [
                (0, 1, 1),
                (0, 5, 1),
                (-2, 2, 0),
                (2, 2, 0),
                (-2, 3, 0),
                (2, 3, 0),
                (-2, 4, 0),
                (2, 4, 0),
            ] {
                put(x - width, 0, z, x + width, 0, z, GOLD);
            }
            put(
                -1,
                -1,
                3,
                1,
                1,
                3,
                if matches!(f, Sun) { GOLD } else { BLUE },
            );
            if matches!(f, Orrery) {
                put(-4, 0, 2, 3, 0, 2, BRASS);
                put(-4, 0, 1, -4, 0, 3, ICE);
                put(3, 0, 3, 4, 0, 3, CLAY);
            } else {
                put(-4, 0, 3, -3, 0, 3, GOLD);
                put(3, 0, 3, 4, 0, 3, GOLD);
            }
        }
        Portal => {
            for x in [-4, 4] {
                put(x - 1, -1, 0, x + 1, 1, 0, stone);
                put(x, -1, 1, x, 1, 4, stone);
                put(x - 1, -1, 4, x + 1, 1, 4, BRASS);
            }
            put(-4, -1, 5, 4, 1, 5, stone);
            put(-1, -1, 5, 1, -1, 5, cloth);
        }
        Beacon | Furnace => {
            let furnace = matches!(f, Furnace);
            put(-3, -1, 0, 3, 1, 0, stone);
            put(-2, -1, 1, 2, 1, 3, stone);
            put(-1, -1, 1, 1, -1, 2, if furnace { CLAY } else { stone });
            put(-3, -1, 3, 3, 1, 3, IRON);
            put(-1, -1, 4, 1, 1, 4, if furnace { IRON } else { CLAY });
            put(0, 0, 5, 0, 0, 5, if furnace { COAL } else { GOLD });
        }
        Hearth => {
            put(-5, -1, 0, 5, 1, 0, stone);
            for x in [-4, 4] {
                put(x, 0, 1, x, 0, 5, IRON);
            }
            put(-4, 0, 5, 4, 0, 5, IRON);
            put(0, 0, 2, 0, 0, 4, IRON);
            put(-1, -1, 2, 1, 1, 2, COAL);
            put(-2, -1, 1, 2, 1, 1, CLAY);
            put(1, -1, 1, 2, -1, 1, GOLD);
        }
        Table => {
            for x in [-4, 4] {
                put(x, -1, 0, x, 1, 1, WOOD);
            }
            put(-5, -1, 2, 5, 1, 2, PLANK);
            put(-3, -1, 3, 3, 1, 3, cloth);
            for x in [-4, -2, 1, 4] {
                put(x, 0, 3, x, 0, 3, IVORY);
            }
            put(0, 0, 3, 0, 0, 5, BRASS);
        }
        Antlers => {
            put(-2, -1, 0, 2, 1, 0, stone);
            put(0, 0, 1, 0, 0, 4, WOOD);
            put(-1, -1, 2, 1, 1, 3, HIDE);
            for d in [-1i32, 1] {
                for k in 1..=4 {
                    put(d * k, 0, 2 + k / 2, d * k, 0, 3 + k / 2, IVORY);
                    if k % 2 == 0 {
                        put(d * k, 0, 4, d * k, 0, 5, IVORY);
                    }
                }
            }
        }
        Cage => {
            put(-4, -1, 0, 4, 1, 0, stone);
            for x in [-4, -2, 0, 2, 4] {
                for y in [-1, 1] {
                    put(x, y, 1, x, y, 4, IRON);
                }
            }
            put(-4, -1, 5, 4, 1, 5, IRON);
            put(0, -1, 2, 0, -1, 2, GOLD);
        }
        Prism | Ore | Glass => {
            for (x, h, c) in [(-3, 3, BLUE), (0, 5, ICE), (3, 4, GREEN)] {
                let c = if matches!(f, Ore) {
                    if x == 0 {
                        IRON
                    } else {
                        BRASS
                    }
                } else {
                    c
                };
                put(x - 1, -1, 0, x + 1, 1, 0, stone);
                if matches!(f, Glass) {
                    put(x, 0, 1, x, 0, 1, BRASS);
                    put(x - 1, 0, 2, x + 1, 1, h - 1, c);
                    put(x, 0, h, x, 0, h, c);
                } else {
                    put(x - 1, -1, 1, x + 1, 1, h - 1, c);
                    put(x, 0, h, x, 0, h, c);
                }
            }
        }
        Sluice => {
            for x in [-4, 4] {
                put(x, -1, 0, x, 1, 5, stone);
            }
            put(-4, 0, 5, 4, 0, 5, WOOD);
            put(-3, 0, 1, 3, 0, 3, PLANK);
            put(0, -1, 2, 0, -1, 5, IRON);
            put(-2, -1, 4, 2, -1, 4, BRASS);
        }
        Cat | Elephant => {
            let elephant = matches!(f, Elephant);
            let skin = if elephant { stone } else { GOLD };
            for x in [-3, 2] {
                for y in [-1, 1] {
                    put(x, y, 0, x, y, 2, skin);
                }
            }
            put(-3, -1, 2, 3, 1, 3, skin);
            put(2, -1, 3, 4, 1, 4, skin);
            put(3, -1, 4, 3, -1, 4, COAL);
            if elephant {
                put(4, -1, 1, 4, 0, 3, skin);
                put(5, -1, 1, 5, 0, 2, IVORY);
                put(2, -1, 4, 2, -1, 5, skin);
            } else {
                put(-4, 0, 3, -4, 0, 5, skin);
                put(-5, 0, 5, -5, 0, 5, skin);
                put(2, -1, 5, 2, -1, 5, skin);
                for x in [-2, 0] {
                    put(x, -1, 3, x, -1, 3, COAL);
                }
            }
        }
        Birds => {
            put(-5, 0, 1, 5, 0, 1, PLANK);
            for x in [-4, 4] {
                put(x, 0, 0, x, 0, 2, WOOD);
            }
            for (x, c) in [(-2, BLUE), (2, cloth)] {
                put(x, -1, 2, x + 1, 1, 3, c);
                put(x + 1, 0, 4, x + 1, 0, 5, c);
                put(x + 2, 0, 4, x + 2, 0, 4, GOLD);
                put(x - 1, 0, 2, x - 1, 0, 2, BRASS);
            }
        }
        Sextant => {
            put(-4, -1, 0, 4, 1, 0, PLANK);
            for x in -3i32..=3 {
                put(x, 0, 1 + x.abs(), x, 0, 1 + x.abs(), BRASS);
            }
            put(-3, 0, 4, 3, 0, 4, BRASS);
            put(0, -1, 2, 0, 0, 5, IRON);
        }
        Gun => {
            for x in [-2, 2] {
                put(x, -1, 0, x, 1, 1, IRON);
            }
            put(-3, -1, 2, 2, 1, 2, PLANK);
            put(-4, 0, 3, 3, 1, 4, IRON);
            put(3, -1, 3, 4, 1, 4, COAL);
            put(-3, -1, 3, -2, -1, 4, BRASS);
        }
        Anchor | Trident => {
            let anchor = matches!(f, Anchor);
            put(-2, -1, 0, 2, 1, 0, stone);
            put(0, 0, 1, 0, 0, 5, if anchor { IRON } else { BRASS });
            if anchor {
                put(-2, 0, 4, 2, 0, 4, IRON);
                for d in [-1, 1] {
                    put(d, 0, 1, d, 0, 1, IRON);
                    put(2 * d, 0, 2, 2 * d, 0, 3, IRON);
                }
            } else {
                put(-3, 0, 3, 3, 0, 3, GOLD);
                for x in [-3, 3] {
                    put(x, 0, 4, x, 0, 5, GOLD);
                }
            }
        }
        Helm => {
            put(-2, -1, 0, 2, 1, 0, WOOD);
            put(0, 0, 1, 0, 1, 4, WOOD);
            for (x, z, w) in [
                (0, 1, 1),
                (0, 5, 1),
                (-2, 2, 0),
                (2, 2, 0),
                (-2, 4, 0),
                (2, 4, 0),
            ] {
                put(x - w, -1, z, x + w, -1, z, PLANK);
            }
            put(-3, -1, 3, 3, -1, 3, PLANK);
            put(0, -1, 3, 0, 0, 3, GOLD);
        }
        Chain => {
            for x in [-4, 4] {
                put(x, -1, 0, x, 1, 4, WOOD);
            }
            for (i, x) in [-3, -1, 1, 3].into_iter().enumerate() {
                let z = if i == 0 || i == 3 { 3 } else { 2 };
                put(x - 1, 0, z, x + 1, 0, z, IRON);
                put(x - 1, 0, z + 2, x + 1, 0, z + 2, IRON);
                for d in [-1, 1] {
                    put(x + d, 0, z + 1, x + d, 0, z + 1, IRON);
                }
            }
        }
        Hammer => {
            put(-3, -1, 0, 3, 1, 0, stone);
            put(-2, 0, 1, -1, 1, 3, WOOD);
            put(-4, -1, 3, 0, 1, 5, IRON);
            put(1, 0, 2, 4, 0, 2, PLANK);
            put(2, -1, 1, 4, 1, 1, IRON);
        }
        Trophy => {
            put(-2, -1, 0, 2, 1, 0, stone);
            put(0, 0, 1, 0, 0, 2, GOLD);
            put(-2, -1, 3, 2, 1, 4, BRASS);
            put(-1, 0, 4, 1, 0, 4, COAL);
            for d in [-1, 1] {
                put(d * 3, 0, 3, d * 3, 0, 5, GOLD);
                put(d * 2, 0, 5, d * 2, 0, 5, GOLD);
            }
        }
    }
}
const HIDE: Block = [151, 100, 62, 1];

/// Use a full encounter space, preferably a larger room near the middle. A
/// wing's landmarks are encountered while exploring rather than hidden behind
/// the guardian gate. Settlements devote a real quarter to their landmarks.
pub(super) fn featured(site: usize, variant: usize, room: usize) -> bool {
    let (chapter, slot) = (site / 3, site % 3);
    if super::super::village(chapter, slot, variant) {
        return false;
    }
    let count = super::super::room_count(chapter, slot);
    let preferred = (count / 2 + variant % 2).min(count - 2);
    (1..count - 1).min_by_key(|&r| {
        (
            super::super::guard_count(chapter, slot, r) < 8,
            r.abs_diff(preferred),
        )
    }) == Some(room)
}

pub(super) fn furnish(
    b: &mut Builder<'_>,
    site: usize,
    variant: usize,
    c: [i32; 3],
    r: [i32; 2],
    doors: [bool; 4],
    space: &FurnishingSpace,
) {
    let (lead, companion) = ROOMS[site][variant];
    for (i, form) in [lead, companion].into_iter().enumerate() {
        let object = Object::Built(Joinery::Landmark(form));
        'found: for turn in 0..4 {
            let side = (site + variant + 2 * i + turn) % 4;
            let yaw = (side as i32 + 1) % 4;
            let tangent = r[1 - side % 2];
            let half = (object.size()[0] as i32) / 2;
            let end = tangent - half - 1;
            for along in [tangent - 8, 8 - tangent, 0]
                .into_iter()
                .chain((-end..=end).rev())
            {
                if doors[side] && along.abs() < half + space.door_radius {
                    continue;
                }
                let normal = space.shape.wall_depth(r, side, along);
                for depth in [2, 3, 4] {
                    let [dx, dy] = rot(along, -normal + depth, yaw);
                    let position = [c[0] + dx, c[1] + dy, c[2] + 1];
                    if fits(b, position, object, yaw, space) {
                        install(b, position, object, yaw, site);
                        break 'found;
                    }
                }
            }
        }
    }
}

/// The working floor connects the opposite fittings. These flush markings
/// still identify the place from the room's entrance or directly overhead.
pub(super) fn paving(b: &mut Builder<'_>, site: usize, variant: usize, [cx, cy, z]: [i32; 3]) {
    let lead = ROOMS[site][variant].0;
    for x in -13i32..=13 {
        for y in -10i32..=10 {
            let (a, d) = (x.abs(), y.abs());
            let ink = match lead {
                Archery | Ballista | Gun => {
                    let r = (a - 7).pow(2) + y * y;
                    if (8..=14).contains(&r) {
                        Some(IVORY)
                    } else if r <= 2 {
                        Some(CLAY)
                    } else if d == 8 && a < 12 {
                        Some(PLANK)
                    } else {
                        None
                    }
                }
                Cart | Wheel | Hoist | Hammer | Capstan | Chain | Sluice => {
                    if (x == -3 || x == 3) && d < 10 {
                        Some(IRON)
                    } else if y.rem_euclid(4) == 0 && a < 6 {
                        Some(WOOD)
                    } else {
                        None
                    }
                }
                Barge | Anchor | Trident | Oysters | Fountain | Boat => {
                    let wave = (x.rem_euclid(8) - 4).abs() / 2;
                    if [-6, 0, 6].into_iter().any(|o| y == o + wave) && a < 12 {
                        Some(BLUE)
                    } else if d == 9 && a < 12 {
                        Some(IVORY)
                    } else {
                        None
                    }
                }
                Cage | Bones | Tomb | Eggs | Ore | Glass | Prism => {
                    if a + d == 10 || a + d == 6 {
                        Some(b.t.trim)
                    } else if (a == 4 || a == 9) && d < 6 {
                        Some(if site < 6 { GOLD } else { ICE })
                    } else {
                        None
                    }
                }
                Table | Hearth | Drum | Bales | Scales | Books | Organ => {
                    if a == 5 && d < 10 || d == 9 && a <= 5 {
                        Some(IVORY)
                    } else if a < 5 && d <= 8 {
                        Some(if (x - y).rem_euclid(5) == 0 {
                            b.t.accent
                        } else {
                            CLAY
                        })
                    } else {
                        None
                    }
                }
                _ => {
                    let ring = x * x + y * y;
                    if (42..=52).contains(&ring)
                        || (a == d || a == 0 || d == 0) && (7..=10).contains(&(a + d))
                    {
                        Some(GOLD)
                    } else if a + d <= 3 {
                        Some(b.t.accent)
                    } else {
                        None
                    }
                }
            };
            if let Some(ink) = ink {
                let [dx, dy] = rot(x, y, variant as i32);
                super::scenes::face(b, [cx + dx, cy + dy, z], ink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_landmark_fits_its_placement_and_each_layout_has_a_signature_room() {
        for (site, choices) in ROOMS.iter().enumerate() {
            for (v, &(a, b)) in choices.iter().enumerate() {
                let chapter = site / 3;
                let slot = site % 3;
                let expected = usize::from(!super::super::super::village(chapter, slot, v));
                assert_eq!(
                    (0..super::super::super::room_count(chapter, slot))
                        .filter(|&i| featured(site, v, i))
                        .count(),
                    expected
                );
                for f in [a, b] {
                    let mut pieces = 0;
                    build(
                        f,
                        &mut |ax, ay, az, bx, by, bz, _| {
                            assert!(
                                ax >= -5
                                    && ax <= bx
                                    && bx <= 5
                                    && ay >= -1
                                    && ay <= by
                                    && by <= 1
                                    && az >= 0
                                    && az <= bz
                                    && bz <= 5,
                                "layout {site}/{v}, piece [{ax},{ay},{az}] to [{bx},{by},{bz}]"
                            );
                            pieces += 1;
                        },
                        IRON,
                        GOLD,
                    );
                    assert!(pieces >= 4);
                }
            }
        }
    }
}
