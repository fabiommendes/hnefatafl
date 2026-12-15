use hnefatafl::bot::bot::Bot;
use hnefatafl::bot::{attack_bot, defense_bot};
use hnefatafl::game::game::Game;
use hnefatafl::game::player::Side;

fn main() {
    let attack = attack_bot;
    let defense = defense_bot;
    // let attack = || RandomBot::new();
    // let defense = || RandomBot::new();

    let mut defender_wins = 0;
    let mut attacker_wins = 0;
    let n_samples = 100;

    // let mut attacker = attack();
    // let mut defender = defense();
    // animate(&mut attacker, &mut defender);

    for i in 0..n_samples {
        let mut game: Game = Game::new();
        let mut attacker = attack();
        let mut defender = defense();

        if i % 100 == 0 {
            println!("iter {}", i);
        }

        loop {
            let mv = attacker.propose_move(&game).unwrap();
            let _ = game.play_move(mv, &mut ());
            if game.winner().is_none() {
                let mv = defender.propose_move(&game).unwrap();
                let _ = game.play_move(mv, &mut ());
            }

            match game.winner() {
                Some(Side::Attacker) => {
                    attacker_wins += 1;
                    break;
                }
                Some(Side::Defender) => {
                    defender_wins += 1;
                    break;
                }
                _ => (),
            }
        }
    }
    println!("Attack : {:?}", attacker_wins);
    println!("Defense: {:?}", defender_wins);
}
