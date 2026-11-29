//! Houses on the outer streets. The roof, frames and threshold belong to their
//! particular lot and can be built from either side of a native zone boundary.
use super::{Block, Outskirts, shade};
use crate::surface::Finish;

#[derive(Clone, Copy)]
struct Wall {
    center: [i32; 2],
    normal: [i32; 2],
}

impl Wall {
    /// Along the wall and outward from its face.
    fn point(self, along: i32, out: i32) -> [i32; 2] {
        let [dx, dy] = self.normal;
        [
            self.center[0] + dy * along + dx * out,
            self.center[1] - dx * along + dy * out,
        ]
    }

    fn course(self, b: &mut Outskirts<'_>, ends: [i32; 2], out: i32, levels: [i32; 2], mat: Block) {
        let [x1, y1] = self.point(ends[0], out);
        let [x2, y2] = self.point(ends[1], out);
        b.slab([x1, y1, levels[0]], [x2, y2, levels[1]], mat);
    }
}

const TIMBER: Block = [91, 70, 56, Finish::Planks as u8];

impl Outskirts<'_> {
    pub(in super::super) fn house(
        &mut self,
        [x, y]: [i32; 2],
        [rx, ry]: [i32; 2],
        h: i32,
        door: [i32; 2],
        wall: Block,
        roof: Block,
    ) -> i32 {
        let cap = shade(wall, -15);
        let z = self.pad([x, y], [rx + 1, ry + 1], cap);
        // The doorstep may lie on the other side of a zone boundary from its
        // house. Grade it before clipping the wall and roof to the native zone.
        self.front_steps([x + rx * door[0], y + ry * door[1]], door, z, cap);
        if x + rx + 1 < self.low[0]
            || x - rx - 1 > self.high[0]
            || y + ry + 1 < self.low[1]
            || y - ry - 1 > self.high[1]
        {
            return z;
        }

        let wall = match self.site {
            1 | 6 | 9 => Finish::Planks.apply(wall),
            3 | 11 => Finish::Sandstone.apply(wall),
            15 => Finish::Ashlar.apply(wall),
            _ => wall, // Whitewashed fishing homes.
        };
        let lintel = match self.site {
            3 => Finish::Sandstone.apply(shade(wall, -28)),
            15 => Finish::Iron.apply([88, 88, 85, 1]),
            _ => TIMBER,
        };
        for normal in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
            let frame = Wall {
                center: [x + rx * normal[0], y + ry * normal[1]],
                normal,
            };
            let radius = if normal[0] == 0 { rx } else { ry };
            let entrance = normal == door;
            for t in -radius..=radius {
                let [xx, yy] = frame.point(t, 0);
                let opening = if entrance { t.abs() <= 2 } else { t.abs() <= 1 };
                for k in 1..=h {
                    if opening && k <= 5 && (entrance || k >= 3) {
                        continue;
                    }
                    let beam =
                        t.abs() == radius || k == h || (k == 2 && !matches!(self.site, 3 | 15));
                    self.put(xx, yy, z + k, if beam { lintel } else { wall });
                }
            }
            // Project the joinery beyond the wall face. The full entrance is
            // five blocks wide and five high, even below a market awning.
            if entrance {
                for post in [-3, 3] {
                    frame.course(self, [post, post], 1, [z + 1, z + 5], lintel);
                }
                frame.course(self, [-3, 3], 1, [z + 6, z + 6], lintel);
                if self.site == 3 || self.site == 11 {
                    frame.course(self, [-1, 1], 1, [z + 7, z + 7], shade(wall, 14));
                }
            } else {
                frame.course(self, [-2, 2], 1, [z + 2, z + 2], lintel);
                frame.course(self, [-2, 2], 1, [z + 6, z + 6], lintel);
                match self.site {
                    // Deep-set stone openings and carved corbels.
                    3 | 15 => {
                        for end in [-2, 2] {
                            frame.course(self, [end, end], 1, [z + 3, z + 3], lintel);
                        }
                    }
                    // Board shutters folded against the wall on either side.
                    11 | 12 => {
                        for end in [-3, 2] {
                            frame.course(
                                self,
                                [end, end + 1],
                                1,
                                [z + 3, z + 5],
                                Finish::Planks.apply(shade(roof, -22)),
                            );
                        }
                    }
                    // The short pair of head braces carry the eaves past the sill.
                    _ => {
                        for end in [-2, 2] {
                            frame.course(self, [end, end], 1, [z + 5, z + 5], TIMBER);
                        }
                    }
                }
            }
        }

        if self.site == 3 {
            self.adobe_roof([x, y, z + h], [rx, ry], wall, roof);
        } else {
            self.pitched_roof([x, y, z + h], [rx, ry], wall, roof);
            if self.site == 6 {
                self.snow_hearth([x + rx - 2, y - ry + 2, z], h);
            }
        }
        self.fixture([x - rx + 2, y - ry + 2, z], 0x13, 0);
        self.fixture([x + rx - 2, y + ry - 2, z], 0x20, 0);
        self.glow(x - rx + 1, y + ry - 1, z + 5);
        z
    }

    pub(in super::super) fn front_steps(
        &mut self,
        center: [i32; 2],
        normal: [i32; 2],
        floor: i32,
        cap: Block,
    ) {
        let frame = Wall { center, normal };
        // Constrain each tread relative to the door and its last street-facing
        // tread. This prevents the pad's last column forming a step two high.
        let [x, y] = frame.point(0, 7);
        let end = self.ground(x, y);
        for out in 1..=7 {
            let z = floor + ((end - floor) as f32 * out as f32 / 7.).round() as i32;
            for along in -2..=2 {
                let [x, y] = frame.point(along, out);
                self.grade(x, y, z, cap);
            }
        }
    }

    fn snow_hearth(&mut self, [x, y, z]: [i32; 3], height: i32) {
        let stone = Finish::Ashlar.apply([105, 103, 104, 1]);
        // The flue leaves from a solid stove in the back corner. Its coal bed
        // lights the room through an inset opening below the projecting lintel.
        self.slab([x - 1, y, z + 1], [x + 1, y + 1, z + 3], stone);
        self.glow(x, y + 1, z + 2);
        self.slab(
            [x - 1, y + 1, z + 3],
            [x + 1, y + 2, z + 3],
            shade(stone, -18),
        );
        self.slab([x, y, z + 4], [x + 1, y + 1, z + height], stone);
    }

    fn adobe_roof(&mut self, [x, y, eave]: [i32; 3], [rx, ry]: [i32; 2], wall: Block, cap: Block) {
        let cap = Finish::Sandstone.apply(cap);
        // A usable terrace below a parapet, with exposed ends of the palm beams
        // and open drain slots, like the smaller courts beside the oasis.
        self.slab(
            [x - rx - 1, y - ry - 1, eave + 1],
            [x + rx + 1, y + ry + 1, eave + 1],
            cap,
        );
        for dx in (-rx + 1..rx).step_by(3) {
            for edge in [-ry - 1, ry + 1] {
                self.put(x + dx, y + edge, eave, TIMBER);
            }
        }
        for dx in -rx..=rx {
            for dy in [-ry, ry] {
                if dx.abs() != 2 {
                    self.put(x + dx, y + dy, eave + 2, wall);
                }
            }
        }
        for dx in [-rx, rx] {
            for dy in -ry..=ry {
                self.put(x + dx, y + dy, eave + 2, wall);
            }
            for dy in [-ry, ry] {
                self.put(x + dx, y + dy, eave + 3, cap);
            }
        }
        let [ax, ay] = [x - rx + 2, y - ry + 2];
        for dx in [0, 4] {
            for dy in [0, 3] {
                self.slab(
                    [ax + dx, ay + dy, eave + 2],
                    [ax + dx, ay + dy, eave + 5],
                    TIMBER,
                );
            }
        }
        for dy in 0..4 {
            self.slab(
                [ax - 1, ay + dy, eave + 6],
                [ax + 5, ay + dy, eave + 6],
                shade([190, 162, 103, 1], if dy % 2 == 0 { 10 } else { -8 }),
            );
        }
    }

    fn pitched_roof(
        &mut self,
        [x, y, eave]: [i32; 3],
        [rx, ry]: [i32; 2],
        wall: Block,
        roof: Block,
    ) {
        let roof = match self.site {
            12 => Finish::Planks.apply(roof),
            15 => Finish::Iron.apply(roof),
            _ => roof,
        };
        let run = if self.site == 6 { 1 } else { 2 };
        for dy in -ry - 1..=ry + 1 {
            let rise = (ry + 1 - dy.abs()) / run;
            let z = eave + 1 + rise;
            // Back each new course at its lower edge. Single diagonal voxels
            // meet at a line and produce cracks when seen beneath the eaves.
            self.slab([x - rx - 1, y + dy, z - 1], [x + rx + 1, y + dy, z], roof);
            if rise > 0 {
                for dx in [-rx, rx] {
                    self.slab([x + dx, y + dy, eave + 1], [x + dx, y + dy, z - 1], wall);
                }
            }
        }
        let ridge = eave + 1 + (ry + 1) / run;
        self.slab(
            [x - rx - 1, y, ridge + 1],
            [x + rx + 1, y, ridge + 1],
            shade(roof, -15),
        );
        for dx in (-rx + 1..rx).step_by(4) {
            for dy in [-ry - 1, ry + 1] {
                self.put(x + dx, y + dy, eave - 1, TIMBER);
            }
        }
        if self.site == 6 {
            // The chimney passes through the snowy roof to the rear of the hall.
            let [xx, yy] = [x + rx - 2, y - ry + 2];
            let stone = Finish::Ashlar.apply([105, 103, 104, 1]);
            self.slab([xx, yy, eave], [xx + 1, yy + 1, ridge], stone);
            self.slab(
                [xx - 1, yy - 1, ridge + 1],
                [xx + 2, yy + 2, ridge + 1],
                shade(stone, -20),
            );
            self.slab([xx, yy, ridge + 2], [xx + 1, yy + 1, ridge + 2], stone);
        }
        if matches!(self.site, 9 | 15) && rx >= 6 {
            // Let high air and forge heat escape under a raised ridge hood.
            let frame = if self.site == 15 {
                Finish::Iron.apply([90, 88, 84, 1])
            } else {
                TIMBER
            };
            for dx in [-3, 3] {
                for dy in [-1, 1] {
                    self.slab([x + dx, y + dy, ridge], [x + dx, y + dy, ridge + 2], frame);
                }
            }
            self.slab([x - 4, y - 2, ridge + 3], [x + 4, y + 2, ridge + 3], roof);
        }
    }
}
