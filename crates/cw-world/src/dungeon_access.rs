//! Exploration progress belongs to the world. Multiplayer characters can explore
//! different rooms of the same dungeon together, including across sessions.
use crate::{World, campaign_dungeon};

const SAVE_KEY: &str = "expedition_room_visits_v1";
pub const SITE_BITS: u32 = (1 << 18) - 1;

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

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 19 * 4 {
            return None;
        }
        let mut words = bytes
            .chunks_exact(4)
            .map(|s| u32::from_le_bytes(s.try_into().unwrap()));
        let visited = std::array::from_fn(|site| {
            let rooms = campaign_dungeon::room_count(site / 3, site % 3) - 1;
            words.next().unwrap() & ((1 << rooms) - 1)
        });
        let opened = words.next()? & SITE_BITS;
        Some(Self { visited, opened })
    }
}

impl World {
    pub(crate) fn load_room_visits(&mut self) {
        self.dungeon_access = if self.campaign_terrain {
            self.saved_blob(SAVE_KEY)
                .as_deref()
                .and_then(DungeonAccess::decode)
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

    /// Returns whether the guardian may materialize. A guardian behind the closed
    /// door waits there until the party has also visited every ordinary room.
    pub fn update_dungeon_access(
        &mut self,
        chapter: usize,
        slot: usize,
        zx: i32,
        zy: i32,
        positions: &[[i64; 3]],
    ) -> bool {
        if self.dungeon_access.is_open(chapter, slot) {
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
        if ready && visits & all == all {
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
            && campaign_dungeon::boss_site(id)
                .is_some_and(|(chapter, slot)| !self.dungeon_access.is_open(chapter, slot))
    }
}
