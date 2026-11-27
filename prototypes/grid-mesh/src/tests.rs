use bevy::prelude::*;

use crate::cases::{self, turn, Placed};
use crate::grid::{Board, Grid, Key};
use crate::params::{Params, PATH};
use crate::pieces::{self, Detail, Slot};

const A: Key = Key { family: 0, kind: 0 };
const B: Key = Key { family: 1, kind: 2 };

fn board(points: &[(i32, i32)], key: Key) -> Board {
    let mut board = Board::new(Grid::new(IVec2::splat(10), Vec2::ZERO));
    for &(x, y) in points {
        assert!(board.set(IVec2::new(x, y), Some(key)));
    }
    board
}

fn placed(board: &Board, cell: (i32, i32)) -> Vec<Placed> {
    cases::cell(board, IVec2::new(cell.0, cell.1))
}

fn slots(board: &Board, cell: (i32, i32)) -> Vec<Slot> {
    placed(board, cell).iter().map(|p| p.slot).collect()
}

fn count(list: &[Slot], slot: Slot) -> usize {
    list.iter().filter(|&&s| s == slot).count()
}

#[test]
fn the_params_file_parses() {
    Params::parse(&std::fs::read_to_string(PATH).unwrap()).unwrap();
}

#[test]
fn every_slot_builds_whole_triangles() {
    let params = Params::default();
    for slot in Slot::ALL {
        for (_, mesh) in pieces::piece(slot, Detail::preview(slot), &params) {
            assert_eq!(mesh.positions.len() % 3, 0, "{}", slot.name());
            assert_eq!(mesh.positions.len(), mesh.uvs.len(), "{}", slot.name());
            assert!(mesh.positions.iter().all(|p| p.is_finite()), "{}", slot.name());
        }
    }
}

#[test]
fn walls_are_divided_into_panels() {
    let params = Params { panel_width: 0.25, ..Params::default() };
    let wall = &pieces::piece(Slot::WallHalf, Detail::default(), &params)[0].1;
    let coarse = &pieces::piece(Slot::WallHalf, Detail::default(), &Params::default())[0].1;
    assert!(wall.positions.len() > coarse.positions.len());
}

#[test]
fn roof_heights_meet_at_the_ridge_and_the_eave() {
    assert_eq!(pieces::rise(Slot::RoofSlope, -0.3, -0.5), 1.0);
    assert_eq!(pieces::rise(Slot::RoofSlope, -0.3, 0.0), 0.0);
    assert_eq!(pieces::rise(Slot::RoofHip, -0.5, -0.5), 1.0);
    assert_eq!(pieces::rise(Slot::RoofHip, 0.0, -0.5), 0.0);
    assert_eq!(pieces::rise(Slot::RoofValley, 0.0, 0.0), 0.0);
    assert_eq!(pieces::rise(Slot::RoofValley, 0.0, -0.5), 1.0);
}

#[test]
fn a_turn_moves_c0_to_each_corner() {
    let corners = [Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.0, -0.5), Vec3::new(0.5, 0.0, 0.5), Vec3::new(-0.5, 0.0, 0.5)];
    for (k, &corner) in corners.iter().enumerate() {
        assert!(turn(k).transform_point3(corners[0]).distance(corner) < 1e-5, "turn {k}");
    }
}

#[test]
fn all_16_corner_combinations_give_the_right_walls_and_corner() {
    for mask in 0..16u8 {
        let corners = Grid::corners(IVec2::new(4, 4));
        let filled: Vec<(i32, i32)> = (0..4).filter(|k| mask & (1 << k) != 0).map(|k| (corners[k].x, corners[k].y)).collect();
        let list = slots(&board(&filled, A), (4, 4));
        let mixed = (0..4).filter(|&k| (mask >> k & 1) != (mask >> ((k + 1) % 4) & 1)).count();
        assert_eq!(count(&list, Slot::WallHalf), mixed, "mask {mask:04b}");
        assert_eq!(list.iter().filter(|s| s.name().starts_with("roof")).count(), mask.count_ones() as usize);
    }
}

#[test]
fn a_row_has_gables_and_an_l_has_a_valley_and_a_hip() {
    let row = board(&[(3, 4), (4, 4), (5, 4)], A);
    assert_eq!(count(&slots(&row, (4, 4)), Slot::RoofSlope), 2);
    assert_eq!(count(&slots(&row, (5, 4)), Slot::RoofGable), 1);
    let l = board(&[(4, 4), (5, 4), (6, 4), (4, 5), (4, 6)], A);
    assert_eq!(count(&slots(&l, (4, 4)), Slot::RoofValley), 1);
    assert_eq!(count(&slots(&l, (3, 3)), Slot::RoofHip), 1);
}

#[test]
fn a_gable_overhangs_open_ground_but_not_a_party_wall() {
    let alone = board(&[(4, 4)], A);
    let gable = placed(&alone, (4, 4)).into_iter().find(|p| p.slot == Slot::RoofGable).unwrap();
    assert_eq!(gable.detail.overhang, [true, true]);

    let mut pair = board(&[(4, 4)], A);
    pair.set(IVec2::new(5, 4), Some(B));
    let toward_b = placed(&pair, (4, 4)).into_iter().find(|p| p.slot == Slot::RoofGable && p.key == A).unwrap();
    assert_eq!(toward_b.detail.overhang, [false, true]);
}

#[test]
fn a_party_wall_between_row_ends_peaks_at_the_ridge() {
    let mut b = board(&[(3, 4), (4, 4)], A);
    b.set(IVec2::new(5, 4), Some(B));
    b.set(IVec2::new(6, 4), Some(B));
    let party = placed(&b, (4, 4)).into_iter().find(|p| p.slot == Slot::PartyWallHalf).unwrap();
    assert_eq!(party.detail.party, [1.0, 0.0]);
}

#[test]
fn a_party_wall_between_parallel_rows_stays_low() {
    let mut b = board(&[(3, 4), (4, 4), (5, 4)], A);
    for x in 3..6 {
        b.set(IVec2::new(x, 5), Some(B));
    }
    let party = placed(&b, (4, 4)).into_iter().find(|p| p.slot == Slot::PartyWallHalf).unwrap();
    assert_eq!(party.detail.party, [0.0, 0.0]);
}
