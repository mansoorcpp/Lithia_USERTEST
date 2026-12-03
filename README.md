# Lithia user test

The cheat sheet is `Lithia-API-reference-1-page.pdf`.

| Task | File | Run with |
|---|---|---|
| A | `src/main.rs` | `cargo run` |
| 2 | `src/bin/task2.rs` | `cargo run --bin task2` |
| B1, B2, B3 (window) | `ui-tasks/src/bin/b1.rs`, `b2.rs`, `b3.rs` | `cd ui-tasks` then `cargo run --bin b1` (or `b2`, `b3`) |

Task B opens a small window. On Linux it needs `libgtk-3-dev`. Without a screen, use Docker, see `ui-tasks/README.md`.

## Docker for Task A and 2

    docker build -f DockerFile -t lithia-test .
    docker run -it lithia-test

Inside the container you are in the repo folder, with cargo, rustfmt and vim installed.
