#![feature(test)]
use hnefatafl::game::action::Move;
use hnefatafl::game::Game;

extern crate test;
use test::Bencher;

#[bench]
fn find_all_moves(b: &mut Bencher) {
    let board = Game::new();
    let mut n = 0;

    b.iter(|| {
        let mvs: Vec<Move> = board.iter_valid_attacker_moves().collect();
        n = mvs.len();
    });
    println!("{}", n);
}
