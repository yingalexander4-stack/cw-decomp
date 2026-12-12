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
    for (arg, count) in [
        ("1", 3),
        ("2", 1),
        ("3", 1),
        ("4", 4),
        ("5", 4),
        ("6", 3),
        ("7", 3),
        ("clear", 0),
    ] {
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
    for &k in &kids {
        assert!(f32_at(&b.a[&k].0, 0x70) < f32_at(&b.a[&-1].0, 0x70));
        b.hit(k, 99999.);
        assert!(living(&b.a[&k]));
    }
    for _ in 0..31 {
        b.tick();
    }
    for k in kids {
        b.hit(k, 99999.);
        assert!(!living(&b.a[&k]));
    }
    assert_eq!(b.a.len(), 4);
    assert!(b.out.kills.is_empty() && b.out.pickups.is_empty());
    assert!(b.world.zone(0, 0).unwrap().items.is_empty());
}
#[test]
fn goblins_scatter_without_haste() {
    let mut b = Arena::new();
    b.start("4");
    for _ in 0..4 {
        b.tick();
    }
    b.hit(-1, 99999.);
    for k in [-2, -3, -4] {
        assert!(!has_buff(&b.s[&k], 0xc));
        assert!(matches!(b.s[&k].encounter.action, Action::Flee(_)));
    }
}

#[test]
fn raise_only_at_one_follower_with_full_cooldown_on_interrupt_or_success() {
    let mut b = Arena::new();
    for interrupt in [true, false] {
        b.start("5");
        let k = b.role(Role::Necromancer);
        assert_eq!(b.s.values().filter(|s| s.encounter.master == Some(k)).count(), 3);
        b.hit(-2, 99999.);
        for _ in 0..110 {
            b.tick();
            assert!(!matches!(b.s[&k].encounter.action, Action::Raise(_)));
        }
        b.hit(-3, 99999.);
        for _ in 0..120 {
            b.tick();
            if matches!(b.s[&k].encounter.action, Action::Raise(_)) {
                break;
            }
        }
        assert!(matches!(b.s[&k].encounter.action, Action::Raise(_)));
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
        assert_eq!(raised.len(), usize::from(!interrupt));
        assert!(b.s[&k].encounter.cooldown >= 9000);
        if let Some(&i) = raised.first() {
            assert!(matches!(kind(&b.a[&i]), 17 | 0x60));
            assert_eq!(b.s[&i].encounter.master, Some(k));
            b.hit(i, 99999.);
        }
        for _ in 0..300 {
            b.tick();
            assert!(!matches!(b.s[&k].encounter.action, Action::Raise(_)));
        }
    }
}

#[test]
fn hex_marks_a_fixed_dodgeable_spot() {
    for evade in [false, true] {
        let mut b = Arena::new();
        b.start("5");
        for k in [-2, -3, -4] {
            wi32(&mut b.a.get_mut(&k).unwrap().0, 0x11c, 4000);
        }
        for _ in 0..4 {
            b.tick();
        }
        let hp = f32_at(&b.a[&1].0, 0x15c);
        if evade {
            w64(&mut b.a.get_mut(&1).unwrap().0, 0, fix(104.));
        }
        for _ in 0..48 {
            b.tick();
        }
        assert_eq!(hp > f32_at(&b.a[&1].0, 0x15c), !evade);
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
fn ogre_mixes_basic_attacks_and_variable_charged_swings() {
    let mut b = Arena::new();
    b.start("2");
    let mut charges = vec![];
    let mut basic = false;
    for _ in 0..1200 {
        b.tick();
        let e = &b.a[&-1];
        if !matches!(e.0[0x58], 0 | 0x3b | 0x3c) {
            basic = true;
        }
        let goal = b.s[&-1].encounter.charge_goal;
        if goal > 0. && charges.last() != Some(&goal) {
            charges.push(goal);
        }
    }
    assert!(basic);
    assert!(charges.len() >= 2, "{charges:?}");
}

#[test]
fn longer_ogre_charge_does_more_damage() {
    let swing = |goal: f32| {
        let mut b = Arena::new();
        b.start("2");
        let e = b.a.get_mut(&-1).unwrap();
        w64(&mut e.0, 0, fix(100.5));
        w64(&mut e.0, 8, fix(98.5));
        e.0[0x58] = 0x3b;
        wf32(&mut e.0, 0x160, 1.);
        b.s.get_mut(&-1).unwrap().encounter.charge_goal = goal;
        for t in 0..200 {
            b.tick();
            let damage = 10000. - f32_at(&b.a[&1].0, 0x15c);
            if damage > 0. {
                return (t, damage);
            }
        }
        panic!("no hit");
    };
    let short = swing(0.25);
    let long = swing(0.95);
    assert!(long.0 > short.0 && long.1 > short.1, "{short:?} {long:?}");
}

#[test]
fn soldiers_escort_archer_then_drop_guard_in_melee() {
    let mut b = Arena::new();
    b.start("6");
    assert!(is_ranged(&b.a[&-3]));
    for _ in 0..4 {
        b.tick();
    }
    assert!(is_blocking(&b.a[&-1]) && is_blocking(&b.a[&-2]));
    assert!(f32_at(&b.a[&-1].0, 0x164) > 0.);
    b.hit(-3, 99999.);
    for _ in 0..4 {
        b.tick();
    }
    assert!(!b.s[&-1].encounter.guard);
}

#[test]
fn orcs_flank_then_rage_together_temporarily() {
    let mut b = Arena::new();
    b.start("7");
    for _ in 0..4 {
        b.tick();
    }
    let side = |k| {
        let a = vec3f_at(&b.a[&k].0, 0x30);
        let d = diff_blocks(pos_of(&b.a[&1]), pos_of(&b.a[&k]));
        a[0] * d[1] - a[1] * d[0]
    };
    assert!(side(-1) * side(-2) < 0.);
    b.hit(-3, 99999.);
    for k in [-1, -2] {
        assert!(has_buff(&b.s[&k], 0xc));
        assert!(i32_at(&b.a[&k].0, 0x128) > 0);
    }
    for _ in 0..220 {
        b.tick();
    }
    assert!(has_buff(&b.s[&-1], 0xc));
    for _ in 0..35 {
        b.tick();
    }
    assert!(!has_buff(&b.s[&-1], 0xc));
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
    for _ in 0..31 {
        b.tick();
    }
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
    b.start("1");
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

    for _ in 0..96 {
        b.tick();
    }
    assert!(b.s[&8].threat.is_empty());
    assert_eq!(f32_at(&b.a[&8].0, 0x15c), f32_at(&npc.0, 0x15c));
}

#[test]
fn natural_undead_pair_recruits_a_full_retinue_once() {
    let mut b = Arena::new();
    for (i, ty) in [(20, 15), (21, 16)] {
        let mut sp = Spawn {
            entity_type: ty,
            x: fix(100. + (i - 20) as f32 * 3.),
            y: fix(108.),
            z: fix(8.),
            ..Spawn::NEW
        };
        b.world.init_appearance(&mut sp);
        b.world.init_creature(&mut sp);
        b.a.insert(i, crate::creature::entity_from_spawn(&sp, (0, 0), -1));
        let mut st = CreatureState::from_spawn(&sp);
        st.threat.insert(1, 1.);
        b.s.insert(i, st);
    }
    for _ in 0..30 {
        b.tick();
    }
    let leader = b.role(Role::Necromancer);
    assert_eq!(b.a.len(), 5);
    assert_eq!(u16_at(&b.a[&leader].0, 0x7c), cw_world::necromancer::Part::Hood as u16);
    assert!(f32_at(&b.a[&leader].0, 0x134) > 0.);
    for (&k, e) in &b.a {
        if k != leader && k != 1 {
            assert_eq!(b.s[&k].encounter.master, Some(leader));
            assert!(matches!(kind(e), 17 | 0x60));
        }
    }
    b.hit(leader, 99999.);
    b.a.remove(&leader);
    b.s.remove(&leader);
    for _ in 0..180 {
        b.tick();
    }
    assert_eq!(b.a.len(), 4);
    assert!(!b.s.values().any(|s| s.encounter.role == Role::Necromancer));
}

#[test]
fn formations_close_and_land_attacks() {
    for cmd in ["6", "7"] {
        let mut b = Arena::new();
        b.start(cmd);
        let mut shot = false;
        for _ in 0..320 {
            b.tick();
            shot |= b.a[&-3].0[0x58] != 0;
        }
        assert!(shot, "{cmd} back rank never attacked");
        assert!(f32_at(&b.a[&1].0, 0x15c) < 10000., "{cmd} melee never hit");
    }
}
