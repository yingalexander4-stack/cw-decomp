//! Rooftop features on the grassland garrisons. They seat on the actual roof
//! pitch, keeping the clerestory and the fighting floor below clear.
use super::{Builder, Roof, shade};
use crate::surface::Finish::{Ashlar, Iron, Planks};

impl Builder<'_> {
    pub(super) fn crown_garrison(
        &mut self,
        slot: usize,
        room: usize,
        center: [i32; 2],
        half: [i32; 2],
        eaves: i32,
        roof: Roof,
    ) {
        let [x, y] = center;
        let [w, l] = half;
        let t = self.t;
        match roof {
            Roof::Gable => {
                let ridge = eaves + w / 2;
                let shingle = if slot == 2 { Iron } else { Planks };
                // A weathercap runs along the ridge. The roof overhangs the
                // side walls; tie-beam ends are visible beneath the eaves.
                self.slab(
                    [x, y - l, ridge + 1],
                    [x, y + l, ridge + 1],
                    shingle.apply(shade(t.accent, 11)),
                );
                for side in [-1, 1] {
                    let edge = x + side * (w + 1);
                    self.slab(
                        [edge, y - l, eaves],
                        [edge, y + l, eaves],
                        shingle.apply(shade(t.accent, -12)),
                    );
                    for offset in (-l + 3..l - 1).step_by(6) {
                        self.put(edge, y + offset, eaves - 1, Planks.apply(t.wall));
                    }
                }
                if slot < 2 {
                    // The open-sided ridge louvre lets smoke out of a timber
                    // watch house. Posts fit the slope and carry a hipped cap.
                    for dx in -3i32..=3 {
                        for dy in -5i32..=5 {
                            let xx = x + dx;
                            let yy = y + dy + l / 3;
                            let surface = eaves + (w - dx.abs()) / 2;
                            if dx.abs() == 2 && dy.abs() == 4 {
                                self.slab(
                                    [xx, yy, surface + 1],
                                    [xx, yy, ridge + 4],
                                    Planks.apply(t.trim),
                                );
                            }
                            let pitch = (3 - dx.abs()).min(5 - dy.abs());
                            self.put(xx, yy, ridge + 5 + pitch, shingle.apply(t.accent));
                        }
                    }
                } else {
                    // A stack is bonded to the downslope roof. The flue remains
                    // physically hollow under a cap supported on two cheeks.
                    let foot = x + w / 2;
                    let cy = y - l / 3;
                    for dx in -2i32..=2 {
                        for dy in -2i32..=2 {
                            let xx = foot + dx;
                            let yy = cy + dy;
                            let roof_z = eaves + (w - (xx - x).abs()) / 2;
                            if dx.abs() == 2 || dy.abs() == 2 {
                                self.slab(
                                    [xx, yy, roof_z + 1],
                                    [xx, yy, ridge + 2],
                                    Ashlar.apply(t.wall),
                                );
                                self.put(xx, yy, ridge + 3, Ashlar.apply(t.trim));
                                if dy.abs() == 2 {
                                    self.put(xx, yy, ridge + 4, Ashlar.apply(t.wall));
                                }
                            }
                        }
                    }
                    self.slab(
                        [foot - 3, cy - 3, ridge + 5],
                        [foot + 3, cy + 3, ridge + 5],
                        Ashlar.apply(t.trim),
                    );
                }
            }
            Roof::Battlement => {
                // A crenellated walk surrounds either a stairhead or a roof lantern.
                // Both rise behind the parapet and leave a continuous clear walk.
                for side in [-1, 1] {
                    for dx in -w..=w {
                        self.put(x + dx, y + side * l, eaves + 1, Ashlar.apply(t.trim));
                    }
                    for dy in -l..=l {
                        self.put(x + side * w, y + dy, eaves + 1, Ashlar.apply(t.trim));
                    }
                }
                let ox = x + if room % 2 == 0 { -w / 3 } else { w / 3 };
                let oy = y + l / 3;
                for dx in -6i32..=6 {
                    for dy in -8i32..=8 {
                        let wall = dx.abs() == 5 || dy.abs() == 7;
                        let pitch = (6 - dx.abs()).min(8 - dy.abs());
                        if dx.abs() <= 5 && dy.abs() <= 7 && wall {
                            for h in 1..=6 {
                                let door = dy == -7 && dx.abs() <= 2 && h <= 5;
                                let slit = dx.abs() == 5
                                    && dy.abs() <= 4
                                    && dy % 3 != 0
                                    && (3..=4).contains(&h);
                                if !door && !slit {
                                    self.put(ox + dx, oy + dy, eaves + h, Ashlar.apply(t.wall));
                                }
                            }
                        }
                        self.put(
                            ox + dx,
                            oy + dy,
                            eaves + 7 + pitch,
                            Iron.apply(shade(t.accent, -8)),
                        );
                    }
                }
            }
            Roof::Court => {}
        }
    }
}
