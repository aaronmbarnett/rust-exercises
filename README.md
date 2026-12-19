# Rust exercises

Build a working system one feature at a time. Each course teaches the underlying system, the Rust techniques that make it manageable, and the tradeoffs behind a real deployment.

| Project | What you'll build | Rust you'll practice | Start |
| --- | --- | --- | --- |
| [HTTP server from scratch](http-server-from-scratch/README.md) | A browser-accessible server with file transfers, persistent connections and a bounded worker pool | Borrowing, lifetimes, traits, streaming I/O, errors and safe concurrency | [Stage 1 of 17](http-server-from-scratch/stages/01.md) |

## Your first session

Bring a little Rust. If you can write a function, understand a basic `match` and have seen a reference before, you can start. The lessons explain networking from the first connection and revisit ownership as the server grows.

Use stable Rust 1.85 or newer on macOS or Linux (including WSL 2). From this directory, run the following commands.

```sh
cd http-server-from-scratch
cargo test --offline
cargo course status
cargo course test
```

The practice test should pass. The first course check **should fail**. You'll write the listener that makes it pass. Open [the first guide](http-server-from-scratch/stages/01.md) and leave the later exercises for when you reach them.

All grading runs locally using the Rust standard library. No accounts, containers or external services are required. Each project keeps its own progress and has its own Cargo commands.
