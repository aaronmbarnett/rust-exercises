# Testing your server

[Course guide](README.md) · [Server contract](contract.md) · [Start stage 1](stages/01.md)

Every stage asks you to write tests of your own. The course checks tell you *whether* your server behaves correctly. Your own tests tell you *which part* is wrong, and they let you check a parser or a buffer with inputs that would be awkward to produce over a real connection. This page explains where tests go, how to run them and what makes a test worth keeping. Each stage's **Test it** section teaches one more technique at the point where you first need it. Come back here when you want to look something up.

## Three kinds of checks

Your project has three places where tests live. The difference between them is how much of your code each one can see.

| Kind | Where it goes | What it can call | How to run it |
| --- | --- | --- | --- |
| Unit test | A `#[cfg(test)] mod tests` block at the bottom of the file it tests, such as `src/main.rs` or a module of the library | Everything in that file, including private functions | `cargo test` |
| Integration test | A file of its own in `tests/`, such as `tests/line.rs` | Only the public items of the `http_server` library | `cargo test`, or `cargo test --test line` for one file |
| Course check | `tests/course/`, provided with the course | Your compiled `server` program, plus the library's public items | `cargo course test N` |

The split follows from how the package is built. It contains two crates: the `server` binary, whose root is `src/main.rs`, and the `http_server` library, whose root is `src/lib.rs`. Cargo compiles each file in `tests/` as a separate crate that depends on the library, the same way another project would. Nothing can depend on a binary, so an integration test can't reach any code in `src/main.rs`, public or not.

This shapes how you organize your server. Code that lives in `src/main.rs` can only be tested by unit tests in that same file. That's fine for small pieces, such as stage 1's argument parsing. As the server grows, it helps to move parsing and response logic into modules of the library, where both kinds of test can reach them. The course's own checkpoints live in `src/lib.rs` for the same reason: the grader is an integration test.

Read the course checks whenever you like, because they're the exact specification. Don't edit them. `cargo test` skips them because they only build with the `course` feature, so they never get in the way of your own tests.

## The parts of a test

Here is a small function with two unit tests. The function has nothing to do with HTTP, so you can focus on the testing parts.

```rust
fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_letter_of_each_word() {
        assert_eq!(initials("Grace Brewster Hopper"), "GBH");
    }

    #[test]
    fn extra_spaces_do_not_create_empty_initials() {
        let result = initials("  Ada   Lovelace ");
        assert_eq!(result, "AL", "input had leading, repeated and trailing spaces");
    }
}
```

Each piece has a job:

- `#[cfg(test)]` tells the compiler to include the module only when it builds tests. `cargo build` and `cargo run` leave it out, so test code never ends up in your server.
- `mod tests` is an ordinary module. The name `tests` is only a convention.
- `use super::*` brings everything from the parent module, the rest of the file, into scope. A child module can see its parent's private items, which is why a unit test can call a private function.
- `#[test]` marks a function for the test runner to call. A test passes if it returns normally and fails if it panics.
- `assert_eq!(left, right)` panics when the two values differ. It prints both values, so they need to implement `Debug`. Anything after the two values is a message in `format!` style that's added to the report. `assert!(condition)` and `assert_ne!(left, right)` work the same way.

Both tests pass. To see what a failure looks like, change the expected value in the second test from `"AL"` to `"ALX"` and run `cargo test` again. The report shows the test's name, the file and line of the assertion, your message and both values:

```text
---- tests::extra_spaces_do_not_create_empty_initials stdout ----

thread 'tests::extra_spaces_do_not_create_empty_initials' panicked at src/main.rs:19:9:
assertion `left == right` failed: input had leading, repeated and trailing spaces
  left: "AL"
 right: "ALX"
```

Change the value back when you're done.

### Tests that return a result

A test can also return `Result`. Then `?` works inside it, and an `Err` fails the test and prints the error. This keeps tests that do several I/O steps readable, because you don't need an `unwrap` on every line.

```rust
use std::io::{self, Read};

#[test]
fn reads_a_short_input() -> io::Result<()> {
    let mut text = String::new();
    io::Cursor::new("hello").read_to_string(&mut text)?;
    assert_eq!(text, "hello");
    Ok(())
}
```

## Running tests

`cargo test` builds every test target and runs them all. Its output has one section per test binary. In this course you'll see `unittests src/lib.rs`, `unittests src/main.rs`, one section for each file in `tests/`, and `Doc-tests http_server`, which runs code examples written in the library's documentation comments.

You'll often want to run fewer tests. Arguments before a `--` go to Cargo, and arguments after it go to the test program itself:

| Command | What it runs |
| --- | --- |
| `cargo test` | All unit, integration and documentation tests. Course checks are skipped. |
| `cargo test initials` | Only tests whose full name contains `initials`. The full name includes the module path, such as `tests::takes_the_first_letter_of_each_word`. |
| `cargo test --bin server` | Only the unit tests in `src/main.rs` |
| `cargo test --lib` | Only the unit tests in the library |
| `cargo test --test line` | Only the integration tests in `tests/line.rs` |
| `cargo test -- --list` | Nothing. It lists the names of all the tests instead. |
| `cargo test -- --nocapture` | All tests, and shows what passing tests print. Normally the runner keeps a test's output and shows it only when that test fails. |
| `cargo test -- --test-threads=1` | All tests, one at a time. Use this to find out whether two tests interfere with each other. The fix is to isolate them, not to keep this flag. |

## Scratch experiments

The guides often show a short Rust example and ask you to change it and see what happens. A scratch file named `tests/experiments.rs` is a convenient place for that. Examples that already have a `#[test]` function can go straight into the file. For a fragment that starts with `let` or contains assertions, put the statements inside a small test:

```rust
#[test]
fn experiment() {
    let word = "café";
    assert_eq!(word.len(), 5);
}
```

Run `cargo test --test experiments -- --nocapture` to run only your experiments and see anything they print. If a fragment uses `?` on I/O, give the test the return type `-> std::io::Result<()>` and end it with `Ok(())`. If you provoke a compiler error on purpose, undo the change once you understand the message, because a scratch file that doesn't compile stops `cargo test` from running anything else.

## Habits that make tests worth keeping

A test suite pays off when it fails for the right reasons and tells you quickly what went wrong. These habits help.

**Name a test after the behavior it checks.** When a test fails, its name is the first thing you read. `hidden_files_have_no_extension` tells you what broke. `test3` tells you nothing.

**Check one behavior per test.** A test that checks several things stops at the first failure, which hides the others, and its name can't describe all of them. Several assertions about one result are fine. Several unrelated scenarios belong in separate tests.

**Arrange, act, assert.** Most good tests have three parts: set up the input, call the code once, then check the result. When a test runs to more than a few lines, a blank line between the parts makes it easier to read.

**Keep I/O at the edges.** A function that takes bytes and returns a decision can be tested with any input you can type, and the test takes microseconds. A function that also reads from a socket needs a real client before it can do anything. Do the reading and writing in a thin outer layer, and pass plain data to the code that makes decisions. When code has to do I/O, you can still test it without a network, because `Read` and `Write` are traits that in-memory types implement too. Stage 2 shows how.

**Keep tests fast and repeatable.** `cargo test` runs tests in parallel on several threads, in no fixed order. Tests that share a fixed port number or a fixed file name can interfere with each other. A test that sleeps slows down every run, and a test that waits a fixed time for something to happen can fail on a busy machine. Later stages show the alternatives: port 0 for real sockets, a separate directory for each test and channels for waiting on events.

**Write the failing test first when you fix a bug.** Reproduce the bug in a small test, watch it fail, fix the code and watch it pass. The test then guards against the bug coming back, which is why it's called a **regression test**. A failing course check is a good source of these tests: copy the request from its trace into a test of your own.

**Make failures readable.** In a test that loops over several cases, add a message that names the case, so the report says which one failed. Byte strings print as lists of numbers, which are hard to read. To see them as text with escapes, compare `escape_ascii` versions instead:

```rust
let got: &[u8] = b"line\r\n";
assert_eq!(got.escape_ascii().to_string(), "line\\r\\n");
```

**Test your decisions, not the standard library.** You don't need to check that `Vec::push` works. Test the choices your own code makes: which branch it takes, where a boundary falls, which error it reports.

## Techniques by stage

Each stage's **Test it** section adds one technique to this list:

| Stage | Technique |
| --- | --- |
| [1](stages/01.md#test-it-your-first-unit-test) | Your first unit test, and passing inputs in as parameters so code can be tested |
| [2](stages/02.md) | Testing I/O without a network: `Read` and `Write` on in-memory types |
| [3](stages/03.md) | Boundary tests, and looping over every way to split an input |
| [4](stages/04.md) | Integration tests in `tests/` against the library's public API, and checking error variants |
| [5](stages/05.md) | Helper functions that build test input, and readable output for byte strings |
| [6](stages/06.md) | Table-driven tests: many cases, one loop |
| [7](stages/07.md) | Fake writers: `Write` implementations that accept a little at a time or fail |
| [8](stages/08.md) | Checking what's left over after a call returns |
| [9](stages/09.md) | Filesystem tests with a separate temporary directory for each test |
| [10](stages/10.md) | Testing failure paths, and regression tests |
| [11](stages/11.md) | Testing a whole connection handler without sockets |
| [12](stages/12.md) | A fake reader that returns one byte at a time |
| [13](stages/13.md) | Choosing cases: groups of inputs and the boundaries between them |
| [14](stages/14.md) | Constructed I/O errors, keeping time out of unit tests, and real sockets on port 0 |
| [15](stages/15.md) | Threads in tests |
| [16](stages/16.md) | Waiting for events with channels instead of sleeping, and finding flaky tests |
| [17](stages/17.md) | Testing `Drop` and shutdown, and reviewing your test suite |
