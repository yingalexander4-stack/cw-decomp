//! Persistent state of the six regional expeditions in the exploration world.
//! State belongs to the named world, just like its defeated creatures and terrain edits.
use crate::World;
use crate::campaign::CHAPTERS;
#[cfg(test)]
use crate::campaign::SEED;

const SAVE_KEY: &str = "expedition_v2";
pub const LEGACY_KEY: &str = "expedition_26879_v1";
const ALL_DUNGEONS: u8 = 0b111;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Progress {
    /// CHAPTERS.len() after the last boss is defeated.
    pub chapter: usize,
    /// The current innkeeper has shown the three sites on the map.
    pub revealed: bool,
    /// One bit per defeated final-room guardian in the current biome.
    pub cleared: u8,
    /// The current biome boss was called forth by its innkeeper.
    pub summoned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Objective {
    Dungeon(usize, usize),
    BiomeBoss(usize),
}

impl Objective {
    /// Resolve only exact campaign creature IDs. A wandering boss can cross the whole
    /// dungeon and still belongs to its original mission.
    pub fn for_creature(_seed: i32, id: i64) -> Option<Self> {
        if let Some((chapter, site)) = crate::campaign_dungeon::boss_site(id) {
            return Some(Self::Dungeon(chapter, site));
        }
        (0..CHAPTERS.len())
            .find(|&c| crate::campaign_encounter::boss_id(c) == id)
            .map(Self::BiomeBoss)
    }
}

impl Progress {
    /// A guardian defeated in an earlier build may have had no gate to unlock.
    /// Restore its earned gate before generating terrain or publishing a join.
    fn cleared_gate_bits(self) -> u32 {
        let offset = 3 * self.chapter.min(CHAPTERS.len());
        let past = (1u32 << offset) - 1;
        (past | (u32::from(self.cleared) << offset)) & crate::dungeon_access::SITE_BITS
    }

    /// Result of speaking to this keeper, also used for client-side conversation text.
    pub fn after_inn_visit(mut self, chapter: usize) -> Self {
        if chapter == self.chapter && chapter < CHAPTERS.len() {
            self.revealed = true;
            self.summoned = self.cleared == ALL_DUNGEONS;
        }
        self
    }

    pub fn encode(self) -> [u8; 4] {
        [
            self.chapter as u8,
            self.cleared,
            u8::from(self.revealed),
            u8::from(self.summoned),
        ]
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let &[chapter, cleared, revealed, summoned] = bytes else {
            return None;
        };
        let chapter = usize::from(chapter);
        if chapter > CHAPTERS.len()
            || cleared > ALL_DUNGEONS
            || revealed > 1
            || summoned > 1
            || (summoned == 1 && (cleared != ALL_DUNGEONS || revealed == 0))
            || (chapter == CHAPTERS.len() && (cleared | revealed | summoned != 0))
        {
            return None;
        }
        Some(Self {
            chapter,
            cleared,
            revealed: revealed != 0,
            summoned: summoned != 0,
        })
    }
}

impl World {
    pub(crate) fn load_campaign_progress(&mut self) {
        self.load_room_visits();
        self.progress = if self.campaign_terrain {
            self.saved_blob(SAVE_KEY)
                .or_else(|| (self.seeds.seed() == crate::campaign::SEED).then(|| self.saved_blob(LEGACY_KEY)).flatten())
                .as_deref()
                .and_then(Progress::decode)
                .unwrap_or_default()
        } else {
            Progress::default()
        };
        self.dungeon_access.opened |= self.progress.cleared_gate_bits();
        self.progress_dirty = false;
    }

    /// Talk to the keeper in the named chapter. Repeated conversations and visiting a
    /// locked biome never advance the campaign. Clearing sites before meeting the keeper
    /// also counts; the first subsequent visit summons the biome boss.
    pub fn visit_campaign_inn(&mut self, chapter: usize) -> bool {
        if !self.campaign_terrain {
            return false;
        }
        self.set_campaign_progress(self.progress.after_inn_visit(chapter))
    }

    pub fn credit_campaign_kill(&mut self, objective: Objective) -> bool {
        if !self.campaign_terrain || self.progress.chapter >= CHAPTERS.len() {
            return false;
        }
        let mut next = self.progress;
        match objective {
            Objective::Dungeon(chapter, site) if chapter == next.chapter && site < 3 => {
                next.cleared |= 1 << site;
            }
            Objective::BiomeBoss(chapter) if chapter == next.chapter && next.summoned => {
                next = Progress {
                    chapter: chapter + 1,
                    ..Progress::default()
                };
            }
            _ => return false,
        }
        self.set_campaign_progress(next)
    }

    fn set_campaign_progress(&mut self, next: Progress) -> bool {
        if next == self.progress {
            return false;
        }
        self.progress = next;
        self.dungeon_access.opened |= next.cleared_gate_bits();
        self.progress_dirty = self.save.is_some();
        self.flush_campaign_progress();
        true
    }

    /// Save each state change immediately so a quit
    /// during a fight or on the way back to town resumes at the correct checkpoint.
    /// A failed write is retried on the next world autosave.
    pub fn flush_campaign_progress(&mut self) {
        self.save_room_visits();
        if !self.progress_dirty {
            return;
        }
        let Some(db) = &self.save else { return };
        let db = db.lock().unwrap_or_else(|e| e.into_inner());
        match db.put(SAVE_KEY, &self.progress.encode()) {
            Ok(()) => self.progress_dirty = false,
            Err(e) => eprintln!("world: could not save expedition progress: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cw_formats::SaveDb;
    use std::sync::Arc;

    #[test]
    fn original_save_resumes_and_other_seeds_keep_independent_progress() {
        let old = Progress { chapter: 2, revealed: true, cleared: 3, summoned: false };
        for seed in [SEED, -87] {
            let db = SaveDb::in_memory().unwrap();
            db.put(LEGACY_KEY, &old.encode()).unwrap();
            let mut world = World::new(seed);
            world.attach_save(db);
            if seed == SEED {
                assert_eq!(world.progress, old);
                assert!(world.credit_campaign_kill(Objective::Dungeon(2, 2)));
            } else {
                assert_eq!(world.progress, Progress::default());
                assert!(world.visit_campaign_inn(0));
            }
            let saved = world.progress;
            let db = Arc::try_unwrap(world.save.take().unwrap()).unwrap().into_inner().unwrap();
            let mut reloaded = World::new(seed);
            reloaded.attach_save(db);
            assert_eq!(reloaded.progress, saved);
        }
    }

    #[test]
    fn only_the_current_guardians_and_summoned_boss_advance_each_chapter() {
        let mut w = World::new(SEED);
        w.attach_save(SaveDb::in_memory().unwrap());
        for c in 0..CHAPTERS.len() {
            assert!(!w.visit_campaign_inn(c + 1));
            assert!(w.visit_campaign_inn(c));
            assert!(!w.visit_campaign_inn(c));
            assert!(!w.credit_campaign_kill(Objective::BiomeBoss(c)));
            assert!(!w.credit_campaign_kill(Objective::Dungeon(c + 1, 0)));
            for site in [1, 0, 2] {
                let id = crate::campaign_dungeon::boss_id(c, site);
                let objective = Objective::for_creature(SEED, id).unwrap();
                assert!(w.credit_campaign_kill(objective));
                assert!(!w.credit_campaign_kill(objective));
                assert!(!w.progress.summoned);
            }
            assert!(!w.credit_campaign_kill(Objective::BiomeBoss(c)));
            assert!(w.visit_campaign_inn(c));
            let db = Arc::try_unwrap(w.save.take().unwrap()).unwrap().into_inner().unwrap();
            w = World::new(SEED);
            w.attach_save(db);
            assert_eq!(
                w.progress,
                Progress {
                    chapter: c,
                    revealed: true,
                    cleared: 7,
                    summoned: true
                }
            );
            assert!(!w.visit_campaign_inn(c));
            let boss = Objective::for_creature(SEED, crate::campaign_encounter::boss_id(c)).unwrap();
            assert!(w.credit_campaign_kill(boss));
            assert!(!w.credit_campaign_kill(boss));
        }
        assert_eq!(
            w.progress,
            Progress {
                chapter: 6,
                ..Progress::default()
            }
        );
        assert!(!w.visit_campaign_inn(6));
        assert_eq!(w.saved_blob(SAVE_KEY).unwrap(), w.progress.encode());
        assert!(Objective::for_creature(SEED, crate::generate::spawn_id(32796, 32803, 1)).is_none());
        assert_eq!(Objective::for_creature(1, crate::campaign_encounter::boss_id(0)), Some(Objective::BiomeBoss(0)));
        let mut other = World::with_campaign(1, false);
        other.attach_save(SaveDb::in_memory().unwrap());
        assert!(!other.visit_campaign_inn(0));
        assert!(!other.credit_campaign_kill(Objective::Dungeon(0, 0)));
        assert!(other.saved_blob(SAVE_KEY).is_none());
    }
}
