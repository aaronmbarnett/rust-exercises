# Stage 1 · Run a database shell

[Course](../README.md) · [Contract](contract.md) · [Checks](../tester/stages/s01.py)

In this stage you build a **shell**: a program that reads commands and prints replies. A session looks like this, where you type the text after each `db> ` prompt:

```text
db> .tables
users
db> .exit
```

## What to build

The shell reads one command per line and replies as follows:

| Line | Reply |
| --- | --- |
| Blank | Nothing |
| `.tables` | `users` |
| `.exit` | Nothing. The program ends with exit status 0. |
| Anything else | `error: syntax` |

It also follows these rules:

- Before reading each line, print the prompt `db> `, including the space at the end.
- When the input ends, exit with status 0.
- If the program is started with any arguments, print `usage: db` to standard error and exit with status 2.

For the exact rules, see [the contract](contract.md#session-and-lines-stage-1).

## Steps

Run every command from `sqlite-from-scratch/`.

### 1. Print the prompt

In [src/main.rs](../src/main.rs), replace the starter code. Print `db> ` to standard output and exit successfully. Use [`print!`](https://doc.rust-lang.org/std/macro.print.html), which doesn't add a newline.

**Check:** Run `cargo run --offline --quiet`. You see `db> `. Your terminal's own prompt might appear on the same line, and Zsh might add a highlighted `%`.

### 2. Flush the prompt

Rust can hold output in a **buffer**, a temporary storage area, before sending it. If the prompt is still in the buffer when your program waits for input, nobody sees it. The course checks wait for the prompt before they send a command, so both sides get stuck.

To send buffered output immediately, **flush** it. Import `std::io::Write`, then call [`flush`](https://doc.rust-lang.org/std/io/trait.Write.html#tymethod.flush) on `std::io::stdout()`.

Flushing can fail, so `flush` returns a `Result`. To use `?` on it in `main`, change the return type of `main` to `std::io::Result<ExitCode>`. A normal exit then returns the exit code inside `Ok`.

**Check:** Run the program again. The output looks the same as before. Flushing matters in the next step, when the program waits for input.

<details>
<summary>Optional practice: Return an error with ?</summary>

[Run this program](../rust-notes.md#run-a-scratch-program), then change the path to `"Cargo.toml/missing"` and run it again:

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

The first run prints `Found the file` and an `Ok` value. In the second run, `?` returns the error from `file_size` immediately, so only `main` prints.

</details>

### 3. Read one line

Create an empty `String` and pass a mutable reference to it to [`read_line`](https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line), a method of `std::io::stdin()`. The method adds the line to the end of your string and returns the number of bytes it added, including the newline.

Until you handle commands, print that number to standard error with `eprintln!`.

**Check:** Run the program, type `cat` and press Return. The prompt appears before you type, and the count is 4: three letters and a newline.

### 4. Repeat until the input ends

Put the prompt and the read in a loop. Stop when `read_line` returns 0, which means **end of input** (EOF). A blank line isn't the end of input, because it still contains a newline.

Remember that `read_line` adds to your string. Before each read, empty the string with [`clear`](https://doc.rust-lang.org/std/string/struct.String.html#method.clear).

**Check:** Send a blank line and then `.tables` without a newline:

```sh
printf '\n.tables' | cargo run --offline --quiet > target/prompts.txt
cat target/prompts.txt
```

The counts are 1, 7 and 0. The file contains three prompts, one for each read.

Now remove the count and run the program without a pipe. Each time you press Return, a new prompt appears. When you press Ctrl+D on an empty line, the program ends.

### 5. Respond to commands

Split each line into words with [`split_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace), then reply as described in [What to build](#what-to-build). Extra words make a command invalid, so `.exit now` is a syntax error.

Put this decision in its own function, separate from the printing, so that you can test it. The function can go in `src/main.rs` or in [src/lib.rs](../src/lib.rs). If it's in `src/lib.rs`, make it public and import it through `db::`.

**Check:** Type `.exit now`, `.tables` and `.exit`. You see `error: syntax`, then `users`, and then the program ends.

<details>
<summary>Optional practice: Step through words</summary>

The `split_whitespace` method returns an **iterator**. Each call to `next` returns `Some` with a word, or `None` when there are no words left. [Run this program](../rust-notes.md#run-a-scratch-program):

```rust
fn main() {
    let mut words = "  north   west ".split_whitespace();
    for _ in 0..3 {
        println!("{:?}", words.next());
    }
}
```

It prints `Some("north")`, `Some("west")` and `None`. If the text contains only spaces, it prints `None` three times.

</details>

### 6. Reject arguments

Before the first prompt, check whether the program received any arguments. In [`std::env::args_os`](https://doc.rust-lang.org/std/env/fn.args_os.html), the first item is usually the program's own name. Anything after it is an argument, even an empty string.

If there are arguments, print the usage line with `eprintln!` and return status 2. To create the status, use `ExitCode::from(2)`.

**Check:** Pass an argument, then print the exit status:

```sh
cargo run --offline --quiet -- --help
echo "$?"
```

You see `usage: db` and then `2`.

## Test your own code

Write unit tests for the function from step 5. Include at least a line with only a tab, `.exit` and `.exit now`. For an example, see [Write your own tests](../rust-notes.md#write-your-own-tests).

If your function returns an enum, add `#[derive(PartialEq, Debug)]` to it so that `assert_eq!` can compare the values.

## Check your work

Run a complete session through a pipe:

```sh
printf '.tables\n.exit\n' | cargo run --offline --quiet
```

The output is `db> users` on one line and `db> ` on the next. Then run your tests and the course checks:

```sh
cargo test --offline
./course test 1
```

<details>
<summary>Edge cases in the checks</summary>

- These lines are syntax errors: `.EXIT`, `.exit now`, `.tables .tables`, `.table`, `oops`, `.exit;`, `.tables # comment`, `'.exit'`, `\.exit`, `%2Eexit` and `.exit` followed by a NUL byte (`\0`).
- Spaces, tabs and em spaces (U+2003) around a command are ignored.
- Lines can end in `\n` or `\r\n`. The last line might have no line ending.
- The program ignores any lines after `.exit`.
- The argument checks use `--help`, one empty argument, and `a` with `b`.

</details>

## Hints

<details>
<summary>The checker waits for a prompt that I already printed</summary>

Look at the order of your print, flush and read calls. Is anything sent before the program starts waiting?

</details>

<details>
<summary>A blank line repeats the last answer</summary>

Compare the length of your string before and after the second read. What was already in it?

</details>

<details>
<summary>The prompts never stop when the input ends</summary>

A blank line and the end of input both give you zero words. Which value tells them apart before you split the line?

</details>

## Checkpoint questions

1. Why does empty input print one prompt, but a single blank line print two?
2. What goes wrong if you recognize `.exit` by looking only at the first word?
3. Why is it useful to separate the decision about a line from the code that reads and prints?

<details>
<summary>Compare your answers</summary>

1. The program prints a prompt before every read. With empty input, the first read finds the end. A blank line contains a newline, so the program reads again and prints a second prompt.
2. `.exit now` ends the session instead of reporting an error.
3. You can test the decision without a terminal, and only one part of the program handles input and output.

</details>

[Next: Stage 2 · Explain a statement](02-explain.md)
