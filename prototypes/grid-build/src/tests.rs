use std::path::Path;

use bevy::prelude::*;

use crate::cases::{self, turn, Group};
use crate::grid::{Board, Grid, Key};
use crate::library::{Library, Slot, PATH};

const A: Key = Key { family: 0, kind: 0 };
const B: Key = Key { family: 1, kind: 2 };

fn board(points: &[(i32, i32)], key: Key) -> Board {
    let mut board = Board::new(Grid::new(IVec2::splat(10), Vec2::ZERO));
    for &(x, y) in points {
        assert!(board.set(IVec2::new(x, y), Some(key)));
    }
    board
}

fn slots(board: &Board, cell: (i32, i32)) -> Vec<Slot> {
    cases::cell(board, IVec2::new(cell.0, cell.1)).iter().map(|p| p.slot).collect()
}

fn count(list: &[Slot], slot: Slot) -> usize {
    list.iter().filter(|&&s| s == slot).count()
}

#[test]
fn the_library_file_parses_and_its_models_exist() {
    let library = Library::parse(&std::fs::read_to_string(PATH).unwrap()).unwrap();
    for model in library.models() {
        assert!(Path::new("assets/town").join(format!("{model}.glb")).exists(), "{model} is missing");
    }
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
        let b = board(&filled, A);
        let list = slots(&b, (4, 4));
        let mixed = (0..4).filter(|&k| (mask >> k & 1) != (mask >> ((k + 1) % 4) & 1)).count();
        assert_eq!(count(&list, Slot::WallHalf), mixed, "mask {mask:04b}");
        let expected = match mask.count_ones() {
            1 => Some(Slot::CornerOuter),
            3 => Some(Slot::CornerInner),
            2 if mask == 0b0101 || mask == 0b1010 => Some(Slot::CornerDiagonal),
            2 => Some(Slot::JointStraight),
            _ => None,
        };
        let corner_slots = [Slot::CornerOuter, Slot::CornerInner, Slot::CornerDiagonal, Slot::JointStraight];
        let found: Vec<Slot> = list.iter().copied().filter(|s| corner_slots.contains(s)).collect();
        assert_eq!(found, expected.into_iter().collect::<Vec<_>>(), "mask {mask:04b}");
        assert_eq!(list.iter().filter(|s| s.name().starts_with("roof")).count(), mask.count_ones() as usize);
    }
}

#[test]
fn a_single_unit_has_a_gable_roof() {
    let b = board(&[(4, 4)], A);
    for cell in [(4, 4), (3, 4), (3, 3), (4, 3)] {
        assert_eq!(count(&slots(&b, cell), Slot::RoofGable), 1, "cell {cell:?}");
    }
}

#[test]
fn a_row_has_slopes_in_the_middle_and_gables_at_the_ends() {
    let b = board(&[(3, 4), (4, 4), (5, 4)], A);
    let middle = slots(&b, (4, 4));
    assert_eq!(count(&middle, Slot::RoofSlope), 2);
    let end = slots(&b, (5, 4));
    assert_eq!(count(&end, Slot::RoofGable), 1);
    let start = slots(&b, (2, 3));
    assert_eq!(count(&start, Slot::RoofGable), 1);
}

#[test]
fn an_l_has_a_valley_inside_and_a_hip_outside() {
    let b = board(&[(4, 4), (5, 4), (6, 4), (4, 5), (4, 6)], A);
    assert_eq!(count(&slots(&b, (4, 4)), Slot::RoofValley), 1);
    assert_eq!(count(&slots(&b, (3, 3)), Slot::RoofHip), 1);
    assert_eq!(count(&slots(&b, (4, 4)), Slot::CornerInner), 1);
    assert_eq!(count(&slots(&b, (3, 3)), Slot::CornerOuter), 1);
}

#[test]
fn a_block_has_a_flat_middle() {
    let b = board(&[(4, 4), (5, 4), (4, 5), (5, 5)], A);
    assert_eq!(count(&slots(&b, (4, 4)), Slot::RoofFlat), 4);
}

#[test]
fn different_keys_get_a_party_wall_and_separate_roofs() {
    let mut b = board(&[(4, 4)], A);
    b.set(IVec2::new(5, 4), Some(B));
    let placed = cases::cell(&b, IVec2::new(4, 4));
    let party = placed.iter().filter(|p| p.slot == Slot::PartyWallHalf).count();
    assert_eq!(party, 1);
    assert_eq!(placed.iter().filter(|p| p.slot == Slot::WallHalf).count(), 2);
    let roofs: Vec<_> = placed.iter().filter(|p| p.slot.name().starts_with("roof")).collect();
    assert_eq!(roofs.len(), 2);
    assert!(roofs.iter().all(|p| p.slot == Slot::RoofGable));
    assert!(roofs.iter().any(|p| p.group == Group::Roof(0)) && roofs.iter().any(|p| p.group == Group::Roof(1)));
}
