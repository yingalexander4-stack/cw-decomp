//! Creatures attached to the campaign. Their IDs lie outside the native zone-spawn range.
//! They do not occupy positions in the Alpha save file's indexed spawn table.

use crate::World;
use crate::campaign::chapters;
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
    let hub = chapters(world.seeds.seed())[chapter].hub;
    world
        .zone(hub[0] >> 8, hub[1] >> 8)
        .and_then(|z| native_keeper(z, hub).or(z.campaign_inn))
        .unwrap_or(hub)
}

/// Choose the nearest free building plot in this zone. Use the generated house and
/// furniture footprints so a roadside inn never cuts through the native town.
fn vacant_plot(zone: &Zone, [hx, hy]: [i32; 2]) -> Option<[i32; 2]> {
    let x0 = zone.x * 256;
    let y0 = zone.y * 256;
    let mut best = None;
    for x in (x0 + 12..x0 + 244).step_by(8) {
        for y in (y0 + 12..y0 + 244).step_by(8) {
            let distance = (x - hx).pow(2) + (y - hy).pow(2);
            if best.is_some_and(|(d, _)| d <= distance) { continue; }
            let near = |xx: i64, yy: i64| {
                (((xx >> 16) as i32 - x).abs() <= 10) && (((yy >> 16) as i32 - y).abs() <= 10)
            };
            if zone.houses.iter().any(|h| {
                (h.pos[0] - 10..=h.pos[0] + 13 * h.dim_x() + 10).contains(&x)
                    && (h.pos[1] - 10..=h.pos[1] + 13 * h.dim_y() + 10).contains(&y)
            }) || zone.statics.iter().any(|s| near(s.x, s.y)) || zone.props.iter().any(|p| near(p.x, p.y)) {
                continue;
            }
            best = Some((distance, [x, y]));
        }
    }
    best.map(|(_, p)| p)
}

/// The terrain pass can leave air above a street in the column, or water above the
/// seabed. Both are empty space for a platform.
fn surface(zone: &Zone, x: i32, y: i32) -> i32 {
    let c = zone.column(x, y);
    c.height + c.blocks.iter().rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8)).map_or(0, |i| i as i32 + 1)
}

fn pave(zone: &mut Zone, x: i32, y: i32, floor: i32, cap: [u8; 4]) {
    let c = zone.column_mut(x, y);
    c.height = c.height.min(floor);
    let count = (floor - c.height + 1) as usize;
    c.blocks.resize(count, [115, 99, 79, 1]);
    c.blocks[count - 1] = cap;
}

fn roadside_inn(world: &World, zone: &mut Zone, [x, y]: [i32; 2], chapter: usize) {
    const TILES: [[u8; 4]; 6] = [
        [125, 61, 45, 1], [179, 115, 54, 1], [77, 104, 125, 1],
        [64, 100, 64, 1], [49, 100, 131, 1], [94, 73, 68, 1],
    ];
    let floor = (surface(zone, x, y) - 1).max(1);
    let timber = [104, 74, 48, 1];
    for dx in -10i32..=10 {
        for dy in -10i32..=10 {
            let edge = (dx.abs() - 6).max(dy.abs() - 6).max(0);
            let ground = surface(zone, x + dx, y + dy) - 1;
            let target = ground.clamp(floor - edge, floor + edge);
            if edge == 0 || target != ground {
                let material = if edge == 0 { [164, 132, 90, 1] } else { [125, 112, 88, 1] };
                pave(zone, x + dx, y + dy, target, material);
            }
            if dx.abs() > 6 || !(-3..=6).contains(&dy) { continue; }
            // An open porch faces the road. Tall posts support pitched roof tiles,
            // with a counter and contrasting plaster along the two back corners.
            let roof = floor + 8 + (6 - dx.abs()) / 2;
            set_block(world, zone, x + dx, y + dy, roof, TILES[chapter]);
            if dx.abs() == 5 && matches!(dy, -2 | 5) {
                for z in floor + 1..roof {
                    set_block(world, zone, x + dx, y + dy, z, timber);
                }
            }
            if dy == 5 && dx.abs() < 5 {
                for z in floor + 1..roof {
                    let beam = dx == 0 || z == floor + 5;
                    set_block(world, zone, x + dx, y + dy, z, if beam { timber } else { [206, 180, 138, 1] });
                }
            }
            if dy == 1 && dx.abs() < 3 {
                set_block(world, zone, x + dx, y + dy, floor + 1, timber);
                set_block(world, zone, x + dx, y + dy, floor + 2, timber);
            }
        }
    }
    zone.campaign_inn = Some([x, y - 4]);
}

/// Native ground around these small quest clearings stays wooded. The combat
/// floor and inn porch must also be clear of crowns rooted outside the plot.
pub(crate) fn landing_zone(seed: i32, zone: &Zone) -> bool {
    chapters(seed).iter().any(|ch| [ch.hub, ch.arena].iter().any(|&[x, y]| zone.contains(x, y)))
}

pub(crate) enum Landing {
    Inn { plot: [i32; 2], chapter: usize },
    Arena([i32; 2]),
}

impl Landing {
    pub(crate) fn reserves(&self, x: i32, y: i32) -> bool {
        let (center, radius) = match self {
            Self::Inn { plot, .. } => (*plot, 6),
            Self::Arena(center) => (*center, 10),
        };
        (x - center[0]).abs().max((y - center[1]).abs()) <= radius
    }
}

pub(crate) fn landings(world: &World, zone: &Zone) -> Vec<Landing> {
    let mut plans = Vec::new();
    for (chapter, ch) in chapters(world.seeds.seed()).iter().enumerate() {
        if zone.contains(ch.hub[0], ch.hub[1]) && native_keeper(zone, ch.hub).is_none()
            && let Some(plot) = vacant_plot(zone, ch.hub)
        {
            plans.push(Landing::Inn { plot, chapter });
        }
        if zone.contains(ch.arena[0], ch.arena[1]) {
            plans.push(Landing::Arena(ch.arena));
        }
    }
    plans
}

pub(crate) fn build_landings(world: &World, zone: &mut Zone, plans: &[Landing]) {
    for plan in plans {
        let [x, y] = match *plan {
            Landing::Inn { plot, chapter } => {
                roadside_inn(world, zone, plot, chapter);
                continue;
            }
            Landing::Arena(center) => center,
        };
        // On dry, gently graded open ground the boss fights on the original terrain.
        // An offshore arena instead gets a pier; mountain and lava arenas get stone.
        let ground = surface(zone, x, y) - 1;
        let floor = ground.max(1);
        for dx in -20i32..=20 {
            for dy in -20i32..=20 {
                if !zone.contains(x + dx, y + dy) { continue; }
                let here = surface(zone, x + dx, y + dy) - 1;
                let margin = (dx.abs().max(dy.abs()) - 10).max(0);
                let elevation = here.clamp(floor - margin, floor + margin);
                let occupied = zone.column(x + dx, y + dy).blocks.iter().rev()
                    .find(|b| !matches!(b[3] & 31, 0 | 2))
                    .is_some_and(|b| matches!(b[3] & 31, 7 | 8 | 12));
                if elevation != here || (margin == 0 && occupied) {
                    let cap = if ground < 1 { [139, 100, 63, 1] } else { [126, 120, 105, 1] };
                    pave(zone, x + dx, y + dy, elevation, cap);
                }
            }
        }
    }
}

/// Both the roadside counter and the arena are open to the sky. A cave
/// beneath the arena is a valid air pocket but cannot serve as the boss floor.
fn feet(zone: &Zone, [x, y]: [i32; 2]) -> [i64; 3] {
    let z = surface(zone, x, y).max(1);
    [
        (i64::from(x) << 16) + 32768,
        (i64::from(y) << 16) + 32768,
        i64::from(z) << 16,
    ]
}

/// Called for a candidate whose zone and radius are already active. Prefer the native
/// innkeeper when present. Hold the generator's random stream fixed across all respawns.
pub fn make_spawn(world: &mut World, chapter: usize, boss: bool) -> Option<Spawn> {
    if !world.campaign_terrain {
        return None;
    }
    let route = chapters(world.seeds.seed());
    let ch = route.get(chapter)?;
    let p = if boss { ch.arena } else { ch.hub };
    let zone = world.zone(p[0] >> 8, p[1] >> 8)?;
    if !boss && native_keeper(zone, p).is_some() {
        return None;
    }
    let p = if boss { p } else { zone.campaign_inn.unwrap_or(p) };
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
