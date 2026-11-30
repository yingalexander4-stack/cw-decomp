use super::super::walk_ground;
use cw_world::{campaign::Dungeon, campaign_dungeon, zone::Zone};

/// A side treasury must have only one way in. Test the *constructed* passage:
/// seal the full cross-section just inside its mouth, then try to reach the chest
/// by walking anywhere else in the zone, including around the outside walls.
pub(super) fn check(zone: &Zone, dungeon: &Dungeon) -> Vec<String> {
    let Some(geometry) = zone.campaign_site.as_deref() else {
        return vec!["missing site geometry".into()];
    };
    let Some(branch) = geometry.treasure_branch.as_ref() else {
        return if campaign_dungeon::guided_route(dungeon.chapter, dungeon.slot, dungeon.variant) {
            vec!["guided dungeon is missing its treasure passage".into()]
        } else {
            Vec::new()
        };
    };
    let start = campaign_dungeon::arrival(zone, dungeon).map(|v| (v >> 16) as i32);
    let [mx, my, mz] = branch.mouth;
    let [cx, cy, cz] = branch.chest;
    let forward = [(cx - mx).signum(), (cy - my).signum()];
    let mut failures = Vec::new();
    let mut bypass = false;
    walk_ground(zone, start, |[x, y, z], _| {
        let along = (x - mx) * forward[0] + (y - my) * forward[1];
        let side = (x - mx) * forward[1] - (y - my) * forward[0];
        if along == 2 && side.abs() <= 5 && (mz - 1..=mz + 7).contains(&z) {
            return false;
        }
        if (x - cx).abs() + (y - cy).abs() <= 2 && (cz + 1..=cz + 2).contains(&z) {
            bypass = true;
        }
        true
    });
    if bypass {
        failures.push("treasury accessible with its only doorway sealed".into());
    }

    // The Grasslands castles and Siege Works have a single guarded entrance.
    // A garden, gallery or treasury must not be a second walking entrance to
    // the keep. Other layouts may deliberately offer more than one first room.
    let count = campaign_dungeon::room_count(dungeon.chapter, dungeon.slot);
    let floors: Vec<_> = (0..count)
        .map(|i| geometry.room_bounds(i).unwrap().0[2])
        .collect();
    let mut first = vec![false; count];
    walk_ground(zone, start, |[x, y, z], _| {
        if let Some(room) = (0..count).find(|&r| {
            (floors[r] + 1..=floors[r] + 4).contains(&z) && geometry.room_interior_xy(r, x, y)
        }) {
            first[room] = true;
            return false;
        }
        true
    });
    let first_forbidden = if matches!(
        (dungeon.chapter, dungeon.slot, dungeon.variant),
        (0, 2, _) | (0, 1, 3)
    ) {
        1
    } else {
        count - 1
    };
    let deep: Vec<_> = (first_forbidden..count)
        .filter(|&room| first[room])
        .map(|r| r + 1)
        .collect();
    if !deep.is_empty() {
        failures.push(format!("exterior leads into encounter rooms {deep:?}"));
    }
    failures
}

#[test]
fn caravanserai_cathedral_and_mine_vaults_have_no_outside_entrance() {
    for (seed, chapter, slot, variant) in [(1, 1, 0, 2), (31, 5, 2, 3), (83, 5, 1, 0)] {
        let mut world = cw_world::World::new(seed);
        let dungeon = cw_world::campaign::chapters(seed)[chapter].dungeons[slot];
        assert_eq!(dungeon.variant, variant);
        let [zx, zy] = dungeon.zone;
        world.generate_zone(zx, zy);
        let zone = world.zone_mut(zx, zy).unwrap();
        campaign_dungeon::set_boss_gate(zone, true);
        let failures = check(zone, &dungeon);
        assert!(failures.is_empty(), "{}: {failures:?}", dungeon.name);
    }
}
