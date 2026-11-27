use std::collections::HashMap;

use bevy::prelude::*;

use crate::pieces;
use crate::placement::{self, square};
use crate::roads::{self, Network, HALF};
use crate::units::{Edge, Roof, Town, Unit, BACK, FRONT, LEFT, RIGHT};

fn straight_road() -> Network {
    let mut net = Network::default();
    net.add_road(&[Vec2::new(-10.0, 0.0), Vec2::new(10.0, 0.0)]);
    net
}

#[test]
fn crossing_roads_make_a_junction() {
    let mut net = straight_road();
    net.add_road(&[Vec2::new(0.0, -10.0), Vec2::new(0.0, 10.0)]);
    assert_eq!(net.edges().count(), 4);
    let center = net.nearest_node(Vec2::ZERO, 0.1).expect("junction at the crossing");
    assert_eq!(net.degree(center), 4);
}

#[test]
fn a_road_that_ends_on_a_road_splits_it() {
    let mut net = straight_road();
    net.add_road(&[Vec2::new(2.0, 8.0), Vec2::new(2.0, 0.3)]);
    assert_eq!(net.edges().count(), 3);
    let junction = net.nearest_node(Vec2::new(2.0, 0.0), 0.1).expect("junction on the road");
    assert_eq!(net.degree(junction), 3);
}

#[test]
fn deleting_a_road_removes_its_loose_nodes() {
    let mut net = straight_road();
    let new = net.add_road(&[Vec2::new(2.0, 8.0), Vec2::new(2.0, 0.3)]);
    let branch = *new.iter().find(|&&e| net.edge(e).curve.iter().any(|p| p.y > 7.0)).unwrap();
    net.delete_edge(branch);
    assert_eq!(net.edges().count(), 2);
    assert!(net.nearest_node(Vec2::new(2.0, 8.0), 0.1).is_none());
}

#[test]
fn a_unit_near_a_road_puts_its_front_on_the_road_edge() {
    let net = straight_road();
    let town = Town::default();
    let preview = placement::preview(Vec2::new(0.0, 1.2), 0.0, &town, &net);
    assert!(preview.road);
    assert_eq!(preview.problem, None);
    for p in [preview.quad[2], preview.quad[3]] {
        assert!((p.y - HALF).abs() < 1e-3, "front corner {p} is not on the road edge");
    }
}

#[test]
fn a_unit_on_a_road_is_invalid() {
    let net = straight_road();
    let mut quad = square(Vec2::ZERO, Vec2::Y);
    quad.iter_mut().for_each(|p| p.y += 0.2);
    assert!(!net.clear_of(&quad, None));
}

#[test]
fn the_next_unit_shares_a_wall() {
    let net = straight_road();
    let mut town = Town::default();
    let first = placement::preview(Vec2::new(0.0, 1.2), 0.0, &town, &net);
    let a = town.add(Unit { quad: first.quad, height: 1 });
    town.relink(&net);
    let second = placement::preview(Vec2::new(1.1, 1.2), 0.0, &town, &net);
    assert_eq!(second.problem, None);
    let b = town.add(Unit { quad: second.quad, height: 1 });
    town.relink(&net);
    assert_eq!(town.neighbors(a).collect::<Vec<_>>(), vec![b]);
    assert_eq!(town.edges(a)[FRONT], Edge::Road);
    assert_eq!(town.edges(b)[FRONT], Edge::Road);
}

#[test]
fn an_l_house_turns_its_roof() {
    let net = Network::default();
    let mut town = Town::default();
    let corner = town.add(Unit { quad: square(Vec2::ZERO, Vec2::Y), height: 2 });
    let row = town.add(Unit { quad: square(Vec2::new(1.0, 0.0), Vec2::Y), height: 2 });
    let arm = town.add(Unit { quad: square(Vec2::new(0.0, -1.0), Vec2::X), height: 2 });
    town.relink(&net);
    assert_eq!(town.edges(corner)[RIGHT], Edge::Cell(row, LEFT));
    assert_eq!(town.edges(corner)[BACK], Edge::Cell(arm, LEFT));
    assert_eq!(town.roof(corner), Roof::Turn);
    assert_eq!(town.arm_side(corner), RIGHT);
    assert_eq!(town.roof(row), Roof::AlongX);
}

#[test]
fn each_house_has_one_look_and_one_chimney() {
    let net = Network::default();
    let mut town = Town::default();
    for k in 0..12 {
        town.add(Unit { quad: square(Vec2::new(k as f32, 0.0), Vec2::Y), height: 2 });
    }
    town.relink(&net);
    for seed in 1..20 {
        let looks = pieces::solve(&town, None, seed);
        let mut house = 0;
        let mut houses: HashMap<usize, Vec<usize>> = HashMap::new();
        for k in 0..12 {
            if k > 0 && looks.seam(k - 1, k) {
                house += 1;
                assert_ne!(looks.of[k - 1].material, looks.of[k].material, "houses across a seam must differ");
            } else if k > 0 {
                assert_eq!(looks.of[k - 1].material, looks.of[k].material);
                assert_eq!(looks.of[k - 1].small_windows, looks.of[k].small_windows);
            }
            houses.entry(house).or_default().push(k);
        }
        for members in houses.values() {
            assert_eq!(members.iter().filter(|&&k| looks.of[k].chimney).count(), 1);
        }
    }
}

#[test]
fn a_local_solve_keeps_far_houses() {
    let net = Network::default();
    let mut town = Town::default();
    for k in 0..12 {
        town.add(Unit { quad: square(Vec2::new(k as f32, 0.0), Vec2::Y), height: 2 });
    }
    town.relink(&net);
    let before = pieces::solve(&town, None, 3);
    town.set_height(0, 3);
    town.relink(&net);
    let after = pieces::solve(&town, Some((&before, 0)), 3);
    for k in 6..12 {
        assert_eq!(before.of[k].material, after.of[k].material);
    }
}

#[test]
fn ribbons_have_no_nan() {
    let net = roads::start();
    for (e, _) in net.edges() {
        let mesh = net.ribbon(e, 0.0, 0.0);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        assert!(positions.iter().flatten().all(|v| v.is_finite()));
    }
}
