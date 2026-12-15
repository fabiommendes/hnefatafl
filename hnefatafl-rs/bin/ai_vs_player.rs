use hnefatafl::{
    bot::{attack_bot, AskHuman},
    game::{Challenge, MatchOf},
};

fn main() {
    let bot = attack_bot();
    let human = AskHuman::new();

    let mut challenge = Challenge::new(MatchOf {
        attacker: bot,
        defender: human,
    });

    loop {
        let _ = challenge.play_turns(1);
    }
}
