# Rust notes

[Course](README.md) · [Stage 1](stages/01-shell.md) · [Stage 2](stages/02-explain.md) · [Stage 3](stages/03-table.md)

Use this page as a reference while you work through the stages. You don't need to read it first.

## Run a scratch program

Some guides include optional practice programs. They don't touch your database code. To run one, follow these steps from `sqlite-from-scratch/`:

1. Create the `target` directory if it doesn't exist:

   ```sh
   mkdir -p target
   ```

2. Save the program as `target/try.rs`. Cargo ignores this file, and `cargo clean` deletes it.
3. Compile and run the program:

   ```sh
   rustc --edition=2024 target/try.rs -o target/try-it && ./target/try-it
   ```

If the program has a `#[test]` function instead of `main`, add the `--test` flag:

```sh
rustc --edition=2024 --test target/try.rs -o target/try-it && ./target/try-it
```

## Write your own tests

The `cargo test --offline` command runs your Rust tests. The course checks are separate. You can write two kinds of test:

- A **unit test** goes in the same file as the code, inside a `#[cfg(test)] mod tests` block. It can call private functions.
- An **integration test** goes in the `tests/` directory. It can only use the public items in `src/lib.rs`, which it imports through `db::`. For the file layout, see [practice.rs](tests/practice.rs).

This is a unit test for an unrelated function:

```rust
fn ticket_price(age: u8) -> u8 {
    if age < 12 { 4 } else { 8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_gets_discount() {
        assert_eq!(ticket_price(11), 4);
    }
}
```

The `#[cfg(test)]` attribute includes the module only in test builds. The `use super::*;` line imports everything from the surrounding file.

To run some of your tests, add part of their name. To see what passing tests print, add `-- --nocapture`:

```sh
cargo test --offline bytes_and_chars -- --nocapture
```

If no test name matches, Cargo still reports success, so check that your test appears in the output.

## Format and lint your code

If you have rustfmt and Clippy, run them before you finish a stage:

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
```

## Read the documentation offline

If you installed the `rust-docs` component with rustup, this command prints the path of the local standard library documentation:

```sh
rustup doc --std --path
```

Open that file in a browser and search for a type, such as `Stdin`. For each method, read the signature first, then any **Errors** or **Panics** section.

## More to read

- [The Rust Book](https://doc.rust-lang.org/book/) covers ownership, enums, errors and [test organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html).
- The [standard library documentation](https://doc.rust-lang.org/std/) describes every method that the guides mention.
- The [Rust Style Guide](https://doc.rust-lang.org/style-guide/) and [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/documentation.html) cover formatting and documentation comments.
- The Cargo book explains the [project layout](https://doc.rust-lang.org/cargo/guide/project-layout.html), [build profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) and [lint settings](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section).
- SQLite documents its own [shell](https://sqlite.org/cli.html), [architecture](https://sqlite.org/arch.html) and [`EXPLAIN` statement](https://sqlite.org/lang_explain.html).
