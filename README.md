# Flappy Rust

A Flappy Bird clone written in Rust using [macroquad](https://github.com/not-fl3/macroquad).

## Gameplay

Flap the bird to dodge the pipes and rack up points. Hit a pipe, the ground, or the ceiling and it's game over.

- **Space** or **Left Click** — flap
- **Space** or **Left Click** (on game over screen) — restart

## Running locally

```bash
cargo run
```

## Building for the web (WASM)

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

The resulting `.wasm` file (in `target/wasm32-unknown-unknown/release/`) can be served with an `index.html` that loads macroquad's JS loader.

## Tech

- Rust
- [macroquad](https://crates.io/crates/macroquad) for windowing, rendering, and input
