use super::*;
use crate::{combat::apply_hit, physics::move_creature, update::update_creature};
use cw_world::zone::{Spawn, Zone};

struct Arena {
    world: World,
    a: Actors,
    s: States,
    out: ServerUpdate,
}
impl Arena {
    fn new() -> Self {
        let mut world = World::with_campaign(26879, false);
        world.local_player = Some(1);
        let mut z = Box::new(Zone::new(0, 0));
        for x in 80..120 {
            for y in 80..120 {
                z.column_mut(x, y).height = 8;
            }
        }
        world.insert_zone(z);
        let hero = Spawn {
            x: fix(100.5),
            y: fix(100.5),
            z: fix(8.),
            f28: 0,
            entity_type: 2,
            f_f58: 5000.,
            ..Spawn::NEW
        };
        let mut e = crate::creature::entity_from_spawn(&hero, (0, 0), -1);
        w32(&mut e.0, 0x4c, 1);
        Self {
            world,
            a: Actors::from([(1, e)]),
            s: States::from([(1, CreatureState::default())]),
            out: ServerUpdate::default(),
        }
    }
    fn start(&mut self, arg: &str) {
        let msg = fight(&mut self.world, &mut self.a, &mut self.s, &mut vec![], 1, arg);
        assert!(!msg.starts_with("Move"), "{msg}");
    }
    fn tick(&mut self) {
        crate::combat::tick_buffs(&mut self.s, 20);
        let mut dirty = BTreeSet::new();
        for id in self.a.keys().copied().filter(|&k| k != 1).collect::<Vec<_>>() {
            if update_creature(
                &mut self.world,
                &mut self.a,
                &mut self.s,
                &mut vec![],
                &mut dirty,
                id,
                20,
                &mut self.out,
            ) {
                move_creature(&mut self.world, &mut self.a, &mut self.s, id, 20, &mut self.out);
            }
        }
    }
    fn hit(&mut self, k: i64, dmg: f32) {
        let mut h = cw_net::packet::Hit([0; 0x48]);
        w64(&mut h.0, 0, 1);
        w64(&mut h.0, 8, k);
        wf32(&mut h.0, 0x10, dmg);
        apply_hit(
            &mut self.world,
            &mut self.a,
            &mut self.s,
            &h,
            &mut self.out,
            &mut BTreeSet::new(),
            false,
        );
    }
    fn role(&self, role: Role) -> i64 {
        let ids = self
            .s
            .iter()
            .filter_map(|(&k, s)| (s.encounter.role == role).then_some(k))
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 1);
        ids[0]
    }
}
#[test]
fn practice_replaces_only_its_own_mobs_and_stays_local() {
    let mut b = Arena::new();
    let mut bystander = b.a[&1].clone();
    bystander.0[0x50] = 3;
    b.a.insert(9, bystander.clone());
    for (arg, count) in [("1", 3), ("2", 1), ("3", 1), ("4", 4), ("5", 4), ("clear", 0)] {
        b.start(arg);
        assert_eq!(b.a.len(), 2 + count);
        assert_eq!(b.world.creature_ids.len(), count);
        assert_eq!(b.a[&9], bystander);
    }
    b.world.is_client = true;
    b.start("1");
    assert_eq!(b.a.len(), 2);
}
#[test]
fn slimes_split_once_and_children_do_not_reward() {
    let mut b = Arena::new();
    b.start("3");
    b.hit(-1, 99999.);
    let kids: Vec<_> =
        b.a.iter()
            .filter_map(|(&k, e)| (k != 1 && living(e)).then_some(k))
            .collect();
    assert_eq!(kids.len(), 2);
    for k in kids {
        assert!(f32_at(&b.a[&k].0, 0x70) < f32_at(&b.a[&-1].0, 0x70));
        b.hit(k, 99999.);
    }
    assert_eq!(b.a.len(), 4);
    assert!(b.out.kills.is_empty() && b.out.pickups.is_empty());
    assert!(b.world.zone(0, 0).unwrap().items.is_empty());
}
#[test]
fn drummer_haste_expires_and_fighters_flee() {
    let mut b = Arena::new();
    b.start("4");
    for _ in 0..4 {
        b.tick();
    }
    let k = b.role(Role::Drummer);
    let ally = *b.a.keys().find(|&&i| i != k && i != 1).unwrap();
    assert!(has_buff(&b.s[&ally], 0xc));
    b.hit(k, 99999.);
    assert!(matches!(b.s[&ally].encounter.action, Action::Flee(_)));
    for _ in 0..60 {
        b.tick();
    }
    assert!(!has_buff(&b.s[&ally], 0xc));
    assert!(b.s.iter().all(|(&i, s)| i == k || s.encounter.role != Role::Drummer));
}
#[test]
fn raising_outlives_the_corpse_and_can_be_interrupted() {
    let mut b = Arena::new();
    for interrupt in [true, false] {
        b.start("5");
        for _ in 0..4 {
            b.tick();
        }
        let k = b.role(Role::Necromancer);
        let victim = *b.a.keys().find(|&&i| i != k && i != 1).unwrap();
        let ty = kind(&b.a[&victim]);
        b.hit(victim, 99999.);
        assert!(matches!(b.s[&k].encounter.action, Action::Raise { .. }));
        b.a.remove(&victim);
        b.s.remove(&victim);
        if interrupt {
            b.hit(k, 1.);
        }
        for _ in 0..125 {
            b.tick();
        }
        let raised: Vec<_> =
            b.s.iter()
                .filter_map(|(&i, s)| s.encounter.secondary.then_some(i))
                .collect();
        if interrupt {
            assert!(raised.is_empty());
        } else {
            assert_eq!(raised.len(), 1);
            assert_eq!(kind(&b.a[&raised[0]]), ty);
            b.hit(raised[0], 99999.);
            assert!(!matches!(b.s[&k].encounter.action, Action::Raise { .. }));
        }
    }
}
#[test]
fn wolves_take_turns_and_land_real_hits() {
    let mut b = Arena::new();
    b.start("1");
    let mut attackers = BTreeSet::new();
    for _ in 0..450 {
        b.tick();
        let mut busy = 0;
        for (&i, s) in &b.s {
            if matches!(s.encounter.action, Action::Windup { .. } | Action::Dash { .. }) {
                busy += 1;
                attackers.insert(i);
            }
        }
        assert!(busy <= 1);
    }
    assert_eq!(attackers.len(), 3);
    assert!(f32_at(&b.a[&1].0, 0x15c) < 10000.);
}
#[test]
fn ogre_locks_direction_and_crashes_into_real_wall() {
    let mut b = Arena::new();
    b.start("2");
    for x in 90..110 {
        b.world.zone_mut(0, 0).unwrap().column_mut(x, 97).height = 16;
    }
    for _ in 0..8 {
        b.tick();
    }
    assert!(matches!(b.s[&-1].encounter.action, Action::Windup { slam: false, .. }));
    w64(&mut b.a.get_mut(&1).unwrap().0, 0, fix(105.));
    for _ in 0..90 {
        b.tick();
    }
    assert!(
        i32_at(&b.a[&-1].0, 0x11c) > 0,
        "ogre at {:?}, wall {:?}",
        pos_blocks(pos_of(&b.a[&-1])),
        b.s[&-1].wall_normal
    );
    assert_eq!(f32_at(&b.a[&1].0, 0x15c), 10000.);
}
#[test]
fn shockwave_hits_once_and_respects_jump_and_roll() {
    let mut b = Arena::new();
    for (ground, roll, expected) in [(1, 0, 1), (1, 400, 0), (0, 0, 0)] {
        b.start("2");
        let hero = b.a.get_mut(&1).unwrap();
        w32(&mut hero.0, 0x4c, ground);
        wi32(&mut hero.0, 0x118, roll);
        b.s.get_mut(&-1).unwrap().encounter.slam_next = true;
        b.out = ServerUpdate::default();
        for _ in 0..96 {
            b.tick();
        }
        assert_eq!(b.out.hits.len(), expected);
    }
}

#[test]
fn wild_slime_rewards_only_the_original_kill() {
    let mut b = Arena::new();
    let mut sp = Spawn {
        x: fix(105.),
        y: fix(101.),
        z: fix(8.),
        entity_type: 0x28,
        ..Spawn::NEW
    };
    sp.appearance.flags |= 0x1000;
    b.world.init_appearance(&mut sp);
    b.world.init_creature(&mut sp);
    b.a.insert(27, crate::creature::entity_from_spawn(&sp, (0, 0), 0));
    b.s.insert(27, CreatureState::from_spawn(&sp));
    b.world.zone_mut(0, 0).unwrap().spawns.push(sp);
    b.hit(27, 99999.);
    assert_eq!(b.out.kills.len(), 1);
    assert_eq!(b.a.len(), 4);
    let xp = i32_at(&b.a[&1].0, 0x184);
    let loot = b.world.zone(0, 0).unwrap().items.len();
    for k in [-1, -2] {
        b.hit(k, 99999.);
    }
    assert_eq!(b.out.kills.len(), 1);
    assert_eq!(b.world.zone(0, 0).unwrap().items.len(), loot);
    assert_eq!(i32_at(&b.a[&1].0, 0x184), xp);
}

#[test]
fn camp_flags_allow_actions_but_bosses_and_pets_keep_native_ai() {
    let mut b = Arena::new();
    b.start("2");
    for (flags, faction, active) in [(0x1200, 1, false), (0x1000, 5, false), (0x1000, 1, true)] {
        let e = b.a.get_mut(&-1).unwrap();
        w16(&mut e.0, 0x6e, flags);
        e.0[0x50] = faction;
        assert_eq!(
            act(
                &mut b.world,
                &mut b.a,
                &mut b.s,
                -1,
                40,
                &mut b.out,
                &mut BTreeSet::new()
            ),
            active
        );
    }
}

#[test]
fn failed_placement_preserves_the_current_fight() {
    let mut b = Arena::new();
    b.start("3");
    let previous = b.a.clone();
    b.world.remove_zone(0, 0);
    let message = fight(&mut b.world, &mut b.a, &mut b.s, &mut vec![], 1, "4");
    assert!(message.starts_with("Move"));
    assert_eq!(b.a, previous);
}

#[test]
fn practice_does_not_recruit_or_damage_bystanders() {
    let mut b = Arena::new();
    b.start("2");
    let mut npc = b.a[&1].clone();
    npc.0[0x50] = 3;
    let hp = crate::stats::max_hp(&npc);
    wf32(&mut npc.0, 0x15c, hp);
    b.a.insert(8, npc.clone());
    b.s.insert(8, CreatureState::default());
    b.s.get_mut(&-1).unwrap().encounter.slam_next = true;
    for _ in 0..96 {
        b.tick();
    }
    assert!(b.s[&8].threat.is_empty());
    assert_eq!(f32_at(&b.a[&8].0, 0x15c), f32_at(&npc.0, 0x15c));
}
