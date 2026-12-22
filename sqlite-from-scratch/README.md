# Build a SQLite-style database in Rust

[All exercises](../README.md) · [Start stage 1](stages/01-shell.md) · [Behavior contract](stages/contract.md)

In this course you build `db`, a small database that you control from an interactive prompt. It has one table, `users`, and keeps its rows in memory.

The project borrows ideas from SQLite but uses its own tiny language. It doesn't save data to disk, read SQLite files or run SQL.

## Stages

| Stage | What you'll build | Rust you'll practice |
| --- | --- | --- |
| [1 · Run a database shell](stages/01-shell.md) | A prompt with two commands, `.tables` and `.exit` | Reading input, flushing output, exit status |
| [2 · Explain a statement](stages/02-explain.md) | A parser that shows what a statement would do | Enums, error handling, UTF-8 text |
| [3 · Store and scan rows](stages/03-table.md) | A table that rejects duplicate IDs | Ownership and borrowing |

After stage 3, finish with the [review page](stages/review.md).

## Prerequisites

You need to know basic Rust functions, loops, `match` and references. You don't need to know anything about databases.

Install the following tools:

- macOS or Linux, including WSL 2, with a shell such as Bash or Zsh
- Stable Rust 1.85 or newer, with Cargo and a working linker
- Python 3.8 or newer, available as `python3`, to run the checks

After that, everything works offline.

## Get started

1. From the repository root, go to the course directory. Run every course command from there.

   ```sh
   cd sqlite-from-scratch
   ```

2. Run the practice test. It passes if Rust is set up correctly.

   ```sh
   cargo test --offline
   ```

3. Run the course checks. The first one fails, because you haven't written the prompt yet.

   ```sh
   ./course test
   ```

   Look for `Expected b'db> ', received b''`. If you see a compiler error or a missing tool instead, fix your setup first.

4. Open [stage 1](stages/01-shell.md) and start editing [src/main.rs](src/main.rs).

## Course commands

| Command | Effect |
| --- | --- |
| `./course status` | Shows which stages you've passed. |
| `./course test` | Checks every stage up to your current one. |
| `./course test 2` | Checks stages 1 and 2. |
| `./course test 2 --only` | Checks only stage 2 and doesn't save progress. |
| `./course test -v` | Shows the input and output of each check, even if it passes. |
| `./course test 3 --only --seed 19` | Repeats the random row order from a run with seed 19. |
| `./course test 3 --release` | Checks the optimized release build. |
| `./course reset` | Clears your progress but keeps your code. |

## When a check fails

Find the first difference between the expected and received output, then type the same input into your own shell.

- `b'db> '` means the four bytes `db> `, including the space. `\n` is a line feed and `\x00` is a zero byte.
- Each reply must arrive within three seconds.
- A panic fails the check.
- Compiler warnings count as errors, so remove unused code before you run anything. `unsafe` code isn't allowed.

The checks only sample the rules, so also try inputs of your own. You can [read the checks](tester/stages/) at any time.

For help with scratch programs, Rust tests and offline documentation, see [Rust notes](rust-notes.md).
