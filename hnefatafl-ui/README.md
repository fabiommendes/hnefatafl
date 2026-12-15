# Hnefatafl

Hnefatafl with the Copenhagen rules, against a bot or another player in the same device. It is written in Rust with the
Pyxel engine.

## Setup

board-game-rs and pyxel are submodules, and pyxel needs a small patch:

    git clone --recurse-submodules https://github.com/fabiommendes/hnefatafl.git
    cd hnefatafl
    git -C pyxel apply ../patches/pyxel.patch

## Controls

Use the mouse, a touch screen, or the keyboard:

| Key            | Action                                   |
|----------------|------------------------------------------|
| Arrows         | Move the focus                           |
| Enter or Space | Choose an option, or select and move a piece |
| U or Backspace | Undo                                     |
| M              | Return to the menu                       |

## Desktop

    cargo run --release -p hnefatafl-ui

## Web

It requires the Emscripten SDK. The last version tested is 4.0.9.

    rustup target add wasm32-unknown-emscripten
    source <emsdk>/emsdk_env.sh
    ./hnefatafl-ui/web/build.sh

The result is a static site in `target/web`. Open it with an HTTP server, such as `python3 -m http.server -d target/web`.

## Levels

They are defined in `board_game::ai::tafl::Level` and use a limit of positions rather than time, so they have the same
strength in all devices. Score of each level against the previous one, playing both sides:

| Level  | Opponent | Score | Games |
|--------|----------|-------|-------|
| Easy   | random   | 97%   | 100   |
| Medium | Easy     | 86%   | 100   |
| Hard   | Medium   | 70%   | 100   |
| Expert | Hard     | 88%   | 60    |

Reproduce it with:

    cargo run --release -p board-game-tafl --bin tafl_arena -- random easy medium hard expert

The bot defends better than it attacks: between two experts, the attackers scored 13% in 30 games.

Exit forts are not implemented. See `docs/roadmap.md`.
