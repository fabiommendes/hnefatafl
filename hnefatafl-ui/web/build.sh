#!/usr/bin/env sh
# Build the web version in target/web. It requires the Emscripten SDK (emsdk activate 4.0.9) and
# rustup target add wasm32-unknown-emscripten
set -eu
cd "$(dirname "$0")/../.."

if ! command -v emcc >/dev/null; then
    echo "emcc not found. Run: source <emsdk>/emsdk_env.sh" >&2
    exit 1
fi

target=wasm32-unknown-emscripten
export EMCC_CFLAGS="-sUSE_SDL=2"
export BINDGENFLAGS="-fvisibility=default"
# Do not publish the paths of this computer in the panic messages
export RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$HOME=~"
# Run in the root of the workspace: board-game-rs/.cargo/config.toml has flags for native builds
cargo build --release -p hnefatafl-ui --bin game --target "$target"

mkdir -p target/web
cp hnefatafl-ui/web/index.html "target/$target/release/game.js" "target/$target/release/game.wasm" target/web/
cp hnefatafl-ui/web/licenses.txt target/web/
# Do not process the files with Jekyll in GitHub Pages
touch target/web/.nojekyll
ls -l target/web
