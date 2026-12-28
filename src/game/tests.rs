// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;

const FARM: &[u8] = include_bytes!("../../assets/farm.json");

fn farm() -> Farm {
    Farm::parse(FARM).unwrap()
}

fn walk(game: &mut Game, farm: &Farm, to: Vec2) {
    for _ in 0..1200 {
        let target = game.waypoint(farm, to).unwrap();
        game.step(farm, 1.0 / 60.0, Some(target));
        if game.joe == to {
            game.validate(farm).unwrap();
            return;
        }
    }
    panic!("Joe stalled at {:?}, target {to:?}", game.joe);
}

fn staff(game: &mut Game, farm: &Farm, index: usize) {
    let lot = &farm.plots[index];
    game.plots[index].sold = *lot.unlock.last().unwrap();
    game.money += lot.wages.iter().sum::<u64>();
    for job in 1..farm.jobs.len() {
        assert!(game.hire(farm, index, job));
    }
}

#[test]
fn first_harvest_fills_pack_and_serves_the_first_two_customers() {
    let farm = farm();
    let mut game = Game::new(&farm);
    game.validate(&farm).unwrap();
    let start = game.current(&farm);
    assert_eq!(farm.field_at(start, game.joe), None);
    assert_eq!(game.plots[start].customers.len(), 2);
    for (i, &field) in farm.initial.iter().enumerate() {
        if field == Field::Ripe {
            walk(&mut game, &farm, farm.field(start, i));
        }
    }
    let count = game.capacity(&farm);
    assert_eq!(game.load, Load::Harvest(start, count));
    assert_eq!(game.money, farm.money);
    walk(&mut game, &farm, farm.stand(start));
    assert_eq!(game.load, Load::Empty);
    assert_eq!(
        game.money,
        farm.money + u64::from(count) * farm.plots[start].value
    );
    assert!(game.plots[start].customers.is_empty());
    assert_eq!(game.plots[start].sold, u64::from(count));
}

#[test]
fn from_bare_soil_to_ripe_crop_with_a_partial_watering_and_a_refill() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = game.current(&farm);
    game.plots[p].fields.fill(Field::Empty);
    let first = farm.field(p, 0);
    let third = farm.field(p, 2);
    walk(&mut game, &farm, first.with_y(farm.spawn.y));
    walk(&mut game, &farm, first);
    walk(&mut game, &farm, third);
    assert_eq!(game.plots[p].fields[..3], [Field::Empty; 3]);
    walk(&mut game, &farm, farm.seeds(p));
    assert_eq!(game.load, Load::Seeds(p, game.capacity(&farm)));
    walk(&mut game, &farm, first);
    walk(&mut game, &farm, third);
    assert_eq!(game.plots[p].fields[..3], [Field::Seeded(0); 3]);
    assert_eq!(game.load, Load::Empty);
    walk(&mut game, &farm, farm.well(p));
    assert_eq!(game.load, Load::Water(10));
    walk(&mut game, &farm, third);
    assert!(matches!(game.plots[p].fields[1], Field::Growing(_)));
    assert_eq!(game.plots[p].fields[2], Field::Seeded(2));
    assert_eq!(game.load, Load::Empty);
    walk(&mut game, &farm, farm.well(p));
    walk(&mut game, &farm, third);
    assert_eq!(game.load, Load::Empty);
    assert!(matches!(game.plots[p].fields[2], Field::Growing(t) if t > farm.growth(p)-1.0));
    game.step(&farm, farm.growth(p) * 0.5, None);
    assert!(
        game.plots[p].fields[..3]
            .iter()
            .all(|field| matches!(field, Field::Growing(_)))
    );
    game.step(&farm, farm.growth(p) * 0.5, None);
    assert_eq!(game.plots[p].fields[..3], [Field::Ripe; 3]);
    assert_eq!(game.load, Load::Empty);
}

#[test]
fn changing_supply_station_and_leaving_the_plot_release_local_supplies() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = game.current(&farm);
    game.money = farm.plots[1].price;
    assert!(game.buy(&farm, 1));
    game.plots[p].fields.fill(Field::Plowed);
    game.plots[p].fields[0] = Field::Seeded(0);
    walk(&mut game, &farm, farm.seeds(p));
    assert!(matches!(game.load, Load::Seeds(..)));
    walk(&mut game, &farm, farm.well(p));
    assert_eq!(game.load, Load::Water(WATER));
    walk(&mut game, &farm, farm.seeds(p));
    assert!(matches!(game.load, Load::Seeds(..)));
    walk(&mut game, &farm, farm.plots[1].center);
    assert_eq!(game.load, Load::Empty);
}

#[test]
fn harvest_is_limited_to_capacity_and_its_own_stand() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = game.current(&farm);
    game.money = farm.plots[1].price;
    assert!(game.buy(&farm, 1));
    game.plots[p].fields.fill(Field::Ripe);
    walk(&mut game, &farm, farm.field(p, 0));
    walk(&mut game, &farm, farm.field(p, farm.columns - 1));
    let harvest = Load::Harvest(p, game.capacity(&farm));
    assert_eq!(game.load, harvest);
    assert_eq!(game.plots[p].fields[farm.columns - 1], Field::Ripe);
    walk(&mut game, &farm, farm.stand(1));
    walk(&mut game, &farm, farm.seeds(1));
    assert_eq!(game.load, harvest);
    assert_eq!(game.plots[1].sold, 0);
    walk(&mut game, &farm, farm.stand(p));
    assert_eq!(game.load, Load::Empty);
}

#[test]
fn plot_edges_block_steering_until_bought_and_paths_use_owned_neighbors() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let east = farm.plots[1].center;
    let south = farm.plots[2].center;
    assert!(!game.buy(&farm, 1));
    assert!(game.waypoint(&farm, east).is_none());
    game.step(&farm, farm.size.length() / farm.speed, Some(east));
    assert_eq!(game.joe, farm.spawn.midpoint(east));
    game.money = farm.plots[1].price + farm.plots[2].price;
    assert!(game.buy(&farm, 1));
    assert!(!game.buy(&farm, 1));
    assert!(game.buy(&farm, 2));
    assert_eq!(game.money, 0);
    walk(&mut game, &farm, east);
    assert_eq!(
        game.waypoint(&farm, south),
        Some(farm.plots[farm.start()].center)
    );
    walk(&mut game, &farm, south);
    walk(&mut game, &farm, east);
}

#[test]
fn customers_wait_indefinitely_and_only_pay_for_fulfilled_units() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = farm.start();
    assert_eq!(game.offline(&farm, 60), 0);
    let queue = game.plots[p].customers.clone();
    assert_eq!(queue.len(), MAX_CUSTOMERS);
    assert!(valid_queue(&queue));
    assert_eq!(game.offline(&farm, 120), 0);
    assert_eq!(game.plots[p].customers, queue);
    game.plots[p].stock = 2;
    game.step(&farm, 0.1, None);
    assert_eq!(game.plots[p].customers[0], queue[1] - 1);
    let remaining = game.plots[p].customers.iter().sum::<u32>();
    game.plots[p].stock = remaining + 1;
    game.step(&farm, 0.1, None);
    assert!(game.plots[p].customers.is_empty());
    assert_eq!(game.plots[p].stock, 1);
    assert_eq!(game.offline(&farm, 3), 0);
    assert_eq!(game.offline(&farm, 8), farm.plots[p].value);
    assert_eq!(game.plots[p].stock, 0);
}

#[test]
fn hiring_requires_local_progress_and_payment_and_the_worker_stays_local() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = farm.start();
    game.money = farm.plots[1].price;
    assert!(game.buy(&farm, 1));
    let lot = &farm.plots[p];
    game.money = lot.wages[1];
    assert!(!game.hire(&farm, p, 1));
    game.plots[p].sold = lot.unlock[1];
    game.money -= 1;
    assert!(!game.hire(&farm, p, 1));
    game.money += 1;
    assert!(game.hire(&farm, p, 1));
    assert_eq!(game.money, 0);
    game.money = farm.plots[1].wages[1];
    assert!(!game.hire(&farm, p, 1));
    assert!(!game.hire(&farm, 1, 1));
    let worker = game.plots[p].workers[1].unwrap();
    game.step(&farm, 0.1, None);
    assert_ne!(worker.pos, game.plots[p].workers[1].unwrap().pos);
    game.offline(&farm, 60);
    assert!(!game.plots[p].fields.contains(&Field::Empty));
    assert!(game.plots[1].fields.iter().all(|f| *f == Field::Empty));
    game.validate(&farm).unwrap();
}

#[test]
fn upgrades_are_paid_once_and_invalid_indices_have_no_effect() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let original = game.clone();
    assert!(!game.upgrade(&farm));
    assert!(!game.buy(&farm, usize::MAX));
    assert!(!game.hire(&farm, usize::MAX, 0));
    assert!(!game.hire(&farm, farm.start(), usize::MAX));
    assert_eq!(game, original);
    for level in farm.levels.iter().skip(1) {
        game.money = level.price;
        assert!(game.upgrade(&farm));
        assert_eq!(game.capacity(&farm), level.capacity);
        assert_eq!(game.money, 0);
    }
    assert!(!game.upgrade(&farm));
}

#[test]
fn upgraded_workers_move_faster_and_still_carry_one_load() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = farm.start();
    assert!(!game.upgrade_worker(&farm, p, 1));
    staff(&mut game, &farm, p);
    game.money = farm.worker_levels[1].price - 1;
    assert!(!game.upgrade_worker(&farm, p, 1));
    assert!(!game.upgrade_worker(&farm, p, usize::MAX));
    assert!(!game.upgrade_worker(&farm, usize::MAX, 1));

    let mut basic = game.clone();
    let start = game.plots[p].workers[1].unwrap().pos;
    game.money = farm.worker_levels[1..]
        .iter()
        .map(|level| level.price)
        .sum();
    for level in 1..farm.worker_levels.len() {
        assert!(game.upgrade_worker(&farm, p, 1));
        assert_eq!(game.plots[p].workers[1].unwrap().level, level);
    }
    assert_eq!(game.money, 0);
    assert!(!game.upgrade_worker(&farm, p, 1));
    assert_eq!(game.plots[p].workers[2].unwrap().level, 0);
    basic.step(&farm, 0.1, None);
    game.step(&farm, 0.1, None);
    let traveled = |game: &Game| game.plots[p].workers[1].unwrap().pos.distance(start);
    assert!(traveled(&game) > traveled(&basic));
    assert!(traveled(&basic) < 0.14);

    let max = farm.worker_levels.len() - 1;
    let plot = &mut game.plots[p];
    plot.fields.fill(Field::Empty);
    plot.fields[1] = Field::Seeded(0);
    plot.fields[3..5].fill(Field::Ripe);
    for (job, pos) in [(1, farm.seeds(p)), (2, farm.well(p)), (3, farm.field(p, 3))] {
        plot.workers[job] = Some(Worker {
            pos,
            load: Load::Empty,
            level: max,
        });
    }
    game.step(&farm, TICK, None);
    let loads = game.plots[p]
        .workers
        .map(|worker| worker.map(|worker| worker.load));
    assert_eq!(
        loads,
        [
            None,
            Some(Load::Seeds(p, 1)),
            Some(Load::Water(LITRES)),
            Some(Load::Harvest(p, 1)),
        ]
    );
    game.validate(&farm).unwrap();

    let sold = game.plots[p].sold;
    for _ in 0..10 * HZ {
        game.step(&farm, TICK, None);
        if game.plots[p].sold > sold {
            break;
        }
    }
    assert_eq!(game.plots[p].sold, sold + 1);
    assert_eq!(game.plots[p].fields[4], Field::Ripe);
    assert_eq!(game.plots[p].workers[3].unwrap().load, Load::Empty);
}

#[test]
fn automation_survives_reload_and_offline_time_is_capped_without_moving_joe() {
    let farm = farm();
    let mut game = Game::new(&farm);
    for (index, lot) in farm.plots.iter().enumerate() {
        if !game.plots[index].owned {
            game.money += lot.price;
            assert!(game.buy(&farm, index));
        }
        staff(&mut game, &farm, index);
    }
    game.step(&farm, 2.5, None);
    game.joe = farm.stand(farm.start());
    game.load = Load::Harvest(farm.start(), 1);
    let snapshot = serde_json::to_vec(&game).unwrap();
    let mut restored: Game = serde_json::from_slice(&snapshot).unwrap();
    restored.validate(&farm).unwrap();
    assert_eq!(game, restored);
    let before = game.clone();
    let earned = game.offline(&farm, u64::MAX);
    assert_eq!(restored.offline(&farm, MAX_OFFLINE), earned);
    assert_eq!(game, restored);
    assert_eq!(game.money, before.money + earned);
    assert_eq!((game.joe, game.load), (before.joe, before.load));
    for (plot, previous) in game.plots.iter().zip(&before.plots) {
        assert!(plot.sold > previous.sold + 100);
    }
    game.validate(&farm).unwrap();
}

#[test]
fn corrupt_progress_is_rejected() {
    let farm = farm();
    let initial = Game::new(&farm);
    let p = farm.start();
    let invalid = |edit: fn(&mut Game, usize)| {
        let mut game = initial.clone();
        edit(&mut game, p);
        assert!(game.validate(&farm).is_err());
    };
    invalid(|g, _| g.plots.swap(0, 1));
    invalid(|g, _| g.level = usize::MAX);
    invalid(|g, _| g.load = Load::Seeds(1, 1));
    invalid(|g, _| g.load = Load::Harvest(usize::MAX, 1));
    invalid(|g, _| g.load = Load::Water(WATER + 1));
    invalid(|g, p| g.plots[p].fields[0] = Field::Seeded(LITRES));
    invalid(|g, p| g.plots[p].customers.push(0));
    invalid(|g, p| {
        g.plots[p].workers[0] = Some(Worker {
            pos: g.joe,
            load: Load::Empty,
            level: 0,
        })
    });
}

#[test]
fn moving_spawn_and_swapping_stations_in_data_changes_gameplay() {
    let original = farm();
    let p = original.start();
    let mut data: serde_json::Value = serde_json::from_slice(FARM).unwrap();
    data["spawn"] = serde_json::json!(original.stand(p));
    let old = data["well"].take();
    data["well"] = data["seeds"].take();
    data["seeds"] = old;
    let farm = Farm::parse(&serde_json::to_vec(&data).unwrap()).unwrap();
    let mut game = Game::new(&farm);
    assert_eq!(game.joe, original.stand(p));
    walk(&mut game, &farm, original.seeds(p));
    assert_eq!(game.load, Load::Water(WATER));
    data["plots"][1]["id"] = data["plots"][p]["id"].clone();
    assert!(Farm::parse(&serde_json::to_vec(&data).unwrap()).is_err());
}

#[test]
fn reversing_direction_on_a_tile_never_spends_supplies_twice() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = farm.start();
    let first = farm.field(p, 0);
    let next = farm.field(p, 1);
    let dt = farm.tile / (4.0 * farm.speed);
    game.plots[p].fields.fill(Field::Plowed);
    walk(&mut game, &farm, farm.seeds(p));
    walk(&mut game, &farm, first);
    let left = Load::Seeds(p, game.capacity(&farm) - 1);
    assert_eq!(game.load, left);
    game.step(&farm, dt, Some(next));
    game.step(&farm, dt, Some(first));
    assert_eq!(farm.field_at(p, game.joe), Some(0));
    assert_eq!(game.load, left);

    walk(&mut game, &farm, next);
    walk(&mut game, &farm, farm.well(p));
    walk(&mut game, &farm, first);
    assert_eq!(game.load, Load::Water(WATER - LITRES));
    game.step(&farm, dt, Some(next));
    game.step(&farm, dt, Some(first));
    assert_eq!(farm.field_at(p, game.joe), Some(0));
    assert_eq!(game.load, Load::Water(WATER - LITRES));
    assert_eq!(game.plots[p].fields[1], Field::Seeded(0));
}

#[test]
fn an_unattended_team_finishes_the_same_work_online_and_offline() {
    let farm = farm();
    let mut running = Game::new(&farm);
    let p = running.current(&farm);
    staff(&mut running, &farm, p);
    let mut away = running.clone();
    for _ in 0..120 * 120 {
        running.step(&farm, 1. / 120., None);
    }
    away.offline(&farm, 120);
    assert_eq!(away.plots[p].sold, running.plots[p].sold);
    assert_eq!(away.money, running.money);
    assert_eq!(away.plots[p].stock, running.plots[p].stock);
    assert_eq!(away.plots[p].fields, running.plots[p].fields);
    assert_eq!(away.plots[p].workers, running.plots[p].workers);
}

fn last_watering(farm: &Farm) -> Game {
    let mut game = Game::new(farm);
    let p = game.current(farm);
    let plot = &mut game.plots[p];
    plot.fields.fill(Field::Empty);
    plot.fields[0] = Field::Seeded(2);
    plot.sold = farm.plots[p].unlock[2];
    plot.workers[2] = Some(Worker {
        pos: farm.field(p, 0),
        load: Load::Water(2),
        level: 0,
    });
    game.load = Load::Water(10);
    game
}

#[test]
fn the_last_helper_watering_releases_joes_spare_bucket_immediately() {
    let farm = farm();
    let mut game = last_watering(&farm);
    let p = game.current(&farm);
    game.step(&farm, TICK, None);
    assert!(matches!(game.plots[p].fields[0], Field::Growing(_)));
    assert_eq!(game.load, Load::Empty);
}

#[test]
fn returning_after_the_last_helper_watering_leaves_hands_free() {
    let farm = farm();
    let mut game = last_watering(&farm);
    game.offline(&farm, 1);
    assert_eq!(game.load, Load::Empty);
}

#[test]
fn old_plowed_fields_and_hired_workers_remain_usable() {
    let farm = farm();
    let mut game = Game::new(&farm);
    let p = farm.start();
    game.plots[p].fields.fill(Field::Plowed);
    game.plots[p].fields[0] = Field::Empty;
    game.plots[p].sold = farm.plots[p].unlock[0];
    game.money = farm.plots[p].wages[0];
    assert!(!game.hire(&farm, p, 0));
    // Saves from earlier releases can contain a worker in the former role.
    game.plots[p].workers[0] = Some(Worker {
        pos: farm.seeds(p),
        load: Load::Empty,
        level: 0,
    });
    game.validate(&farm).unwrap();
    game.offline(&farm, 120);
    assert!(
        game.plots[p]
            .fields
            .iter()
            .all(|field| matches!(field, Field::Seeded(0)))
    );
    game.validate(&farm).unwrap();
}
