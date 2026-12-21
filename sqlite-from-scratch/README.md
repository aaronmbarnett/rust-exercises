# Build a SQLite-style database in Rust

[All exercises](../README.md) · [Start stage 1](stages/01-shell.md) · [Behavior contract](stages/contract.md)

If you try to add a second user with the same ID, can you prove the first user's name survived? Build a database small enough to trace that decision from the prompt all the way to the stored row.

Across these three lessons you'll build a program called `db` that can

- run an interactive shell and accept a script through a pipe,
- explain what an insert or scan would do before it runs,
- keep a table of users in memory, reject duplicate keys and list rows in numeric order.

You'll practice Rust I/O, borrowing text, returning errors and choosing which values need to live for a whole session. The project borrows ideas from SQLite. It uses a small teaching language and stores nothing on disk. It can't read SQLite files or run general SQL. This installment ends after stage 3.

## How to learn from the checks

Write the program and your own tests. Predict the response before you run each example. When you get a different answer, find the first difference between the expected and received output. Then use the input in the trace to reproduce it. You're welcome to [read the checks](tester/stages/). They sample the rules, so try an input they missed. For extra practice, disable inline completions here and ask assistants to explain a compiler diagnostic or question your design.

## Prerequisites

Bring basic functions, loops, `match` and some familiarity with references. No database background is expected.

- macOS or Linux, including WSL 2, with a shell such as Bash or Zsh and `printf`.
- Stable Rust 1.85 or newer with Cargo and a working linker. This package uses edition 2024 and only the standard library.
- Python 3.8 or newer as `python3` for the local grader. It uses only the Python standard library.
- Optional tools are rustfmt, Clippy and rustup with local Rust documentation. Once the tools are installed, everything required works offline. You won't need SQLite, a server or a package download.

## Get started

1. From the repository root enter `sqlite-from-scratch/`. Run **all course commands from this directory**.
2. Check your tools, run the practice test and see where the starter fails.

   ```sh
   rustc --version
   python3 --version
   cargo test --offline
   ./course status
   ./course test
   ```

3. Look for `bytes_and_chars_can_differ ... ok` and an arrow beside stage 1. The first course check **should fail**. Expect `Expected b'db> ', received b''` and `Start with stages/01-shell.md`. A missing tool or compiler error is a setup problem.
4. Read [Run a database shell](stages/01-shell.md) and edit [src/main.rs](src/main.rs). Make the prompt visible first. Use `cargo check --offline` while editing. When the stage passes, the runner points to the next guide.

## Course checks

| Command | Effect |
| --- | --- |
| `./course status` | Show saved passes and the next guide. |
| `./course test` | Build offline and retest through the next stage. Once complete, rerun all stages. |
| `./course test 2` | Run stages 1 and 2 and record consecutive passes. |
| `./course test 2 --only` | Run just stage 2 without saving progress. |
| `./course test -v` | Show recent exchanges on success too. |
| `./course test 3 --only --seed 19` | Replay stage 3's shuffled inserts in a repeatable order. |
| `./course test 3 --release` | Run all stages using Cargo's optimized release build. |
| `./course reset` | Forget progress, keeping your code and tests. |

The runner saves the highest passed stage in `.course-progress.json`. A failure stops the run and preserves earlier progress. A regression means a stage that passed before now fails. Each check runs the compiled program in a temporary directory. You can keep your own shell open because processes have separate tables.

The grader uses pipes, waiting up to three seconds per response. It shows recent input, output and errors on failure. In a trace, `b'db> '` means four bytes including a trailing space. `\n` represents a line feed and `\x00` a zero byte. A panic fails the check. Builds forbid unsafe Rust and treat compiler warnings as errors. Debug is the default. Try the release build too, since Cargo's default overflow checks differ between profiles.

## Rust experiments

Each guide includes short programs you can change without touching the database. From `sqlite-from-scratch/`, run `mkdir -p target` once. Save one example at a time in `target/try.rs`. Replace its contents for the next experiment. Cargo ignores this scratch file during builds and `cargo clean` removes it.

For examples with `fn main()`, run the following command. The `&&` keeps an old program from running if compilation fails.

```sh
rustc --edition=2024 target/try.rs -o target/try-it && ./target/try-it
```

For an example with `#[test]` instead of `main`, add `--test` to build a test runner.

```sh
rustc --edition=2024 --test target/try.rs -o target/try-it && ./target/try-it
```

### Reading Rust documentation offline

If you have the local docs, `rustup doc --std --path` prints the path to an HTML index. Open it in a browser and search for `Stdin`. Find `read_line` under Methods. Start with the signature. What does the method borrow? What comes back on success? Read the description and any **Errors** or **Panics** section. Check whether the example's handling of errors fits an interactive shell.

## Your Rust tests

`cargo test --offline` runs your Rust tests independently of the grader. A **crate** is a unit Rust compiles. This package has a binary crate rooted at `src/main.rs` and a library crate rooted at `src/lib.rs`.

- A **unit test** lives beside the code in a `#[cfg(test)] mod tests` block. It can reach private functions. [Stage 1](stages/01-shell.md#test-your-own-code) walks you through your first one.
- An **integration test** in `tests/` is a separate crate. It can use the library's public items. [practice.rs](tests/practice.rs) demonstrates a passing test using standard strings.
- `cargo test --offline bytes_and_chars -- --nocapture` filters test names by substring and shows output from passing tests. Check which names actually ran. A filter matching nothing can still report success.
- If installed, use `cargo fmt --check` to check formatting and `cargo clippy --offline --all-targets -- -D warnings` for stricter linting. Keep tests of your own design. They can narrow a shell failure down to one decision.

## Stage map

| Stage | What you'll build | Rust practice |
| --- | --- | --- |
| [1 · Run a database shell](stages/01-shell.md) | A prompt, `.tables` and `.exit` | Flushing, line buffers, exit status |
| [2 · Explain a statement](stages/02-explain.md) | A parser with a visible preview | Borrowed words, enums, UTF-8 byte limits |
| [3 · Store and scan rows](stages/03-table.md) | A single table with a unique ID per row | Ownership across commands and shared reads |

The [contract](stages/contract.md) collects the exact rules and the changes between stages. Finish with the [review checkpoint](stages/review.md).

## Glossary

| Term | Meaning here |
| --- | --- |
| Session | One run of `db`, ending at `.exit` or end of input |
| Shell | The part that reads lines, handles dot commands and prints answers |
| Statement | An instruction to insert a row or read the table |
| Preview | A description of a valid statement without running it |
| Row | One user's ID and name |
| Primary key | The numeric ID that uniquely identifies a row |
| Scan | A visit to every stored row |

## Optional references

- [The Rust Book](https://doc.rust-lang.org/book/) covers ownership, enums, errors and [test organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html). The [standard library](https://doc.rust-lang.org/std/) documents each API. The guides summarize the APIs as you go. If you have rustup, check that the rust-docs component is installed before going offline to read the full examples locally.
- [Rust 1.85 and edition 2024](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/), [Cargo layout](https://doc.rust-lang.org/cargo/guide/project-layout.html), [profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) and [lint settings](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section) explain the build choices.
- Follow the [Rust Style Guide](https://doc.rust-lang.org/style-guide/), [Clippy guidance](https://doc.rust-lang.org/clippy/usage.html) and [Rust API Guidelines for documentation](https://rust-lang.github.io/api-guidelines/documentation.html). For a public function, use `///` to describe its purpose and add `# Errors` or `# Panics` sections where applicable.
- Compare the [SQLite command-line shell](https://sqlite.org/cli.html), [engine architecture](https://sqlite.org/arch.html) and [EXPLAIN](https://sqlite.org/lang_explain.html) with your design.

## Layout

| Path | Purpose |
| --- | --- |
| [src/](src/) and [tests/](tests/) | Your implementation and Rust tests |
| [stages/](stages/) and [examples/](examples/) | Guides, contract and a sample session |
| [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock) | Rust package and locked build |
| [course](course) and [course.json](course.json) | Grading commands and build profiles |
| [tester/harness.py](tester/harness.py) and [tester/stages/](tester/stages/) | Shell driver and checks you can inspect |
