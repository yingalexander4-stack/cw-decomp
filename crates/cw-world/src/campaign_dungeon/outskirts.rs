//! Cross-zone village streets. Coordinates are relative to one shared survey, so
//! adjoining parcels agree on heights and can be generated in either order.
mod homes;

use super::{
    Block, district_center, district_patrols, gate, green_wards, shade, treasure, winter_sand_wards,
};
use crate::{
    World,
    campaign::{Dungeon, Foundation},
    zone::{Prop, Static, Zone},
};

pub(super) struct Outskirts<'a> {
    pub(super) zone: &'a mut Zone,
    pub(super) origin: [i32; 2],
    pub(super) core: [i32; 2],
    pub(super) extent: [i32; 2],
    plan: &'a Foundation,
    site: usize,
    low: [i32; 2],
    high: [i32; 2],
    marked: Vec<u64>,
    // Capture the unbuilt sea floor once; crossing streets can grade a column more than once.
    fishing_seabed: Option<Vec<i32>>,
}

impl Outskirts<'_> {
    pub(super) fn owns(&self, x: i32, y: i32) -> bool {
        (self.low[0]..=self.high[0]).contains(&x)
            && (self.low[1]..=self.high[1]).contains(&y)
            && (x.abs() > self.core[0] || y.abs() > self.core[1])
    }
    pub(super) fn ground(&self, x: i32, y: i32) -> i32 {
        self.plan.floor_at(x, y)
    }
    fn mark(&mut self, x: i32, y: i32) {
        let p = (((self.origin[1] + y) & 255) * 256 + ((self.origin[0] + x) & 255)) as usize;
        self.marked[p / 64] |= 1 << (p % 64);
    }
    pub(super) fn put(&mut self, x: i32, y: i32, z: i32, block: Block) {
        if !self.owns(x, y) {
            return;
        }
        self.mark(x, y);
        let c = self.zone.column_mut(self.origin[0] + x, self.origin[1] + y);
        let i = z - c.height;
        if i < 0 {
            c.set_raw(i, block);
        } else {
            let i = i as usize;
            if i >= c.blocks.len() {
                c.blocks.resize(i + 1, crate::zone::AIR_BLOCK);
            }
            c.blocks[i] = block;
        }
    }
    pub(super) fn slab(&mut self, a: [i32; 3], b: [i32; 3], block: Block) {
        for y in a[1].min(b[1]).max(self.low[1])..=a[1].max(b[1]).min(self.high[1]) {
            for x in a[0].min(b[0]).max(self.low[0])..=a[0].max(b[0]).min(self.high[0]) {
                for z in a[2]..=b[2] {
                    self.put(x, y, z, block);
                }
            }
        }
    }
    fn grade(&mut self, x: i32, y: i32, z: i32, cap: Block) {
        if self.owns(x, y) {
            self.grade_column(x, y, z, cap);
        }
    }

    fn grade_column(&mut self, x: i32, y: i32, z: i32, cap: Block) {
        self.mark(x, y);
        let c = self.zone.column_mut(self.origin[0] + x, self.origin[1] + y);
        c.height = c.height.min(z);
        let len = (z - c.height + 1) as usize;
        if let Some(beds) = &self.fishing_seabed {
            let index =
                (((self.origin[1] + y) & 255) * 256 + ((self.origin[0] + x) & 255)) as usize;
            let bed = beds[index];
            if bed <= -3 && z >= 0 && z - bed >= 4 {
                // Streets and waterfront building lots stand on timber piles. The sea
                // continues below each span, even when the shore lies many blocks down.
                let solid = (bed + 1 - c.height).max(0) as usize;
                c.blocks.truncate(solid);
                let pile = x.rem_euclid(6) == 0 && y.rem_euclid(6) == 0;
                c.blocks.resize(
                    len,
                    if pile {
                        [93, 69, 50, 1]
                    } else {
                        crate::zone::AIR_BLOCK
                    },
                );
                let plank = [158, 123, 85, 1];
                c.blocks[len - 1] = shade(
                    plank,
                    if (x + y.div_euclid(6)).rem_euclid(4) == 0 {
                        -13
                    } else {
                        0
                    },
                );
                return;
            }
        }
        c.blocks.resize(len, [136, 119, 102, 1]);
        c.blocks[len - 1] = cap;
    }
    pub(super) fn pad(&mut self, [cx, cy]: [i32; 2], [rx, ry]: [i32; 2], cap: Block) -> i32 {
        let floor = self.ground(cx, cy);
        for y in (cy - ry - 3).max(self.low[1])..=(cy + ry + 3).min(self.high[1]) {
            for x in (cx - rx - 3).max(self.low[0])..=(cx + rx + 3).min(self.high[0]) {
                let edge = ((x - cx).abs() - rx).max((y - cy).abs() - ry).max(0);
                let land = self.ground(x, y);
                let height = floor + (land - floor).clamp(-edge, edge);
                self.grade(
                    x,
                    y,
                    height,
                    if edge == 0 {
                        cap
                    } else {
                        shade(cap, -7 * edge as i16)
                    },
                );
            }
        }
        floor
    }
    pub(super) fn street(&mut self, path: &[[i32; 2]], width: i32, cap: Block) {
        for leg in path.windows(2) {
            let [x, y] = leg[0];
            let [dx, dy] = [leg[1][0] - x, leg[1][1] - y];
            let n = dx.abs().max(dy.abs()).max(1);
            for k in 0..=n {
                let [px, py] = [x + dx * k / n, y + dy * k / n];
                if px + width < self.low[0]
                    || px - width > self.high[0]
                    || py + width < self.low[1]
                    || py - width > self.high[1]
                {
                    continue;
                }
                let floor = self.ground(px, py);
                for a in -width..=width {
                    for b in -width..=width {
                        self.grade(px + a, py + b, floor, cap);
                    }
                }
            }
        }
    }
    /// The inner quarter is draped over its own leveled lots. Read its actual
    /// threshold after the outer streets have been built, so the last district
    /// road meets the signed gate even when the two surveys differed.
    fn join_main_gate(&mut self, cap: Block) {
        let [cx, cy] = self.origin;
        if !self.zone.contains(cx, cy) {
            return;
        }
        let gate_y = -self.core[1];
        let outer_y = (gate_y - 20).max(-127);
        let outer_z = super::terrain_surface(self.zone, cx, cy + outer_y);
        let gate_z = super::terrain_surface(self.zone, cx, cy + gate_y);
        // A large city can start seven blocks from the shard boundary. On a
        // steep bank, take in the already paved inner gate lane as well so a
        // riser cannot strand the player on the teleport marker mid-stair.
        let inner_y = if (gate_z - outer_z).abs() > gate_y - outer_y {
            gate_y + 14
        } else {
            gate_y
        };
        let inner_z = super::terrain_surface(self.zone, cx, cy + inner_y);
        for y in outer_y + 1..inner_y {
            let t = (y - outer_y) as f32 / (inner_y - outer_y) as f32;
            let z = outer_z + ((inner_z - outer_z) as f32 * t).round() as i32;
            let half_width = if y < gate_y { 4 } else { 3 };
            for x in -half_width..=half_width {
                self.grade_column(x, y, z, cap);
            }
        }
    }

    /// Fit the last stretch of each fishing-village road between a level market
    /// landing and the real coast. A steep headland can require a turn along the
    /// rim; sea-facing roads end on low piers at the tide line.
    fn coast_roads(&mut self, cap: Block) {
        if self.fishing_seabed.is_none() {
            return;
        }
        for [dx, dy] in [[0i32, -1], [1, 0], [0, 1], [-1, 0]] {
            let size = self.core[0] * dx.abs() + self.core[1] * dy.abs();
            let ring = size * 3 / 2;
            let begin = ring + 15;
            let end = size * 2;
            let point = |u: i32, r: i32| [dx * r - dy * u, dy * r + dx * u];
            let [ex, ey] = point(0, end);
            if !self.owns(ex, ey) {
                continue;
            }
            let native = |u: i32| {
                let [x, y] = point(u, end + 1);
                let [wx, wy] = [self.origin[0] + x, self.origin[1] + y];
                self.fishing_seabed.as_ref().unwrap()[((wy & 255) * 256 + (wx & 255)) as usize]
            };
            let start_z = self.ground(dx * ring, dy * ring);
            // The common south approach continues beyond the surveyed grounds.
            // On the other faces find the nearest shore reachable on foot.
            let (mut turn, mut end_z) = (0i32, self.ground(ex, ey));
            if dy == -1 {
                end_z = self
                    .plan
                    .driveway
                    .first()
                    .map_or(end_z, |gate| gate[2].max(1));
            } else {
                for u in (0i32..=32).flat_map(|n| [n, -n]) {
                    let land = native(u).max(0);
                    if (land - start_z).abs() <= end - begin + u.abs() - 2 {
                        (turn, end_z) = (u, land);
                        break;
                    }
                }
            }
            let bend = end - 4;
            let mut route = Vec::new();
            let overshoot = ((end_z - start_z).abs() - (end - begin + turn.abs())).max(0);
            if overshoot > 0 {
                // Keep the exact gate landing on a steep bank. A switchback adds
                // enough treads before the final approach to take the full rise.
                let side = (overshoot + 1) / 2;
                let entry = end - 19;
                let exit = end - 9;
                route.extend((begin..=entry).map(|r| point(0, r)));
                route.extend((1..=side).map(|u| point(u, entry)));
                route.extend((entry + 1..=exit).map(|r| point(side, r)));
                route.extend((0..side).rev().map(|u| point(u, exit)));
                route.extend((exit + 1..=bend).map(|r| point(0, r)));
            } else {
                route.extend((begin..=bend).map(|r| point(0, r)));
            }
            route.extend((1..=turn.abs()).map(|k| point(k * turn.signum(), bend)));
            route.extend((bend + 1..=end).map(|r| point(turn, r)));
            let length = (route.len() - 1) as i32;
            let rise = end_z - start_z;
            // The centre of each tread takes precedence at a corner; wide
            // shoulders can otherwise overwrite it with the next tread.
            let mut heights = std::collections::BTreeMap::new();
            for (i, [x, y]) in route.into_iter().enumerate() {
                let z = start_z + rise * i as i32 / length;
                for oy in -5i32..=5 {
                    for ox in -5i32..=5 {
                        let distance = ox.abs().max(oy.abs());
                        let entry = heights.entry([x + ox, y + oy]).or_insert((6, z));
                        if distance < entry.0 {
                            *entry = (distance, z);
                        }
                    }
                }
            }
            for ([x, y], (distance, z)) in heights {
                let shoulder = (distance - 3).max(0);
                let profile = z + (self.ground(x, y) - z).clamp(-shoulder, shoulder);
                self.grade(x, y, profile, cap);
            }
        }
    }

    /// A lantern on the verge of a finished avenue. Leave crossings, doorways,
    /// the outer plazas and existing fittings clear.
    fn street_lantern(&mut self, [x, y]: [i32; 2]) -> bool {
        if !self.owns(x, y) {
            return false;
        }
        let [wx, wy] = [self.origin[0] + x, self.origin[1] + y];
        if !self.zone.contains(wx - 2, wy - 2) || !self.zone.contains(wx + 2, wy + 2) {
            return false;
        }
        let survey = self.ground(x, y);
        let surface = super::terrain_surface(self.zone, wx, wy);
        let water = self.fishing_seabed.as_ref().and_then(|beds| {
            let bed = beds[((wy & 255) * 256 + (wx & 255)) as usize];
            (bed <= -3 && surface == bed && survey >= 0).then_some(bed)
        });
        let z = if water.is_some() { survey } else { surface };
        if (z - survey).abs() > 2 {
            return false;
        }
        let open = (wx - 2..=wx + 2).all(|gx| {
            (wy - 2..=wy + 2).all(|gy| {
                (z + 1..=z + 7).all(|gz| matches!(self.zone.block(gx, gy, gz)[3] & 31, 0 | 2))
            })
        });
        let near = |a: i64, b: i64, radius| {
            ((a >> 16) as i32 - wx).abs() <= radius && ((b >> 16) as i32 - wy).abs() <= radius
        };
        if !open
            || self.zone.statics.iter().any(|s| near(s.x, s.y, 3))
            || self
                .zone
                .props
                .iter()
                .any(|p| p.kind == 0xd && near(p.x, p.y, 8))
        {
            return false;
        }
        if let Some(bed) = water {
            self.slab([x, y, bed], [x, y, z - 1], [93, 69, 50, 1]);
        }
        self.lamp([x, y, z]);
        true
    }

    fn light_avenues(&mut self) {
        // Each face has a lengthwise ring street and a road across it to the gate.
        for ([ax, ay], [dx, dy]) in [
            ([1i32, 0], [0i32, -1]),
            ([0, 1], [1, 0]),
            ([-1, 0], [0, 1]),
            ([0, -1], [-1, 0]),
        ] {
            let width = self.core[0] * ax.abs() + self.core[1] * ay.abs();
            let depth = self.core[0] * dx.abs() + self.core[1] * dy.abs();
            let ring = depth * 3 / 2;
            let mut place = |across: i32, radial: i32, on_ring: bool, side: i32| {
                // One owning zone chooses a verge, including when alternative positions
                // would lie across a zone boundary.
                let [u, v] = if on_ring {
                    [across, radial + side * 5]
                } else {
                    [across + side * 6, radial]
                };
                if !self.zone.contains(
                    self.origin[0] + ax * u + dx * v,
                    self.origin[1] + ay * u + dy * v,
                ) {
                    return;
                }
                for s in [side, -side] {
                    for shift in [0, -3, 3] {
                        let [u, v] = if on_ring {
                            [across + shift, radial + s * 5]
                        } else {
                            [across + s * 6, radial + shift]
                        };
                        if self.street_lantern([ax * u + dx * v, ay * u + dy * v]) {
                            return;
                        }
                    }
                }
            };
            for (i, u) in (-width * 3 / 2 + 14..=width * 3 / 2 - 14)
                .step_by(30)
                .enumerate()
            {
                if u.abs() > 24 {
                    place(u, ring, true, 1 - 2 * (i as i32 % 2));
                }
            }
            for (i, v) in (depth + 9..=2 * depth - 7).step_by(25).enumerate() {
                if (v - ring).abs() > 21 {
                    place(0, v, false, 1 - 2 * (i as i32 % 2));
                }
            }
        }
    }

    pub(super) fn fixture(&mut self, [x, y, floor]: [i32; 3], kind: u32, rotation: i32) {
        if !self.owns(x, y) {
            return;
        }
        let scale = match kind {
            0x13 => [2., 3., 1.],
            0x12 => [3., 1., 0.4],
            0x20 => [2., 1., 1.57],
            0x15 => [3.5, 2., 3.],
            0x18 => [2.; 3],
            0x19 => [1.8; 3],
            0x1a => [2.1, 2.1, 1.05],
            0x1b => [1.5, 1.5, 1.4],
            0x0c => [3., 3., 1.],
            0x1d => [2.5, 1., 3.],
            0x0d => [3., 2., 1.],
            0x1e => [3., 1., 1.],
            0x47 => [3., 3., 6.],
            0x48 => [1.; 3],
            0x49 | 0x4b => [1.5, 1.5, 1.],
            0x4a => [2., 1.5, 2.],
            0x4c => [1.8, 1.8, 1.2],
            _ => [1.5; 3],
        };
        self.zone.statics.push(Static {
            kind,
            rotation,
            scale,
            x: (i64::from(self.origin[0] + x) << 16) + 32768,
            y: (i64::from(self.origin[1] + y) << 16) + 32768,
            z: i64::from(floor + 1) << 16,
            ..Static::NEW
        });
    }
    pub(super) fn glow(&mut self, x: i32, y: i32, z: i32) {
        if !self.owns(x, y) {
            return;
        }
        self.put(x, y, z, [255, 204, 121, 13]);
        self.zone.props.push(Prop {
            kind: 0xd,
            x: (i64::from(self.origin[0] + x) << 16) + 32768,
            y: (i64::from(self.origin[1] + y) << 16) + 32768,
            z: (i64::from(z) << 16) + 30000,
            scale: 0.0625,
            f2c: [0.98, 0.83, 0.59],
            flags: 1,
            ..Prop::NEW
        });
    }
    pub(super) fn lamp(&mut self, [x, y, z]: [i32; 3]) {
        self.slab([x, y, z], [x, y, z + 4], [101, 79, 59, 1]);
        self.glow(x, y, z + 5);
        self.put(x, y, z + 6, [82, 78, 74, 1]);
    }
}

pub(super) fn install(
    world: &mut World,
    zone: &mut Zone,
    d: &Dungeon,
    plan: &Foundation,
    native_props: usize,
) {
    if !super::village(d.chapter, d.slot, d.variant) {
        return;
    }
    let origin = d.center();
    let extent = plan.reserved_half_size;
    let local = [zone.x * 256 - origin[0], zone.y * 256 - origin[1]];
    let low = [local[0].max(-extent[0]), local[1].max(-extent[1])];
    let high = [
        (local[0] + 255).min(extent[0]),
        (local[1] + 255).min(extent[1]),
    ];
    if low[0] > high[0] || low[1] > high[1] {
        return;
    }
    let native_statics = zone
        .campaign_site
        .as_ref()
        .map_or(zone.statics.len(), |g| g.native_statics);
    let site = d.chapter * 3 + d.slot;
    let fishing_seabed = (site == 12).then(|| {
        zone.columns
            .iter()
            .map(|c| {
                let solid = c
                    .blocks
                    .iter()
                    .rposition(|b| !matches!(b[3] & 31, 0 | 2 | 7 | 8));
                c.height + solid.map_or(-1, |i| i as i32)
            })
            .collect()
    });
    let mut b = Outskirts {
        site,
        fishing_seabed,
        zone,
        origin,
        extent,
        core: plan.half_size,
        low,
        high,
        plan,
        marked: vec![0; 1024],
    };
    let road = match d.chapter {
        1 => [196, 160, 109, 1],
        2 => [166, 171, 176, 1],
        5 => [113, 101, 96, 1],
        _ => [157, 140, 109, 1],
    };
    let [w, h] = b.core;
    let [rw, rh] = [3 * w / 2, 3 * h / 2];
    b.street(
        &[[-rw, -rh], [rw, -rh], [rw, rh], [-rw, rh], [-rw, -rh]],
        4,
        road,
    );
    for [dx, dy] in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
        b.street(
            &[[dx * w, dy * h], [dx * extent[0], dy * extent[1]]],
            5,
            road,
        );
    }
    match site {
        1 | 9 | 11 | 12 => green_wards::build(&mut b, site),
        3 | 4 | 6 => winter_sand_wards::build(&mut b, site),
        15 => forge_harbour(&mut b, road),
        _ => unreachable!(),
    }
    for (ward, [dx, dy]) in [[0, -1], [1, 0], [0, 1], [-1, 0]].into_iter().enumerate() {
        let [x, y] = district_center(d.chapter, d.slot, d.variant, ward);
        let floor = b.pad([x, y], [15, 15], road);
        for s in [-1, 1] {
            let [lx, ly] = [x + dy * 17 * s, y + dx * 17 * s];
            let rim = floor + (b.ground(lx, ly) - floor).clamp(-2, 2);
            b.lamp([lx, ly, rim]);
        }
    }
    b.coast_roads(road);
    b.join_main_gate(road);
    treasure::install_district(&mut b, d, world.seeds.seed());
    b.light_avenues();
    gate::record_outskirts(b.zone, (d.chapter, d.slot), b.marked, native_statics);
    if let Some(geometry) = zone.campaign_site.take() {
        super::contour::fit_native(zone, &geometry.footprint, &[], native_props, native_statics);
        zone.campaign_site = Some(geometry);
    }
    district_patrols::install(world, zone, d, plan);
}

// The iron harbor grows around the ore tram, slipway, casting yard and bunkhouses.
fn forge_harbour(b: &mut Outskirts<'_>, road: Block) {
    let [w, h] = b.extent;
    let brick = [128, 86, 72, 1];
    let iron = [78, 79, 84, 1];
    let wood = [143, 103, 68, 1];
    for (i, (sx, sy)) in [(-1, -1), (1, -1), (1, 1), (-1, 1)].into_iter().enumerate() {
        let [cx, cy] = [sx * w * 84 / 100, sy * h * 84 / 100];
        b.street(
            &[[sx * w * 3 / 4, 0], [sx * w * 3 / 4, cy], [cx, cy]],
            3,
            road,
        );
        b.street(
            &[[0, sy * h * 3 / 4], [cx, sy * h * 3 / 4], [cx, cy]],
            3,
            road,
        );
        let z = b.pad([cx, cy], [16, 12], road);
        match i {
            0 => {
                // Twin ore rails, sleepers, tubs and a loading crane.
                for dx in -13..=13 {
                    if dx % 3 == 0 {
                        b.slab([cx + dx, cy - 4, z + 1], [cx + dx, cy + 4, z + 1], wood);
                    }
                }
                for dy in [-3, 3] {
                    b.slab([cx - 14, cy + dy, z + 2], [cx + 14, cy + dy, z + 2], iron);
                }
                for dx in [-9, 2, 10] {
                    // The original narrow ore tub fits on a timber truck. Its
                    // axles span the full gauge and the wheels sit on the rails.
                    for axle in [-1, 1] {
                        b.slab(
                            [cx + dx + axle, cy - 3, z + 3],
                            [cx + dx + axle, cy + 3, z + 3],
                            crate::surface::Finish::Iron.apply(iron),
                        );
                    }
                    b.slab(
                        [cx + dx - 2, cy - 3, z + 4],
                        [cx + dx + 2, cy + 3, z + 4],
                        crate::surface::Finish::Planks.apply(wood),
                    );
                    b.fixture([cx + dx, cy, z + 4], 0x1a, 0);
                }
                b.slab([cx + 12, cy + 7, z + 1], [cx + 13, cy + 8, z + 13], wood);
                b.slab([cx + 4, cy + 7, z + 13], [cx + 13, cy + 8, z + 14], wood);
                b.slab([cx + 4, cy + 7, z + 7], [cx + 4, cy + 7, z + 12], iron);
            }
            1 => {
                // A shallow ship's keel resting on chocks in the repair slip.
                for dx in -13i32..=13 {
                    let breadth = (13 - dx.abs()).min(4);
                    if dx % 3 == 0 {
                        b.slab([cx + dx, cy - 5, z + 1], [cx + dx, cy + 5, z + 1], iron);
                    }
                    b.put(cx + dx, cy, z + 2, wood);
                    for n in 1..=breadth {
                        for s in [-1, 1] {
                            b.put(cx + dx, cy + s * n, z + 2 + n / 2, wood);
                        }
                    }
                }
                b.fixture([cx + 8, cy + 8, z], 0x4b, 1);
            }
            2 => {
                for dx in [-9, 0, 9] {
                    b.fixture([cx + dx, cy + 4, z], 0x47, 0);
                    b.fixture([cx + dx, cy - 2, z], 0x48, 0);
                }
                b.slab([cx - 14, cy - 7, z + 1], [cx + 12, cy - 6, z + 1], iron);
            }
            _ => {
                b.house([cx, cy], [10, 7], 9, [0, -sy], brick, iron);
                for dx in [-5, 0, 5] {
                    b.fixture([cx + dx, cy + 4, z], 0x13, 0);
                }
            }
        }
        for (a, r) in [(35, 65), (59, 88), (91, 49), (38, 89), (90, 23)] {
            let [x, y] = [sx * w * a / 100, sy * h * r / 100];
            let door = if a >= 90 {
                // Both side-street homes share an alley. Continuing the road on
                // their centre line used to carve five columns through the first
                // house when the second was built, leaving its furniture in midair.
                let alley = sx * w * 82 / 100;
                b.street(
                    &[[alley, sy * h * 3 / 4], [alley, y], [x - sx * 7, y]],
                    2,
                    road,
                );
                [-sx, 0]
            } else {
                b.street(&[[x, sy * h * 3 / 4], [x, y]], 2, road);
                [0, if r > 75 { -sy } else { sy }]
            };
            b.house([x, y], [6, 6], 8, door, brick, iron);
            let [dx, dy] = door;
            let [lx, ly] = [x + 8 * dx + 5 * dy, y + 8 * dy - 5 * dx];
            b.lamp([lx, ly, b.ground(lx, ly)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forge_harbour_side_streets_leave_the_workers_cottages_intact() {
        let mut world = World::new(2);
        let d = crate::campaign::chapters(2)[5].dungeons[0];
        assert_eq!(d.variant, 1);
        let plan = crate::campaign::foundation(2, d.zone[0], d.zone[1]).unwrap();
        let [w, h] = plan.reserved_half_size;
        let [cx, cy] = d.center();
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let [u, v] = [sx * w * 91 / 100, sy * h * 49 / 100];
                let (x, y) = (cx + u, cy + v);
                world.generate_zone(x >> 8, y >> 8);
                let floor = plan.floor_at(u, v);
                let kind = |x, y, h| world.block(x, y, h)[3] & 31;
                for dx in -6..=6 {
                    for dy in -6..=6 {
                        assert!(
                            !matches!(kind(x + dx, y + dy, floor), 0 | 2),
                            "open floor at {u} {v} {dx} {dy}"
                        );
                        assert!(
                            (8..=15).any(|k| kind(x + dx, y + dy, floor + k) != 0),
                            "cut roof at {u} {v} {dx} {dy}"
                        );
                    }
                }
                // Trace an ordinary walking NPC’s clearance from door to alley.
                let mut tread = floor;
                for step in 0..=6 {
                    let xx = x - sx * (6 + step);
                    tread = [tread, tread + 1, tread - 1]
                        .into_iter()
                        .find(|&z| {
                            !matches!(kind(xx, y, z), 0 | 2)
                                && (1..=4).all(|k| kind(xx, y, z + k) == 0)
                        })
                        .expect("unwalkable cottage threshold");
                }
            }
        }
    }

    #[test]
    #[ignore = "generates two complete fishing villages"]
    fn deep_fishing_streets_have_piles_and_open_water_between_the_planks() {
        for seed in [4, 7] {
            let mut world = World::new(seed);
            let village = crate::campaign::chapters(seed)[4].dungeons[0];
            assert!(super::super::village(4, 0, village.variant));
            let [cx, cy] = village.center();
            let [w, h] = super::super::footprint(4, 0, village.variant);
            let [rw, rh] = [3 * w / 4, 3 * h / 4];
            let (mut spans, mut piles, mut lit_verges) = (0, 0, 0);
            for zx in (cx - w).div_euclid(256)..=(cx + w).div_euclid(256) {
                for zy in (cy - h).div_euclid(256)..=(cy + h).div_euclid(256) {
                    world.generate_zone(zx, zy);
                    let tile = world.zone(zx, zy).unwrap();
                    for lamp in &tile.props {
                        let (x, y) = ((lamp.x >> 16) as i32 - cx, (lamp.y >> 16) as i32 - cy);
                        if lamp.kind == 0xd
                            && ((x.abs() - rw).abs() == 5 && (24..rh).contains(&y.abs())
                                || (y.abs() - rh).abs() == 5 && (24..rw).contains(&x.abs()))
                        {
                            lit_verges += 1;
                        }
                    }
                    for (i, col) in tile.columns.iter().enumerate() {
                        let (x, y) = (zx * 256 + (i % 256) as i32, zy * 256 + (i / 256) as i32);
                        if (x - cx).abs() <= w / 2 && (y - cy).abs() <= h / 2 {
                            continue;
                        }
                        if col
                            .blocks
                            .iter()
                            .any(|&b| b == [158, 123, 85, 1] || b == [145, 110, 72, 1])
                        {
                            if tile.block(x, y, -2) == [93, 69, 50, 1] {
                                piles += 1;
                            } else if tile.block(x, y, -2)[3] & 31 == 2 {
                                spans += 1;
                            }
                        }
                    }
                }
            }
            assert!(
                piles > 5 && spans > piles * 5,
                "seed {seed}: {piles} piles, {spans} water spans"
            );
            assert!(
                lit_verges >= 8,
                "seed {seed} has only {lit_verges} lit ring verges"
            );
        }
    }
}
