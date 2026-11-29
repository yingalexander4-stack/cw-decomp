//! Exploration progress belongs to the world. Multiplayer characters can explore
//! different rooms of the same dungeon together, including across sessions.
use crate::{World, campaign_dungeon};

const SAVE_KEY: &str = "expedition_room_visits_v2";
const OLD_SAVE_KEY: &str = "expedition_room_visits_v1";
pub const SITE_BITS: u32 = (1 << 18) - 1;

/// Seven rooms in ten, rounded to the nearest whole room (two of three at the first watchtower).
pub fn required_room_visits(ordinary_rooms: usize) -> usize {
    (7 * ordinary_rooms + 5) / 10
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct DungeonAccess {
    visited: [u32; 18],
    pub opened: u32,
}

impl DungeonAccess {
    pub fn visit_mask(&self, chapter: usize, slot: usize) -> u32 {
        self.visited[chapter * 3 + slot]
    }

    pub fn is_open(&self, chapter: usize, slot: usize) -> bool {
        self.opened & (1 << (chapter * 3 + slot)) != 0
    }

    pub fn encode(&self) -> [u8; 76] {
        let mut bytes = [0; 76];
        for (chunk, value) in bytes
            .chunks_exact_mut(4)
            .zip(self.visited.iter().chain([&self.opened]))
        {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    /// A joining client receives the actual door state, including doors that never
    /// needed unlocking. Keep those intrinsic bits out of saved player progress.
    pub fn encode_for_client(mut self, seed: i32) -> [u8; 76] {
        for site in 0..self.visited.len() {
            let (chapter, slot) = (site / 3, site % 3);
            let variant = crate::campaign::layout_variant(seed, chapter, slot);
            if campaign_dungeon::guardian_open_on_arrival(chapter, slot, variant) {
                self.opened |= 1 << site;
            }
        }
        self.encode()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        Self::from_record(bytes, false)
    }

    fn from_record(bytes: &[u8], old_layout: bool) -> Option<Self> {
        if bytes.len() != 19 * 4 { return None; }
        let mut words = bytes
            .chunks_exact(4)
            .map(|s| u32::from_le_bytes(s.try_into().unwrap()));
        let visited = std::array::from_fn(|site| {
            let rooms = campaign_dungeon::room_count(site / 3, site % 3) - 1;
            let mask = words.next().unwrap();
            if old_layout {
                (0..rooms).fold(0, |new_mask, room| {
                    let old = campaign_dungeon::legacy_room_index(site / 3, site % 3, room);
                    new_mask | (((mask >> old) & 1) << room)
                })
            } else {
                mask & ((1 << rooms) - 1)
            }
        });
        let opened = words.next()? & SITE_BITS;
        Some(Self { visited, opened })
    }
}

/// A future dungeon can run while a dragon is present without writing its
/// inhabitants or room visits into the real expedition's save records.
#[derive(Clone, Debug, Default)]
pub(crate) struct DragonDungeon {
    zone: [i32; 2],
    visits: u32,
    defeated: std::collections::BTreeSet<i64>,
    opened: bool,
}

impl World {
    pub fn visible_dungeon_access(&self) -> DungeonAccess {
        self.visible_access_in(|_| true)
    }

    /// Only nearby clients need the transient gate and room state of a practice visit.
    pub fn dungeon_access_for(&self, player: i64) -> DungeonAccess {
        if self.dragon_dungeons.is_empty() {
            return self.dungeon_access;
        }
        let at = self
            .players
            .iter()
            .find(|p| p.id == player)
            .map(|p| [(p.pos[0] >> 24) as i32, (p.pos[1] >> 24) as i32]);
        self.visible_access_in(|zone| {
            at.is_some_and(|p| (p[0] - zone[0]).abs() <= 1 && (p[1] - zone[1]).abs() <= 1)
        })
    }

    fn visible_access_in(&self, visible: impl Fn([i32; 2]) -> bool) -> DungeonAccess {
        let mut view = self.dungeon_access;
        for (&(chapter, slot), practice) in &self.dragon_dungeons {
            if !visible(practice.zone) {
                continue;
            }
            let index = chapter * 3 + slot;
            view.visited[index] |= practice.visits;
            if practice.opened {
                view.opened |= 1 << index;
            }
        }
        view
    }

    pub fn is_dragon_dungeon_actor(&self, id: i64) -> bool {
        !self.dragon_dungeons.is_empty()
            && campaign_dungeon::actor_site(id)
                .is_some_and(|site| self.dragon_dungeons.contains_key(&site))
    }

    pub fn dragon_dungeon_defeated(&self, site: (usize, usize), id: i64) -> bool {
        self.dragon_dungeons
            .get(&site)
            .is_some_and(|p| p.defeated.contains(&id))
    }

    pub fn defeat_dragon_dungeon_actor(&mut self, id: i64) {
        if let Some(site) = campaign_dungeon::actor_site(id)
            && let Some(practice) = self.dragon_dungeons.get_mut(&site)
        {
            practice.defeated.insert(id);
        }
    }

    /// Return the ended sites so the simulator also replaces their old actors.
    pub fn end_dragon_dungeons(
        &mut self,
        occupied: impl Fn((usize, usize)) -> bool,
    ) -> Vec<(usize, usize)> {
        let ended: Vec<_> = self
            .dragon_dungeons
            .iter()
            .filter_map(|(&site, practice)| {
                (site.0 <= self.progress.chapter || !occupied(site))
                    .then_some((site, practice.zone))
            })
            .collect();
        for &(site, [zx, zy]) in &ended {
            self.dragon_dungeons.remove(&site);
            let open = self.dungeon_access.is_open(site.0, site.1);
            if let Some(zone) = self.zone_mut(zx, zy) {
                campaign_dungeon::set_boss_gate(zone, open);
            }
        }
        ended.into_iter().map(|(site, _)| site).collect()
    }

    pub fn has_dragon_dungeons(&self) -> bool {
        !self.dragon_dungeons.is_empty()
    }

    pub fn update_dragon_dungeon(
        &mut self,
        site: (usize, usize),
        at: [i32; 2],
        visitors: &[[i64; 3]],
    ) -> bool {
        let (chapter, slot) = site;
        if chapter <= self.progress.chapter || visitors.is_empty() {
            return false;
        }
        let Some(zone) = self.zone(at[0], at[1]) else {
            return false;
        };
        let dungeon = crate::campaign::chapters(self.seeds.seed())[chapter].dungeons[slot];
        if campaign_dungeon::guardian_open_on_arrival(chapter, slot, dungeon.variant) {
            // Track practice deaths even at a site without a gate requirement.
            // All streamed settlement quarters share the same visit.
            self.dragon_dungeons.entry(site).or_insert_with(|| DragonDungeon {
                zone: dungeon.zone,
                ..Default::default()
            });
            return true;
        }
        let rooms = campaign_dungeon::room_count(chapter, slot) - 1;
        let visits = visitors
            .iter()
            .filter_map(|&p| campaign_dungeon::visit_room(zone, chapter, slot, p))
            .filter(|&room| room < rooms)
            .fold(0, |mask, room| mask | 1 << room);
        let practice = self
            .dragon_dungeons
            .entry(site)
            .or_insert_with(|| DragonDungeon {
                zone: at,
                ..Default::default()
            });
        practice.visits |= visits;
        let count = practice.defeated.iter().filter(|&&id| campaign_dungeon::is_sentry(id)).count();
        let ready = count >= campaign_dungeon::sentry_count(chapter, slot).div_ceil(2);
        practice.opened |= ready && practice.visits.count_ones() as usize >= required_room_visits(rooms);
        let open = practice.opened;
        if let Some(zone) = self.zone_mut(at[0], at[1]) {
            campaign_dungeon::set_boss_gate(zone, open);
        }
        ready
    }

    pub(crate) fn load_room_visits(&mut self) {
        self.dungeon_access = if self.campaign_terrain {
            self.saved_blob(SAVE_KEY)
                .as_deref()
                .and_then(DungeonAccess::decode)
                .or_else(|| self.saved_blob(OLD_SAVE_KEY).as_deref()
                    .and_then(|bytes| DungeonAccess::from_record(bytes, true)))
                .unwrap_or_default()
        } else {
            DungeonAccess::default()
        };
        self.dungeon_access_dirty = false;
    }

    pub(crate) fn save_room_visits(&mut self) {
        if !self.dungeon_access_dirty {
            return;
        }
        let Some(db) = &self.save else { return };
        match db
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .put(SAVE_KEY, &self.dungeon_access.encode())
        {
            Ok(()) => self.dungeon_access_dirty = false,
            Err(error) => eprintln!("Could not save dungeon visits: {error}"),
        }
    }

    /// Record room visits and update the vault. The return value reports whether
    /// the sentry requirement has been met, independently of the visit requirement.
    pub fn update_dungeon_access(
        &mut self,
        chapter: usize,
        slot: usize,
        zx: i32,
        zy: i32,
        positions: &[[i64; 3]],
    ) -> bool {
        if chapter > self.progress.chapter {
            return false;
        }
        let variant = crate::campaign::layout_variant(self.seeds.seed(), chapter, slot);
        if campaign_dungeon::guardian_open_on_arrival(chapter, slot, variant)
            || self.dungeon_access.is_open(chapter, slot)
        {
            return true;
        }
        let complete = chapter < self.progress.chapter
            || (chapter == self.progress.chapter && self.progress.cleared & (1 << slot) != 0);
        let Some(zone) = self.zone(zx, zy) else {
            return false;
        };
        let rooms = campaign_dungeon::room_count(chapter, slot) - 1;
        let all = (1u32 << rooms) - 1;
        let old = self.dungeon_access;
        let mut visits = old.visit_mask(chapter, slot) | zone.campaign_visit_hint;
        if complete {
            visits = all;
        }
        for &pos in positions {
            if let Some(room) = campaign_dungeon::visit_room(zone, chapter, slot, pos)
                && room < rooms
            {
                visits |= 1 << room;
            }
        }
        let ready = complete
            || campaign_dungeon::defeated_sentries(zone, chapter, slot)
                >= campaign_dungeon::sentry_count(chapter, slot).div_ceil(2);
        let site = chapter * 3 + slot;
        self.dungeon_access.visited[site] = visits & all;
        if ready && (visits & all).count_ones() as usize >= required_room_visits(rooms) {
            self.dungeon_access.opened |= 1 << site;
        }
        if self.dungeon_access != old {
            self.dungeon_access_dirty = self.save.is_some();
            self.save_room_visits();
        }
        let open = self.dungeon_access.is_open(chapter, slot);
        if let Some(zone) = self.zone_mut(zx, zy) {
            campaign_dungeon::set_boss_gate(zone, open);
        }
        ready
    }

    pub fn guardian_is_sealed(&self, id: i64) -> bool {
        self.campaign_terrain
            && campaign_dungeon::guardian_room_site(id)
                 .is_some_and(|(chapter, slot)| {
                    let variant = crate::campaign::layout_variant(self.seeds.seed(), chapter, slot);
                    !campaign_dungeon::guardian_open_on_arrival(chapter, slot, variant)
                        && !self.dungeon_access.is_open(chapter, slot)
                        && !self.dragon_dungeons.get(&(chapter, slot)).is_some_and(|p| p.opened)
                })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joining_clients_receive_open_guided_doors_with_their_saved_progress() {
        let seed = crate::campaign::SEED;
        let mut record = [0; 76];
        record[..4].copy_from_slice(&1u32.to_le_bytes());
        for old_layout in [true, false] {
            let access = DungeonAccess::from_record(&record, old_layout).unwrap();
            let snapshot = DungeonAccess::decode(&access.encode_for_client(seed)).unwrap();
            assert_eq!(snapshot.visit_mask(0, 0), access.visit_mask(0, 0));
            assert!(!snapshot.is_open(0, 0)); // The watchtower still requires progress.
            assert!(snapshot.is_open(0, 2)); // Ikoden always opens on arrival.
            assert_eq!(access.opened, 0);
            let mut earned = access;
            earned.opened |= 1;
            assert!(DungeonAccess::decode(&earned.encode_for_client(seed)).unwrap().is_open(0, 0));
        }
    }

    #[test]
    fn retired_rooms_do_not_transfer_their_visit_to_a_different_hall() {
        let mut old = [0; 76];
        let tier = 2;
        let kept = campaign_dungeon::legacy_room_index(0, tier, 1);
        let removed = (0..campaign_dungeon::legacy_room_count(0, tier)-1)
            .find(|&i| !(0..campaign_dungeon::room_count(0,tier)).any(|r| campaign_dungeon::legacy_room_index(0,tier,r)==i))
            .unwrap();
        old[8..12].copy_from_slice(&((1u32 << kept) | (1 << removed)).to_le_bytes());
        old[72..].copy_from_slice(&(1u32 << tier).to_le_bytes());
        let access = DungeonAccess::from_record(&old, true).unwrap();
        assert_eq!(access.visit_mask(0,tier), 1 << 1);
        assert!(access.is_open(0,tier));
        assert_eq!(DungeonAccess::decode(&access.encode()), Some(access));
    }
}
