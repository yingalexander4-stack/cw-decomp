//! Creatures attached to the campaign. Their IDs lie outside the native zone-spawn range.
//! They do not occupy positions in the Alpha save file's indexed spawn table.

use crate::World;
use crate::campaign::{CHAPTERS, SEED};
use crate::zone::{Spawn, SpawnAi, Zone, set_block};

pub const BOSS_NAMES: [&str; 6] = ["Troll", "Rock Golem", "Yeti", "Saurian", "Spitter", "Ember Golem"];
const BOSS_TYPES: [i32; 6] = [0x6c, 0x6f, 0x72, 0x77, 0x56, 0x70];
const BOSS_BASE: i64 = 0x4357_424f_5353_0000;
const KEEPER_BASE: i64 = 0x4357_4b45_4550_0000;

pub const fn boss_id(chapter: usize) -> i64 {
    BOSS_BASE + chapter as i64
}

pub const fn keeper_id(chapter: usize) -> i64 {
    KEEPER_BASE + chapter as i64
}

fn native_keeper(zone: &Zone, hub: [i32; 2]) -> Option<[i32; 2]> {
    zone.spawns
        .iter()
        .filter(|s| s.f28 == 3 && s.f30 as u8 == 0x84)
        .map(|s| [(s.x >> 16) as i32, (s.y >> 16) as i32])
        .min_by_key(|p| (p[0] - hub[0]).pow(2) + (p[1] - hub[1]).pow(2))
}

pub fn hub_position(world: &World, chapter: usize) -> [i32; 2] {
    let hub = CHAPTERS[chapter].hub;
    world
        .zone(hub[0] >> 8, hub[1] >> 8)
        .and_then(|z| native_keeper(z, hub))
        .unwrap_or(hub)
}

/// Give a flooded encounter site a timber landing slightly above sea level. Terrestrial
/// sites and natural innkeepers already have a floor. The nearest edge is one block
/// above the water so even a character without climbing or a boat can get onto it.
pub(crate) fn build_landings(world: &World, zone: &mut Zone) {
    if world.seeds.seed() != SEED {
        return;
    }
    for ch in &CHAPTERS {
        for (p, half, hub) in [(ch.hub, 4, true), (ch.arena, 14, false)] {
            if !zone.contains(p[0], p[1]) || zone.top(p[0], p[1]) > 1 || (hub && native_keeper(zone, p).is_some()) {
                continue;
            }
            for x in p[0] - half..=p[0] + half {
                for y in p[1] - half..=p[1] + half {
                    if !zone.contains(x, y) {
                        continue;
                    }
                    let wood = if (x - p[0]) % 3 == 0 {
                        [115, 79, 49, 1]
                    } else {
                        [150, 111, 67, 1]
                    };
                    set_block(world, zone, x, y, 1, wood);
                }
            }
        }
    }
}

/// Locate a walkable floor close to the ground, including the space under trees.
fn feet(zone: &Zone, [x, y]: [i32; 2]) -> [i64; 3] {
    let col = zone.column(x, y);
    let top = zone.top(x, y);
    let solid = |z| !matches!(zone.block(x, y, z)[3] & 31, 0 | 2);
    let z = (col.height.max(1)..=top)
        .find(|&z| solid(z - 1) && (0..8).all(|i| !solid(z + i)))
        .unwrap_or(top)
        .max(1);
    [
        (i64::from(x) << 16) + 32768,
        (i64::from(y) << 16) + 32768,
        i64::from(z) << 16,
    ]
}

/// Called for a candidate whose zone and radius are already active. Prefer the native
/// innkeeper when present. Hold the generator's random stream fixed across all respawns.
pub fn make_spawn(world: &mut World, chapter: usize, boss: bool) -> Option<Spawn> {
    if world.seeds.seed() != SEED {
        return None;
    }
    let ch = CHAPTERS.get(chapter)?;
    let p = if boss { ch.arena } else { ch.hub };
    let zone = world.zone(p[0] >> 8, p[1] >> 8)?;
    if !boss && native_keeper(zone, p).is_some() {
        return None;
    }
    let [x, y, z] = feet(zone, p);
    let id = if boss { boss_id(chapter) } else { keeper_id(chapter) };
    let radius_sq = Spawn::NEW.radius.powi(2);
    if !world.players.iter().any(|player| {
        let delta = std::array::from_fn::<_, 3, _>(|i| (player.pos[i] - [x, y, z][i]) as f32 / 65536.0);
        delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2] < radius_sq
    }) {
        return None;
    }
    let mut s = Spawn {
        x,
        y,
        z,
        ai: Some(SpawnAi::Sentry { path: vec![[x, y, z]] }),
        ..Spawn::NEW
    };
    s.f38[4] = id as u32;
    s.f38[5] = (id >> 32) as u32;
    let rng = world.rng;
    world.rng.seed((id ^ (id >> 32)) as u32);
    if boss {
        s.entity_type = BOSS_TYPES[chapter];
        s.level = ch.boss_level;
        s.appearance.flags |= 0x200;
    } else {
        s.entity_type = 2;
        s.f28 = 3;
        s.f30 = 0x84;
        s.level = ch.dungeons[0].level;
    }
    world.init_appearance(&mut s);
    world.init_creature(&mut s);
    if boss {
        // Species vary from 100 to 10,000 base HP. Use one encounter health and attack
        // budget scaled by the ordinary level curve, retaining each species' skill set.
        s.f_f58 = 850.0;
        // A golem strikes with bare stone hands; it gets neither a weapon's power
        // nor the creature-attack multiplier that a Saurian or Spitter has.
        s.f_f60 = if matches!(s.entity_type, 0x6f | 0x70) { 7.0 } else { 4.0 };
        s.f_f64 = 2.0;
        s.f_f68 = 2.0;
        s.appearance.flags &= !(0x1000 | 0x2000);
    }
    world.rng = rng;
    Some(s)
}
