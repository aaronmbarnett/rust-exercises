# Rust exercises

Build a working system one feature at a time. Each course teaches the underlying system, the Rust techniques that make it manageable, and the tradeoffs behind a real deployment.

| Project | What you'll build | Rust you'll practice | Start |
| --- | --- | --- | --- |
| [HTTP server from scratch](http-server-from-scratch/README.md) | A browser-accessible server with file transfers, persistent connections and a bounded worker pool | Borrowing, lifetimes, traits, streaming I/O, errors and safe concurrency | [Stage 1 of 17](http-server-from-scratch/stages/01.md) |
| [SQLite-style database from scratch](sqlite-from-scratch/README.md) | An interactive shell, statement previews and an in-memory table with unique keys | Line I/O, borrowed text, error handling and owned rows | [Stage 1 of 3 available](sqlite-from-scratch/stages/01-shell.md) |

## Your first session

Bring a little Rust. If you can write a function, understand a basic `match` and have seen a reference before, you can start. Each course introduces the system as you build it.

Use stable Rust 1.85 or newer on macOS or Linux (including WSL 2). Choose one block below and run it from this directory. Each project keeps its own progress. All grading runs offline with standard libraries.

### SQLite-style database

The course checker also needs Python 3.8 or newer.

```sh
cd sqlite-from-scratch
cargo test --offline
./course status
./course test
```

The practice test should pass. The first course check **should fail** because the starter hasn't printed a prompt yet. Open [Run a database shell](sqlite-from-scratch/stages/01-shell.md).

### HTTP server

```sh
cd http-server-from-scratch
cargo test --offline
cargo course status
cargo course test
```

The practice test should pass. The first course check **should fail**. You'll write the listener that makes it pass. Open [the first guide](http-server-from-scratch/stages/01.md) and leave the later exercises for when you reach them.
