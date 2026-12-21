# Stage 1 · Run a database shell

[Course](../README.md) · [Contract](contract.md) · [Checks](../tester/stages/s01.py)

Your first goal is a conversation. Start the program, ask which tables exist, then leave. You can do this before there's a single row.

```text
db> .tables
users
db> .exit
```

The text after each `db> ` is what **you** type. The program prints the prompts and `users`. Run every command on this page from `sqlite-from-scratch/`.

## What makes a shell interactive?

A **shell** reads commands and displays results. A dot command like `.tables` asks the shell for information. Later you'll send statements to a database engine. For now there's one fixed table, `users`, so the shell can answer on its own.

A **pipe** carries one program's output to another program's input. In an interactive check, the grader waits for a prompt before sending a command. Follow the arrows. Where would the exchange stall if the first four bytes never arrived?

```text
your shell                         checker
          ────── "db> " ──────────▶
          ◀───── ".tables\n" ──────
          ────── "users\ndb> " ───▶
          ◀───── ".exit\n" ────────
          exits
```

Output can sit in a buffer, a temporary holding area. If you wait for a line while the prompt is still buffered, both programs wait. A **flush** sends pending output on to its destination.

## Step by step

### 1. Print one prompt

Open [src/main.rs](../src/main.rs). The starter writes an instruction to standard error (stderr) and reports failure. Replace that behavior. Print `db> ` to standard output (stdout) and finish successfully. Look at [`print!`](https://doc.rust-lang.org/std/macro.print.html) for a way to leave the cursor on the same line.

**Check.** Run `cargo check --offline` to catch compiler errors, then `cargo run --offline --quiet`. Your terminal's own prompt may follow `db> ` on the same line. Zsh may show a highlighted `%` to mark the missing newline.

### 2. Make the prompt visible while the program is running

Seeing the prompt when your program exits leaves a question open. Will it reach the grader while the program waits for input?

Get a handle to stdout with `std::io::stdout()`. Bring `std::io::Write` into scope to call [`flush`](https://doc.rust-lang.org/std/io/trait.Write.html#tymethod.flush). A **trait** like `Write` describes operations a type supports. Flushing can fail, so the method returns a `Result`.

#### Rust practice · Follow an error back to the caller

Save this unrelated example in `target/try.rs` using the [scratch instructions](../README.md#rust-experiments). Predict which lines will run if the file is missing.

```rust
use std::io;

fn file_size(path: &str) -> io::Result<u64> {
    let info = std::fs::metadata(path)?;
    println!("Found the file");
    Ok(info.len())
}

fn main() {
    println!("{:?}", file_size("Cargo.toml"));
}
```

Run it from `sqlite-from-scratch/`, then change the path to `"Cargo.toml/missing"` and rerun it. The `{:?}` format shows Rust's debug representation of the result. Which function still prints on the second run?

<details>
<summary>Trace the two runs</summary>

`io::Result<u64>` holds either a successful byte count (`Ok`) or an I/O error (`Err`). On success, `?` unwraps the metadata so the next line can run. On failure, `?` returns the error from `file_size` immediately. The caller still runs its `println!`, so you see the error even though “Found the file” never appears.

</details>

Back in the shell, handle the result of flushing before you wait for input. To use `?` in `main`, you can change its return type to `std::io::Result<ExitCode>`. A normal exit then returns an `Ok` carrying the exit code.

### 3. Read one line

Get a handle to standard input (stdin) with `std::io::stdin()`. Read [`Stdin::read_line`](https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line) or use the [offline docs](../README.md#reading-rust-documentation-offline). Find the word “append.” What happens to any text already in the string?

Lend the method a mutable `String`. The `&mut String` parameter lets the method change your buffer. On success you get the number of **bytes added**, including a newline if one arrived.

**Check.** Temporarily report that count to stderr with `eprintln!`. Run `cargo run --offline --quiet`. Look for the prompt before you type. Enter `cat` and press Return. You should see a count of 4. Which byte did Return add?

### 4. Repeat until input ends

Extend the shell to prompt before each read. A successful read of zero bytes means **end of input** (EOF) here. Stop then. Think about which bytes belong to the next command. [`String::clear`](https://doc.rust-lang.org/std/string/struct.String.html#method.clear) empties a string while keeping its allocated space.

**Predict.** The next stream starts with a blank line and ends with `.tables` without a newline. Write down the count for each read, including the one that stops the loop. You don't need to recognize commands yet.

**Try it.** Keep your count diagnostic for this run. Redirect stdout to a file so you can read the counts separately.

```sh
printf '\n.tables' | cargo run --offline --quiet > target/prompts.txt
cat target/prompts.txt
```

**Explain.** Which read proves that a line can contain no words and still have a positive byte count? How did the last word reach your program without a final newline?

<details>
<summary>Compare counts and prompts</summary>

The counts are 1, 7 and 0. The first read gets the newline alone. The second returns the seven bytes it collected before the pipe closed. Only the third has nothing left to return. The file contains three prompts because each read starts with one.

</details>

**Check.** Remove the diagnostic. Run the shell interactively. Press Return twice, then Ctrl+D on an empty line. Each Return should bring back the prompt. Ctrl+D should end the session. If prompts keep coming, press Ctrl+C and check the zero count.

### 5. Recognize a whole command

A **word** here is a run of non-whitespace characters. [`str::split_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace) yields borrowed pieces of the string. A borrow lets you use the text while its owner keeps it alive. You only need those pieces until you've answered this command.

The method returns an **iterator**. Each call to `next()` advances it and returns either `Some` containing a word or `None` when the words run out. Predict the three results in this [scratch program](../README.md#rust-experiments). Run it again with just spaces between the quotes.

```rust
fn main() {
    let mut words = "  north   west ".split_whitespace();
    for _ in 0..3 {
        println!("{:?}", words.next());
    }
}
```

On paper, split `  .tables  `, `.exit now` and a blank line. How many words does each have? When do you know that a command stands alone?

Decide how a function could classify the line without printing anything. Put it beside the loop or in [src/lib.rs](../src/lib.rs). The binary can use public library items through `db::`.

#### Test your own code

A **unit test** checks one decision in isolation. Try this example in [`target/try.rs` with `--test`](../README.md#rust-experiments).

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

`#[cfg(test)]` includes the module in test builds. `use super::*;` brings in the parent module's items, including private functions. The test runner calls functions marked `#[test]`.

Change the age to 12 and rerun. Which side of the assertion shows the price the function returned? Restore the original age and check that the test passes.

Now put a test module at the bottom of the file containing your classifier. Start with a tab-only line. Then try `.exit` and `.exit now`. Which pair would catch a classifier that looks at only the first word? If you compare enum values with `assert_eq!`, `#[derive(PartialEq, Debug)]` can supply equality and debug formatting.

Run `cargo test --offline` and find your test names alongside [the practice test](../tests/practice.rs). You'll use its two ways of measuring `café` in stage 2.

**Check.** Type `.exit now`, then `.tables`, then `.exit`. The first gives `error: syntax` and the second still works. Only the third ends the session.

### 6. Reject a bad invocation before the first prompt

An **exit status** tells the calling process how the program finished. Read [`std::env::args_os`](https://doc.rust-lang.org/std/env/fn.args_os.html) to see what the first item usually represents. The program's own name doesn't count as an extra argument. An empty argument does.

For a startup error, send the usage line to stderr with `eprintln!`. [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) can take a specific status through its `from` conversion from `u8`. Compare that with a bad command during a session. Which error should let the next command run? [Check both below](#check-your-work).

## Requirements

1. With any extra arguments, exit 2 with exactly `usage: db\n` on stderr and nothing on stdout. Reject the arguments without waiting for stdin, even if the first line would be `.exit`. The checks try `--help`, one empty argument and the pair `a b`.
2. Otherwise keep stderr empty. Write and flush exactly `db> ` to stdout before each read, even through a pipe. Include the final space and no newline. Never echo input. Each reply line ends in one LF (`\n`).
3. Read UTF-8 lines ending in LF (`\n`) or CRLF (`\r\n`). Handle a last fragment without LF once. On EOF exit 0 without printing anything more. Empty input produces one prompt. Input `.tables` without LF produces `db> users\ndb> `.
4. Split at runs of Unicode whitespace, ignoring outer whitespace. An em space (U+2003) before `.tables` works just like a tab. Blank lines get no reply. A lone `.tables` prints `users`. A lone `.exit` exits 0 immediately, with no reply or new prompt. Disregard any later lines.
5. Every other line prints `error: syntax` and the shell continues. Commands are case-sensitive. There is no quoting, comment syntax, escaping, decoding or semicolon terminator. Stage 2 adds previews and stage 3 adds bare statements before this fallback. The [contract](contract.md#session-and-lines-stage-1) lists untested environmental failures.

<details>
<summary>Boundary inputs used by the checks</summary>

- `.EXIT`, `.exit now`, `.tables .tables`, `.table`, `oops` and `.exit` followed by a NUL byte (`\0`) are syntax errors.
- So are `.exit;`, `.tables # comment`, `'.exit'`, `\.exit` and `%2Eexit`. Each extra character or word matters.

</details>

## Check your work

From `sqlite-from-scratch/`, feed two lines through a pipe. Expect exactly `db> users\ndb> ` on stdout. The shell prompt from your terminal may follow on the same line because the database prompt has no newline.

```sh
printf '.tables\n.exit\n' | cargo run --offline --quiet
```

Check that an invalid invocation prints `usage: db` to stderr. The second command prints the previous exit status, `2`, on stdout.

```sh
cargo run --offline --quiet -- --help
echo "$?"
```

Run your own tests, then grade stage 1. A pass points to the second guide.

```sh
cargo test --offline
./course test 1
```

## Hints

<details>
<summary>The checker waits for a prompt even though I printed it</summary>

Try drawing the two sides of the pipe. At the moment you begin reading, has anything forced the prompt out of the output buffer? Check the order of the write, flush and read.

</details>

<details>
<summary>A blank line repeats the last answer</summary>

Compare the buffer's length before and after the second read. Which bytes did the new read add? The method appends to the text already there.

</details>

<details>
<summary>The prompts never stop when input runs out</summary>

A whitespace-only line and EOF can both give you zero words. Which value distinguishes them before you split the text?

</details>

## Checkpoint questions

- Why does empty input give one prompt, while a single blank line ending in LF gives two?
- What changes if you use the first word alone to recognize `.exit`?
- Sketch where you decide whether to keep reading. Where could you pass a statement for interpretation while keeping terminal I/O in one place?

<details>
<summary>Discuss the answers</summary>

1. The first prompt precedes the first read. An empty stream ends that read with zero bytes. A line containing only LF supplies one byte, so the shell starts a second read and prints another prompt.
2. `.exit now` would end the session. You'd lose the chance to report the extra word and handle the next command.
3. One useful split leaves the loop in charge of reading, printing and stopping. A separate function can interpret a line and return a decision. Can you test that decision without starting a terminal?

</details>

## Going further

[SQLite's shell](https://sqlite.org/cli.html#rules_for_dot_commands_sql_and_more) handles dot commands itself and requires the dot at the left margin. Our shell accepts indentation. What would change in your classifier if leading spaces mattered?

**Optional experiment.** Type `.tables` and `.exit` interactively. Predict which text will disappear when you repeat those lines through a pipe. Run `printf '.tables\n.exit\n' | cargo run --offline --quiet`. Which text did the terminal display as you typed, and which bytes did your program write?

[Continue to stage 2 · Explain a statement](02-explain.md)
