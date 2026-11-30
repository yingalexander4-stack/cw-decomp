//! Desert chapels and inhabited ledges follow the encounter plan.
use super::{Builder, SAND, SHALE, extent, relief, shade, stand};
use crate::campaign_dungeon::{
    gate,
    halls::{Hall, RoomShape, enclosed},
    terrain_surface,
};
pub(super) fn landscape(b: &mut Builder<'_>) {
    let [w, h] = extent(3);
    for x in -w..=w {
        for y in -h..=h {
            // A dry river cuts below the sandstone stands; the east/south bank rises in strata.
            let river = (x + 7 + y / 4 + (y as f32 * 0.064).sin().mul_add(8., 0.) as i32).abs();
            let cliff = (14 + (x + 19).div_euclid(3) + (y + 20).div_euclid(5)).clamp(0, 38);
            let natural = if river < 9 {
                -5 + river / 3
            } else {
                (cliff + relief(x, y) / 2) / 3 * 3
            };
            // The ledges follow the rock. Only the final hall links carve a
            // walking route, so no abandoned switchback is stamped into the wadi.
            let approach = ((y + h).max(0) as f32 / 14.).min(1.);
            let height = (natural as f32 * approach).round() as i32;
            stand(
                b,
                x,
                y,
                height,
                if river < 7 {
                    SHALE
                } else {
                    shade(SAND, (height % 6 * 2) as i16)
                },
            );
            if height > 8 && (height + 1).rem_euclid(6) < 3 {
                b.put(x, y, height - 2, SHALE);
            }
        }
    }
}

/// Retaining walls carry the inhabited ledges down to bedrock. A return in
/// an L-shaped cloister leaves the wadi visible through its missing corner.
pub(in crate::campaign_dungeon) fn terraces(b: &mut Builder<'_>, halls: &[Hall]) {
    for (room, h) in halls.iter().enumerate() {
        let [cx, cy, z] = h.center;
        let shape = RoomShape::at(3, 3, room);
        for dx in -h.radii[0]..=h.radii[0] {
            for dy in -h.radii[1]..=h.radii[1] {
                if !shape.contains(h.radii, dx, dy) {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                let bed = terrain_surface(b.zone, b.x + x, b.y + y) - b.floor;
                b.grade(x, y, b.floor + z, b.t.wall);
                for level in bed + 1..z {
                    let course = if (level + dx.div_euclid(9)).rem_euclid(5) == 0 {
                        SHALE
                    } else {
                        b.t.wall
                    };
                    b.put(x, y, level, course);
                }
            }
        }
    }
}

/// Vaults, clerestories and the prior's bell tower stand over the actual halls.
/// Roof beams stay above the camera even where a gallery joins an uphill door.
pub(in crate::campaign_dungeon) fn chapels(b: &mut Builder<'_>, halls: &[Hall]) {
    use crate::surface::Finish;
    let stone = Finish::Sandstone.apply(b.t.wall);
    let cornice = Finish::Sandstone.apply(b.t.trim);
    for (room, h) in halls.iter().enumerate() {
        if !enclosed(3, 3, room) {
            continue;
        }
        let [cx, cy, z] = h.center;
        let [rx, ry] = h.radii;
        let shape = RoomShape::at(3, 3, room);
        let boss = room + 1 == halls.len();
        let axis = usize::from(ry < rx);
        let eave = if boss { 18 } else { 13 };
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                if !shape.contains(h.radii, dx, dy) {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                let roof = eave + (h.radii[axis] - [dx, dy][axis].abs()) / 4;
                if !shape.interior(h.radii, dx, dy) {
                    let face = gate::face(dx * ry, dy * rx);
                    let along = if face % 2 == 0 { dy } else { dx };
                    for dz in if boss { 11 } else { 9 }..=roof {
                        if h.doors[face] && along.abs() <= 6 && dz <= 10 {
                            continue;
                        }
                        if (eave - 2..eave).contains(&dz) && along.rem_euclid(9) < 2 {
                            continue;
                        }
                        b.put(x, y, z + dz, if dz == eave { cornice } else { stone });
                    }
                }
                b.put(x, y, z + roof, cornice);
            }
        }
        if boss {
            let base = z + eave + h.radii[axis] / 4;
            for sx in [-4, 4] {
                for sy in [-4, 4] {
                    b.slab(
                        [cx + sx - 1, cy + sy - 1, base],
                        [cx + sx + 1, cy + sy + 1, base + 9],
                        stone,
                    );
                }
            }
            b.slab(
                [cx - 6, cy - 6, base + 10],
                [cx + 6, cy + 6, base + 11],
                cornice,
            );
            b.slab(
                [cx - 2, cy - 2, base + 4],
                [cx + 2, cy + 2, base + 6],
                [154, 110, 57, 1],
            );
            b.slab([cx, cy, base + 7], [cx, cy, base + 10], SHALE);
        }
    }
}
