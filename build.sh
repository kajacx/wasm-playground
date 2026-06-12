#!/usr/bin/sh
set -e

cd guest-a
cargo build --target=wasm32-wasip1
cd ..

cd guest-b
cargo build --target=wasm32-wasip1
cd ..

cd host
cargo run
