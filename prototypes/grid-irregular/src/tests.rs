use std::collections::HashMap;

use bevy::prelude::*;

use crate::cases::{self, turn, Placed};
use crate::grid::{Board, Grid, Key};
use crate::params::{Params, PATH};
use crate::pieces::{self, Detail, Slot};
use crate::roofs::{Model, Plan, RoofStyle};

const A: Key = Key { family: 0, kind: 0 };
const B: Key = Key { family: 1, kind: 2 };
const SIZE: i32 = 10;

fn square() -> Board {
    Board::new(Grid::square(IVec2::splat(SIZE), Vec2::ZERO))
}

fn put(board: &mut Board, points: &[(i32, i32)], key: Key) {
    for &(x, y) in points {
        let id = board.grid.square_point(IVec2::new(x, y));
        assert!(board.set(id, Some(key)));
    }
}

fn board(points: &[(i32, i32)], key: Key) -> Board {
    let mut b = square();
    put(&mut b, points, key);
    b
}

fn cell_id(cell: (i32, i32)) -> usize {
    (cell.1 * (SIZE - 1) + cell.0) as usize
}

/// Cell (i, j) of the square test grid has the corners (i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1).
fn placed_with(board: &Board, cell: (i32, i32), style: RoofStyle) -> Vec<Placed> {
    cases::cell(board, &Plan::new(board, style), &Params::default(), cell_id(cell))
}

fn placed(board: &Board, cell: (i32, i32)) -> Vec<Placed> {
    placed_with(board, cell, RoofStyle::Townscaper)
}

fn model(board: &Board, point: (i32, i32)) -> Model {
    Plan::new(board, RoofStyle::Townscaper).model(board.grid.square_point(IVec2::new(point.0, point.1)))
}

fn block(x: std::ops::Range<i32>, y: std::ops::Range<i32>) -> Vec<(i32, i32)> {
    y.flat_map(|j| x.clone().map(move |i| (i, j))).collect()
}

fn slots(board: &Board, cell: (i32, i32)) -> Vec<Slot> {
    placed(board, cell).iter().map(|p| p.slot).collect()
}

fn count(list: &[Slot], slot: Slot) -> usize {
    list.iter().filter(|&&s| s == slot).count()
}

fn signed_area(quad: &[Vec2; 4]) -> f32 {
    (0..4).map(|k| quad[k].perp_dot(quad[(k + 1) % 4])).sum::<f32>() * 0.5
}

#[test]
fn the_params_file_parses() {
    Params::parse(&std::fs::read_to_string(PATH).unwrap()).unwrap();
}

#[test]
fn every_slot_builds_whole_triangles() {
    let params = Params::default();
    for slot in Slot::ALL {
        for (_, mesh) in pieces::piece(slot, Detail::preview(slot, &params), &params) {
            assert_eq!(mesh.positions.len() % 3, 0, "{}", slot.name());
            assert_eq!(mesh.positions.len(), mesh.uvs.len(), "{}", slot.name());
            assert!(mesh.positions.iter().all(|p| p.is_finite()), "{}", slot.name());
        }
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
fn the_square_grid_keeps_the_standard_corner_order() {
    let grid = square().grid;
    let quad = grid.quad(0);
    assert_eq!(quad, [Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(0.0, 1.0)]);
}

#[test]
fn the_townscaper_grid_is_all_quads_that_fit_together() {
    for seed in 1..6 {
        let grid = Grid::townscaper(6, 2.0, seed, 60);
        assert!(grid.cells.len() > 300, "seed {seed}: {} cells", grid.cells.len());
        let mut edges: HashMap<(usize, usize), usize> = HashMap::new();
        for c in 0..grid.cells.len() {
            assert!(signed_area(&grid.quad(c)) > 0.05, "seed {seed}: cell {c} is flipped or too small");
            let cell = grid.cells[c];
            for k in 0..4 {
                let (a, b) = (cell[k], cell[(k + 1) % 4]);
                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        assert!(edges.values().all(|&n| n == 1 || n == 2), "seed {seed}: an edge has more than 2 cells");
        for p in (0..grid.points.len()).filter(|&p| grid.fillable(p)) {
            let valence = grid.neighbors(p).len();
            assert!((3..=6).contains(&valence), "seed {seed}: point {p} has {valence} neighbors");
            assert_eq!(grid.cells_around(p).len(), valence, "seed {seed}: point {p} is not surrounded by cells");
        }
    }
}

#[test]
fn the_townscaper_grid_is_the_same_for_the_same_seed() {
    let (a, b) = (Grid::townscaper(6, 2.0, 7, 60), Grid::townscaper(6, 2.0, 7, 60));
    assert_eq!(a.cells, b.cells);
    assert_eq!(a.points, b.points);
}

#[test]
fn opposite_lines_on_the_square_grid_are_straight() {
    let grid = square().grid;
    let p = grid.square_point(IVec2::new(4, 4));
    let east = grid.square_point(IVec2::new(5, 4));
    let west = grid.square_point(IVec2::new(3, 4));
    assert_eq!(grid.opposite(p, east), Some(west));
}

#[test]
fn all_16_corner_combinations_give_the_right_walls_and_roof_quarters() {
    for mask in 0..16u8 {
        let corners = [(4, 4), (5, 4), (5, 5), (4, 5)];
        let filled: Vec<(i32, i32)> = (0..4).filter(|k| mask & (1 << k) != 0).map(|k| corners[k]).collect();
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
fn a_party_wall_between_row_ends_peaks_at_the_ridge() {
    let mut b = board(&[(3, 4), (4, 4)], A);
    put(&mut b, &[(5, 4), (6, 4)], B);
    let party = placed(&b, (4, 4)).into_iter().find(|p| p.slot == Slot::PartyWallHalf).unwrap();
    assert_eq!(party.detail.party, [Params::default().roof_rise, 0.0]);
}

#[test]
fn buildings_get_a_roof_model_from_their_shape() {
    assert_eq!(model(&board(&[(3, 4), (4, 4), (5, 4)], A), (4, 4)), Model::Rows);
    assert_eq!(model(&board(&block(3..5, 4..6), A), (3, 4)), Model::Strip);
    assert_eq!(model(&board(&block(3..6, 4..6), A), (3, 4)), Model::Strip);
    assert_eq!(model(&board(&block(3..6, 3..6), A), (3, 4)), Model::Terrace);
    let mut tail = block(3..6, 4..6);
    tail.push((3, 6));
    assert_eq!(model(&board(&tail, A), (3, 4)), Model::Terrace);
}

#[test]
fn a_strip_has_one_ridge_down_the_middle_and_gables_at_the_ends() {
    let r = Params::default().roof_rise;
    let b = board(&block(3..6, 4..6), A);
    for p in placed(&b, (3, 4)).iter().filter(|p| p.slot == Slot::RoofStrip) {
        assert_eq!(p.detail.heights[0], r, "points are one step up");
        assert_eq!(p.detail.heights[2], 2.0 * r, "the ridge passes the center of a full cell");
    }
    let end = placed(&b, (5, 4));
    let gable = end.iter().find(|p| p.slot == Slot::WallHalf).unwrap();
    let [low, high] = gable.detail.fill;
    assert!((low - r).abs() < 0.05 && (high - 2.0 * r).abs() < 0.05, "the end wall rises to just under the ridge: {low} {high}");
    let side = placed(&b, (4, 3));
    assert!(side.iter().filter(|p| p.slot == Slot::WallHalf).all(|p| p.detail.fill == [0.0, 0.0]), "the side walls stay at the eave");
}

#[test]
fn a_terrace_is_flat_with_a_parapet() {
    let params = Params::default();
    let b = board(&block(3..6, 3..6), A);
    let cell = placed(&b, (2, 3));
    assert!(cell.iter().filter(|p| p.slot == Slot::WallHalf).all(|p| p.detail.fill == [params.terrace_parapet; 2]));
    assert!(placed(&b, (3, 3)).iter().filter(|p| p.slot == Slot::RoofTerrace).all(|p| p.detail.heights == [0.0; 4]));
}

#[test]
fn simple_roofs_keep_flat_tops_inside_blocks() {
    let b = board(&block(3..5, 4..6), A);
    let slots: Vec<Slot> = placed_with(&b, (3, 4), RoofStyle::Simple).iter().map(|p| p.slot).collect();
    assert_eq!(count(&slots, Slot::RoofFlat), 4);
}

#[test]
fn every_townscaper_cell_builds_with_a_random_town() {
    let grid = Grid::townscaper(6, 2.0, 3, 60);
    let mut board = Board::new(grid);
    let keys = [A, B];
    for p in 0..board.grid.points.len() {
        if p % 3 != 0 {
            board.set(p, Some(keys[p % 2]));
        }
    }
    let params = Params::default();
    let plan = Plan::new(&board, RoofStyle::Townscaper);
    for c in 0..board.grid.cells.len() {
        for placed in cases::cell(&board, &plan, &params, c) {
            for (_, mesh) in pieces::piece(placed.slot, placed.detail, &params) {
                assert!(mesh.positions.iter().all(|p| p.is_finite()));
            }
        }
    }
}
