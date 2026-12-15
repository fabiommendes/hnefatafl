//! Rules of a game session between a human and the bot or between two humans in the same device.
use board_game::ai::tafl::{Level, TaflBot};
use board_game::ai::Bot;
use board_game::board::{Board, Outcome, Player};
use board_game::games::hnefatafl::*;
use internal_iterator::InternalIterator;
use rand::rngs::SmallRng;
use rand::SeedableRng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opponent {
    Bot(Level),
    Human,
}

/// Choices made before the game starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub side: Player,
    pub opponent: Opponent,
}

pub struct Session {
    setup: Setup,
    board: TaflBoard<11>,
    bot: Option<TaflBot<SmallRng>>,
    /// Boards before each move
    past: Vec<(TaflBoard<11>, Option<Move<11>>)>,
    last_move: Option<Move<11>>,
    selected: Option<Coord<11>>,
}

impl Session {
    pub fn new(setup: Setup) -> Self {
        let bot = match setup.opponent {
            Opponent::Bot(level) => Some(TaflBot::new(level, SmallRng::from_entropy())),
            Opponent::Human => None,
        };
        Self {
            setup,
            board: copenhagen(),
            bot,
            past: vec![],
            last_move: None,
            selected: None,
        }
    }

    pub fn board(&self) -> &TaflBoard<11> {
        &self.board
    }

    pub fn last_move(&self) -> Option<Move<11>> {
        self.last_move
    }

    pub fn selected(&self) -> Option<Coord<11>> {
        self.selected
    }

    pub fn is_bot_turn(&self) -> bool {
        self.bot.is_some() && !self.board.is_done() && self.board.next_player() != self.setup.side
    }

    /// Destinations of the selected piece.
    pub fn destinations(&self) -> Vec<Coord<11>> {
        let mut destinations = vec![];
        if let Some(iter) = self
            .selected
            .and_then(|pos| self.board.available_destinations_from(pos))
        {
            iter.for_each(|pos| destinations.push(pos));
        }
        destinations
    }

    /// Select a piece of the current player or move the selected piece.
    pub fn touch(&mut self, pos: Coord<11>) {
        if self.board.is_done() || self.is_bot_turn() {
            return;
        }
        if self.destinations().contains(&pos) {
            let start = self.selected.unwrap();
            self.play(Move::try_new(start, pos).unwrap());
            return;
        }
        let player = self.board.next_player();
        let is_own = self.board.pieces()[pos].map_or(false, |piece| piece.side() == player);
        self.selected = Some(pos).filter(|_| is_own && self.selected != Some(pos));
    }

    /// Choose and play the bot move. It blocks until the end of the search.
    pub fn play_bot(&mut self) {
        if !self.is_bot_turn() {
            return;
        }
        if let Some(bot) = &mut self.bot {
            let mv = bot.select_move(&self.board).unwrap();
            self.play(mv);
        }
    }

    pub fn can_undo(&self) -> bool {
        match self.bot {
            // The first move of the bot cannot be undone
            Some(_) => self
                .past
                .iter()
                .any(|(board, _)| board.next_player() == self.setup.side),
            None => !self.past.is_empty(),
        }
    }

    /// Return to the last decision of the human player.
    pub fn undo(&mut self) {
        if !self.can_undo() {
            return;
        }
        while let Some((board, last_move)) = self.past.pop() {
            self.board = board;
            self.last_move = last_move;
            self.selected = None;
            if !self.is_bot_turn() {
                break;
            }
        }
    }

    /// Explain how the game ended.
    pub fn end_reason(&self) -> Option<&'static str> {
        let outcome = self.board.outcome()?;
        Some(match self.board.get_king() {
            None => "King captured",
            Some(pos) if self.board.is_king_victory(pos) => "King escaped",
            _ if self.board.is_exit_fort_victory() => "Exit fort",
            _ if self.board.repetitions() >= 3 => "Third repetition",
            _ if outcome == Outcome::WonBy(Player::A) && self.board.is_encircled() => {
                "Defenders encircled"
            }
            _ => "No moves left",
        })
    }

    fn play(&mut self, mv: Move<11>) {
        let before = (self.board.clone(), self.last_move);
        self.board
            .play(mv)
            .expect("only available moves are played");
        self.past.push(before);
        self.last_move = Some(mv);
        self.selected = None;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn session(side: Player, opponent: Opponent) -> Session {
        Session::new(Setup { side, opponent })
    }

    fn touch(session: &mut Session, positions: &[(usize, usize)]) {
        for &(x, y) in positions {
            let pos = session.board.coord(x, y);
            session.touch(pos);
        }
    }

    #[test]
    fn select_and_move_piece() {
        let mut session = session(Player::A, Opponent::Human);

        touch(&mut session, &[(5, 5)]);
        assert_eq!(session.selected(), None, "piece of the other player");
        touch(&mut session, &[(3, 0), (3, 0)]);
        assert_eq!(
            session.selected(),
            None,
            "second touch removes the selection"
        );

        touch(&mut session, &[(3, 0), (3, 2)]);
        assert_eq!(session.board().next_player(), Player::B);
        assert_eq!(
            session.last_move().unwrap().end(),
            session.board().coord(3, 2)
        );
        session.undo();
        assert_eq!(session.board(), &copenhagen());
        assert!(!session.can_undo());
    }

    #[test]
    fn bot_answers_and_undo_returns_to_human() {
        let mut session = session(Player::A, Opponent::Bot(Level::Easy));
        touch(&mut session, &[(3, 0), (3, 2)]);
        assert!(session.is_bot_turn());
        touch(&mut session, &[(5, 3)]);
        assert_eq!(session.selected(), None, "wait for the bot");

        session.play_bot();
        assert_eq!(session.board().next_player(), Player::A);
        session.undo();
        assert_eq!(session.board(), &copenhagen());
    }

    #[test]
    fn first_move_of_the_bot_is_not_undone() {
        let mut session = session(Player::B, Opponent::Bot(Level::Easy));
        assert!(session.is_bot_turn());
        session.play_bot();
        assert!(!session.can_undo());
    }
}
