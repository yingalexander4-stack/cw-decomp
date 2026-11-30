//! The forest fort's timber stockade and the royal castle's curtain and gate.
use super::{Builder, shade};
use crate::surface::Finish;

impl Builder<'_> {
    pub(super) fn curtain_wall(&mut self, size: [i32; 2], timber: bool) {
        let finish = if timber {
            Finish::Planks
        } else {
            Finish::Ashlar
        };
        let wall = finish.apply(self.t.wall);
        let trim = finish.apply(self.t.trim);
        for axis in 0..2 {
            for sign in [-1, 1] {
                let end = size[axis];
                for k in -end..=end {
                    if axis == 0 && sign < 0 && k.abs() < 7 {
                        continue;
                    }
                    // Positive depth goes out from the curtain.
                    let point = |depth, z| {
                        let side = sign * (size[1 - axis] + depth);
                        if axis == 0 {
                            [k, side, z]
                        } else {
                            [side, k, z]
                        }
                    };
                    let mut course = |depth, bottom, top, material| {
                        self.slab(point(depth, bottom), point(depth, top), material);
                    };
                    if timber {
                        let post = k.rem_euclid(3);
                        let high = [9, 11, 10][post as usize] + k.div_euclid(3).rem_euclid(2);
                        course(0, 1, high, if post == 0 { trim } else { wall });
                        // The half-round faces of the logs project beyond their seams.
                        if post == 1 {
                            course(1, 0, high - 1, wall);
                        }
                        for z in [3, 7] {
                            course(-1, z, z, trim);
                        }
                        if k.rem_euclid(16) == 8 {
                            self.beam(point(-3, 1), point(-1, 7), 0, trim);
                        }
                    } else {
                        let merlon = k.rem_euclid(6) < 3;
                        let joint = (k.abs() % 20 - 10).abs();
                        // A two-block curtain supports the walk and its parapet.
                        for depth in [-1, 0] {
                            course(depth, 1, 9, wall);
                        }
                        for depth in -3..=0 {
                            course(depth, 10, 10, trim);
                        }
                        course(0, 11, if merlon { 14 } else { 11 }, wall);
                        if merlon {
                            course(1, 14, 14, trim);
                        }
                        if joint <= 1 {
                            course(1, -1, 9, wall);
                            course(2, -2, 5, wall);
                            course(3, -2, 2, trim);
                            course(2, 5, 5, trim);
                            for depth in [-2, -1] {
                                course(depth, 8, 9, wall);
                            }
                        }
                    }
                }
            }
        }
    }

    pub(super) fn gatehouse_entrance(&mut self, h: i32, timber: bool) {
        let finish = if timber {
            Finish::Planks
        } else {
            Finish::Ashlar
        };
        let ring = finish.apply(self.t.trim);
        let infill = finish.apply(self.t.wall);
        let iron = Finish::Iron.apply(shade(self.t.wall, -37));
        for x in -8i32..=8 {
            let d = x.abs();
            if timber {
                // The tie beam runs through both posts. Paired knees support it.
                self.slab([x, -h - 1, 11], [x, -h + 2, 13], infill);
                if d >= 7 {
                    self.slab([x, -h - 1, 0], [x, -h + 2, 14], ring);
                } else if d >= 4 {
                    self.slab([x, -h - 1, 14 - d], [x, -h - 1, 15 - d], ring);
                }
            } else {
                let spring = match d {
                    0..=1 => 12,
                    2..=3 => 11,
                    4 => 10,
                    5 => 9,
                    _ => 8,
                };
                self.slab([x, -h, spring], [x, -h + 3, 15], infill);
                self.slab([x, -h - 1, spring], [x, -h - 1, spring + 1], ring);
                if d >= 7 {
                    self.slab([x, -h - 1, -1], [x, -h + 2, 8], ring);
                }
                // The raised portcullis is visible just behind the arch.
                if x % 2 == 0 {
                    self.slab([x, -h + 2, spring - 1], [x, -h + 2, spring], iron);
                }
                self.slab([x, -h - 1, 15], [x, -h, 15], ring);
                if x.rem_euclid(6) < 3 {
                    self.slab([x, -h, 16], [x, -h, 18], infill);
                }
            }
        }
        // Torches mounted on the gateposts light faces on arrival. Register the
        // pair before lighting the route so it doesn't suspend a lamp in the arch.
        for side in [-1, 1] {
            self.put(side * 7, -h + 1, 4, self.t.light);
            self.emitter(
                [side * 6, -h + 1, 4],
                0x36,
                0.0,
                if side > 0 { 90.0 } else { 270.0 },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{World, campaign};

    #[test]
    fn generated_fort_and_castle_gates_keep_the_processional_lane_clear() {
        for (seed, slot, half) in [(6, 1, 107), (26879, 2, 109)] {
            let dungeon = campaign::chapters(seed)[0].dungeons[slot];
            assert_eq!(dungeon.variant, 0);
            let [x, y] = dungeon.center();
            let mut world = World::new(seed);
            world.generate_zone(dungeon.zone[0], dungeon.zone[1]);
            let zone = world.zone(dungeon.zone[0], dungeon.zone[1]).unwrap();
            let ([_, cy, court_floor], [_, ry]) =
                zone.campaign_site.as_ref().unwrap().room_bounds(0).unwrap();
            let [entry_x, entry_y] = dungeon.entrance();
            let gate_y = y - half;
            let mut floor = (crate::campaign_dungeon::arrival(zone, &dungeon)[2] >> 16) as i32 - 1;
            let mut gate_floor = None;
            // Follow the carriageway from its signed approach into the first
            // court. Each full-width tread must support nine columns with seven
            // clear blocks overhead, with at most a one-block rise or fall.
            for row in entry_y..=cy - ry + 3 {
                floor = (floor - 1..=floor + 1)
                    .find(|&tread| {
                        (entry_x - 4..=entry_x + 4).all(|px| {
                            !matches!(zone.block(px, row, tread)[3] & 31, 0 | 2)
                                && (1..=7).all(|dz| zone.block(px, row, tread + dz)[3] & 31 == 0)
                        })
                    })
                    .unwrap_or_else(|| panic!("{}: obstructed carriageway at {}", dungeon.name, row - y));
                if row == gate_y {
                    gate_floor = Some(floor);
                }
            }
            assert_eq!(floor, court_floor, "carriageway must reach the first court");
            if slot == 2 {
                let gate_floor = gate_floor.expect("the approach must pass through the gatehouse");
                let block = |dx, dy, dz| zone.block(x + dx, gate_y + dy, gate_floor + dz);
                // Beyond the eastern range the former curtain line is open ground.
                for dy in [-40, 0, 40] {
                    assert_eq!(zone.block(x + 116, y + dy, court_floor + 8)[3] & 31, 0);
                }
                // Stepped stone voussoirs around the open throat and the iron
                // portcullis behind it stay visible above the carriageway.
                assert_eq!(block(0, -1, 12)[3] & 31, Finish::Ashlar as u8);
                assert_eq!(block(0, 2, 11)[3] & 31, Finish::Iron as u8);
                assert_eq!(block(0, -1, 10)[3] & 31, 0);
                assert_ne!(block(4, -1, 10)[3] & 31, 0);
            }
        }
    }
}
