# Roadmap

Partial implementations that remain in the project, ordered by value for the game.

## 1. Exit forts (Copenhagen rule)

Defenders also win when the king is at the edge inside a fort that attackers cannot break, if the king can still move.
Without this rule, the bot and the players must escape through a corner.

- Find the group of defenders connected to the king and the empty cells that it encloses together with the edge.
- The king must be at the edge and have at least one available move inside the enclosed area.
- The fort is unbreakable if attackers cannot capture any of its pieces. Compute a fixed point: start with all pieces of
  the group and remove the ones that have two opposite sides that attackers can use. Repeat until nothing changes, and
  check if the remaining pieces still enclose the king.
- A shieldwall can also capture pieces at the edge, so they need a separate check.
- Start with the examples of the official rules as tests. False positives end a game that is not over, so the algorithm
  must refuse uncertain positions.
- Files: `board-game-rs/src/games/hnefatafl/board_rules.rs`, `board.rs` (`compute_outcome`), and `rules.rs` (a new flag).

## 2. Rules of each variant

All variants except Copenhagen use `Rules::default()`: escape in the corners and king captured by two attackers.
Historical reconstructions of some of them, such as Tablut, use the edges. `Rules` already supports both options.

- Choose a source for each variant, because the reconstructions disagree.
- Add a constructor for each set of rules and one test for each difference.

## 3. Strength of the attackers in the bot

Between equal bots, the defenders win most of the games. At the expert level, attackers scored 13% in 30 games.

- Add features for the progress of the encirclement: gaps between attackers and groups of defenders that are outside.
- Tune the weights automatically (SPSA or a similar method) with `tafl_arena`. Use different weights for each side.
- Add a quiescence search for captures, since the search stops in the middle of exchanges.
- Run the search in a Web Worker, or split it between frames, to increase the number of nodes without freezing the page.

## 4. Search for games that do not alternate turns

`ai/minimax.rs` and `ai/mcts.rs` require `Alternating`. Arimaa does not satisfy it.

- Minimax: only negate the score and swap alpha and beta when `next_player` changes.
- MCTS: store the player in each node and propagate the result from the point of view of that player.
- Test both with a version of `DummyGame` that does not alternate turns.

## 5. Go symmetries

`GoBoard` only has the unit symmetry. The obstacle is the history of hashes used to detect repetitions: after mapping the
board, the old hashes are not valid.

- Either store the history as positions and rebuild the hashes after mapping, or use hashes that can be mapped.
- The tests are disabled in `tests/board/go.rs` with a TODO.

## Smaller items

- `run_games` uses random rollouts in MCTS, which is too slow for Hnefatafl. It needs a limit of moves and a heuristic.
- The `cli` module is empty. Move the shared code of `run_games` and `tafl_arena` there or remove it.
- The `game_chess` feature is not in `game_all`. Its tests pass, but it is not included by default.
