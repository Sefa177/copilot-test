# Flappy Bird

A small Flappy Bird-style game written in Rust with Macroquad. Press **Space** or click to flap; after a crash, press either again to restart.

## Run locally

```sh
cargo run --release
```

Every push starts the GitHub Actions release workflow. It tags that push and publishes native executables for Windows (`.exe`), Linux (no extension), and macOS (Mach-O executable, no extension) as separate GitHub Release assets.
