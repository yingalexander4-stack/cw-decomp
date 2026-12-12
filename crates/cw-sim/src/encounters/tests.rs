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
        ("8", 1),
        ("9", 1),
        ("10", 1),
        ("11", 1),
        ("12", 1),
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
fn humanoid_groups_use_native_behaviours() {
    for arg in ["4", "6", "7"] {
        let mut b = Arena::new();
        b.start(arg);
        b.hit(-1, 99999.);
        for k in [-2, -3] {
            assert!(!has_buff(&b.s[&k], 0xc));
            assert!(!act(
                &mut b.world,
                &mut b.a,
                &mut b.s,
                k,
                40,
                &mut b.out,
                &mut BTreeSet::new()
            ));
        }
    }
}

#[test]
fn lone_wolf_cancels_pack_lunge_and_attacks_normally() {
    let mut b = Arena::new();
    b.start("1");
    for _ in 0..150 {
        b.tick();
        if b.s.values().any(|s| s.encounter.dash_speed().is_some()) {
            break;
        }
    }
    let last = *b.s.iter().find(|(_, s)| s.encounter.dash_speed().is_some()).unwrap().0;
    for k in [-1, -2, -3] {
        if k != last {
            b.hit(k, 99999.);
        }
    }
    let hp = f32_at(&b.a[&1].0, 0x15c);
    for _ in 0..200 {
        b.tick();
        if b.s[&last].idle_ms == 0 {
            assert!(matches!(b.s[&last].encounter.action, Action::Idle));
        }
    }
    assert!(f32_at(&b.a[&1].0, 0x15c) < hp);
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
    let mut spin_ms = 0;
    for _ in 0..1200 {
        b.tick();
        let e = &b.a[&-1];
        if e.0[0x58] == 0x56 {
            spin_ms += 20;
        }
        if !matches!(e.0[0x58], 0 | 0x3b | 0x3c | 0x56) {
            basic = true;
        }
        let goal = b.s[&-1].encounter.charge_goal;
        if goal > 0. && charges.last() != Some(&goal) {
            charges.push(goal);
        }
    }
    assert!(basic);
    assert!(spin_ms >= 4900, "Cyclone lasted {spin_ms}ms");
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
fn briarback_runs_the_full_sequence_and_reloads() {
    use briarback::Phase::*;
    let mut b = Arena::new();
    b.start("8");
    assert_eq!(kind(&b.a[&-1]), BRIARBACK);
    let mut phases = Vec::new();
    let mut hits = Vec::new();
    let mut hp = f32_at(&b.a[&1].0, 0x15c);
    for _ in 0..690 {
        b.tick();
        let (phase, _) = briarback::motion(&b.a[&-1]);
        if phases.last() != Some(&phase) {
            phases.push(phase);
        }
        let next = f32_at(&b.a[&1].0, 0x15c);
        if next < hp {
            hits.push(phase);
        }
        hp = next;
        if phases.iter().filter(|&&p| p == Lob).count() >= 2 {
            break;
        }
    }
    assert_eq!(
        phases,
        [Seek, Lob, Scuttle, Left, Right, Thump, Rest, Seek, Lob],
        "{hits:?}"
    );
    assert!(hits.contains(&Thump));
    assert!(
        hits.contains(&Lob) && hits.contains(&Left) && hits.contains(&Right),
        "{hits:?}"
    );
    assert!(!hits.contains(&Rest));
}

#[test]
fn bombs_detonate_once_and_disappear() {
    let mut b = Arena::new();
    b.start("briarback");
    for _ in 0..20 {
        b.out.particles.clear();
        b.tick();
        let (phase, ms) = briarback::motion(&b.a[&-1]);
        if phase == briarback::Phase::Lob && ms < briarback::RELEASE {
            assert!(b.out.particles.is_empty());
        }
    }
    let Action::Briar(f) = &b.s[&-1].encounter.action else {
        panic!()
    };
    assert_eq!(f.seeds.len(), 3);
    let hp = f32_at(&b.a[&1].0, 0x15c);
    w64(&mut b.a.get_mut(&1).unwrap().0, 8, fix(104.5));
    for _ in 0..25 {
        b.tick();
    }
    let Action::Briar(f) = &b.s[&-1].encounter.action else {
        panic!()
    };
    assert!(f.seeds.is_empty());
    assert_eq!(hp, f32_at(&b.a[&1].0, 0x15c));
}

#[test]
fn slam_catches_grounded_rolls_but_spares_jumps_and_out_of_range_targets() {
    for (distance, grounded, roll, expected) in [
        (2., 1, 0, true),
        (5., 1, 480, true),
        (5., 0, 0, false),
        (8.5, 1, 0, true),
        (9.5, 1, 0, false),
    ] {
        let mut b = Arena::new();
        b.start("8");
        for _ in 0..450 {
            b.tick();
            if briarback::motion(&b.a[&-1]).0 == briarback::Phase::Thump {
                break;
            }
        }
        assert_eq!(briarback::motion(&b.a[&-1]).0, briarback::Phase::Thump);
        let at = pos_of(&b.a[&-1]);
        let hero = b.a.get_mut(&1).unwrap();
        w64(&mut hero.0, 0, at[0] + fix(distance));
        w64(&mut hero.0, 8, at[1]);
        w32(&mut hero.0, 0x4c, grounded);
        wi32(&mut hero.0, 0x118, roll);
        let hp = f32_at(&hero.0, 0x15c);
        for _ in 0..70 {
            b.tick();
        }
        assert_eq!(hp > f32_at(&b.a[&1].0, 0x15c), expected, "{distance} {grounded} {roll}");
    }
}

impl Arena {
    fn stage(&self) -> duels::Move {
        duels::motion(&self.a[&-1]).0
    }
    fn wait_for(&mut self, phase: duels::Move) {
        for _ in 0..560 {
            self.tick();
            if self.stage() == phase {
                return;
            }
        }
        panic!("expected {phase:?}, saw {:?}", self.stage());
    }
    fn hp(&self) -> f32 {
        f32_at(&self.a[&1].0, 0x15c)
    }
    fn offset_player(&mut self, axis: usize, x: f32) {
        let e = self.a.get_mut(&1).unwrap();
        let v = i64_at(&e.0, axis * 8);
        w64(&mut e.0, axis * 8, v + fix(x));
    }
}

#[test]
fn opening_windups_have_no_particle_markers() {
    use duels::Move::*;
    for (arg, opening, delay) in [
        ("9", Paw, 525),
        ("10", Fan, 380),
        ("11", Tongue, 425),
        ("12", Left, 460),
    ] {
        let mut b = Arena::new();
        b.start(arg);
        b.wait_for(opening);
        b.out.particles.clear();
        for _ in 0..(delay - 1) / 20 {
            b.tick();
            assert_eq!(b.stage(), opening);
            assert!(b.out.particles.is_empty(), "{opening:?}");
        }
    }
}

#[test]
fn challengers_run_repeatable_fights() {
    use duels::Move::*;
    for (arg, expected) in [
        ("9", vec![Paw, Rush, Buck, Blaze, Rest]),
        ("10", vec![Fan, Curtains, Fold, Dive, Flutter, Rest]),
        ("11", vec![Tongue, Spit, Crouch, Jump, Rest]),
        ("12", vec![Left, Right, Chime, Channel, Echo, Crush, Rest]),
    ] {
        let mut b = Arena::new();
        b.start(arg);
        let mut phases = vec![];
        let mut hits = vec![];
        let mut apex = 0.;
        for _ in 0..665 {
            let hp = b.hp();
            let prev = b.stage();
            b.tick();
            let phase = b.stage();
            if phase == Jump {
                apex = f32::max(apex, pos_blocks(feet(&b.a[&-1]))[2] - 8.);
            }
            if hp > b.hp() {
                hits.push(prev);
            }
            if phase != Seek && phases.last() != Some(&phase) {
                phases.push(phase);
            }
            if phase == Seek && phases.contains(&Rest) {
                break;
            }
        }
        assert_eq!(phases, expected, "{arg} {hits:?}");
        assert!(hits.len() >= 2, "{arg} {hits:?}");
        if arg == "11" {
            assert!(apex > 1.5);
            assert!(hits.contains(&Jump));
        }
        assert!(!hits.contains(&Rest));
        b.wait_for(expected[0]);
    }
}

#[test]
fn bellwarden_damage_during_channel_stops_echo() {
    use duels::Move::*;
    let mut b = Arena::new();
    b.start("12");
    b.wait_for(Channel);
    b.hit(-1, 1.);
    b.wait_for(Dazed);
    let hp = b.hp();
    for _ in 0..100 {
        b.tick();
        assert_eq!(b.stage(), Dazed);
    }
    assert_eq!(hp, b.hp());
}

#[test]
fn cinderhorn_commits_and_can_crash_into_a_wall() {
    use duels::Move::*;
    let mut b = Arena::new();
    b.start("9");
    b.wait_for(Paw);
    let origin = pos_blocks(pos_of(&b.a[&-1]));
    let hero = pos_blocks(pos_of(&b.a[&1]));
    let y = if origin[1] > hero[1] { 97 } else { 103 };
    for x in 87..114 {
        b.world.zone_mut(0, 0).unwrap().column_mut(x, y).height = 17;
    }
    b.offset_player(0, 4.5);
    let hp = b.hp();
    b.wait_for(Rush);
    b.wait_for(Dazed);
    assert_eq!(hp, b.hp());
}

#[test]
fn glasswing_centre_spares_you_between_wing_blasts() {
    use duels::Move::*;
    for side in [0., 1.35, 3., 6.5] {
        let mut b = Arena::new();
        b.start("10");
        b.wait_for(Curtains);
        let hp = b.hp();
        b.offset_player(0, side);
        b.wait_for(Fold);
        assert_eq!(b.hp() < hp, side > 0.);
    }
}

#[test]
fn miregulp_pulls_into_bite_and_respects_a_roll() {
    use duels::Move::*;
    for roll in [0, 400] {
        let mut b = Arena::new();
        b.start("11");
        b.wait_for(Tongue);
        let hp = b.hp();
        wi32(&mut b.a.get_mut(&1).unwrap().0, 0x118, roll);
        // The 425 ms lash first connects on tick 22 of the 20 ms simulation.
        for _ in 0..21 {
            b.tick();
            assert_eq!(b.hp(), hp);
        }
        b.tick();
        assert_eq!(b.hp() < hp, roll == 0);
        if roll == 0 {
            for _ in 0..24 {
                move_creature(&mut b.world, &mut b.a, &mut b.s, 1, 20, &mut b.out);
                b.tick();
            }
            assert_eq!(
                b.stage(),
                Snap,
                "player {:?}, frog {:?}",
                pos_blocks(pos_of(&b.a[&1])),
                pos_blocks(pos_of(&b.a[&-1]))
            );
        } else {
            b.wait_for(Spit);
        }
    }
}

#[test]
fn close_followups_track_movement_and_require_a_roll_at_contact() {
    for arg in ["8", "11"] {
        for counter in ["strafe", "jump", "guard", "early roll", "timed roll"] {
            let mut b = Arena::new();
            b.start(arg);
            let impact = if arg == "8" {
                for _ in 0..400 {
                    b.tick();
                    if briarback::motion(&b.a[&-1]).0 == briarback::Phase::Right {
                        break;
                    }
                }
                assert_eq!(briarback::motion(&b.a[&-1]).0, briarback::Phase::Right);
                briarback::SECOND
            } else {
                b.wait_for(duels::Move::Tongue);
                // Step just inside bite range during the tongue's recovery.
                for _ in 0..24 {
                    b.tick();
                }
                let frog = pos_of(&b.a[&-1]);
                w64(&mut b.a.get_mut(&1).unwrap().0, 8, frog[1] - fix(5.));
                b.wait_for(duels::Move::Snap);
                duels::BITE
            };
            let hp = b.hp();
            let start = pos_of(&b.a[&-1]);
            // The arena moves every 20 ms and advances combat every 40 ms.
            let contact = (impact + 39) / 40 * 40;
            for t in (0..contact).step_by(20) {
                b.offset_player(0, 0.2);
                let hero = b.a.get_mut(&1).unwrap();
                match counter {
                    "jump" if t == 0 => {
                        w32(&mut hero.0, 0x4c, 0);
                        b.offset_player(2, 2.5);
                    }
                    "guard" => {
                        hero.0[0x58] = 0x47;
                        wf32(&mut hero.0, 0x164, 1.);
                    }
                    "early roll" => wi32(&mut hero.0, 0x118, (impact - t - 80).max(0)),
                    "timed roll" if t + 60 >= impact => wi32(&mut hero.0, 0x118, 100),
                    _ => {}
                }
                b.tick();
                if t + 20 < contact {
                    assert_eq!(b.hp(), hp);
                }
            }
            assert!(pos_of(&b.a[&-1])[0] > start[0], "no pursuit in fight {arg}");
            assert_eq!(b.hp() < hp, counter != "timed roll", "{arg} {counter}");
        }
    }
}

#[test]
fn wider_attacks_still_have_an_edge() {
    use duels::Move::*;
    for (arg, opening, offset, expected) in [
        ("11", Tongue, 1.6, true),
        ("11", Tongue, 2., false),
        ("12", Left, 2.6, true),
        ("12", Left, 3., false),
    ] {
        let mut b = Arena::new();
        b.start(arg);
        b.wait_for(opening);
        b.offset_player(0, offset);
        let hp = b.hp();
        for _ in 0..26 {
            b.tick();
        }
        assert_eq!(b.hp() < hp, expected, "{opening:?} {offset}");
    }
}
