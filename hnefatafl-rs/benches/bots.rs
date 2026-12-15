#![feature(test)]
use hnefatafl::bot::RandomBot;
use hnefatafl::game::{Challenge, MatchOf};

extern crate test;
use test::Bencher;

#[bench]
fn bench_random_bot(b: &mut Bencher) {
    b.iter(|| {
        let attacker = RandomBot::new();
        let defender = RandomBot::new();
        let mut challenge = Challenge::new(MatchOf { attacker, defender });
        challenge.play_rounds(100)
    })
}
