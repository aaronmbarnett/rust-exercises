# Stage 2 · Explain a statement

[Stage 1](01-shell.md) · [Course](../README.md) · [Contract](contract.md) · [Checks](../tester/stages/s02.py)

Build a parser you can try at the prompt. You'll see what an instruction means before you store any rows. Run commands from `sqlite-from-scratch/`.

```text
db> explain insert 0007 Zoë
insert users 7 Zoë
db> explain select
scan users
db> explain select now
error: syntax
db> .exit
```

**What changes.** Stage 1 treated all statements as syntax errors. Now recognize a single `explain` prefix followed by a statement. Bare `insert` and `select` still give `error: syntax` until stage 3. Blank lines and dot commands keep their stage 1 behavior.

## How text becomes an instruction

A **statement** describes work for the database. Our tiny language has two kinds. An insert adds one **row**, a group of related values. Each user row has two fields, a numeric ID and a name. A select reads all the rows. A **scan** visits each row in turn.

Stage 1 already did part of the job. Splitting the line into words gives you **tokens**. **Parsing** assigns each token a role. Here the first word requests a preview and the rest describe the operation.

```text
line       explain   insert   0007   Zoë
tokens     "explain" "insert" "0007" "Zoë"
meaning    preview an insertion into users with numeric ID 7 and name Zoë
reply      insert users 7 Zoë
```

The spelling `0007` disappears. The spelling `Zoë` survives. If you kept only the first word, how would you distinguish an insert from a select?

## Step by step

### 1. Recognize a complete statement

Start with `explain select`. Set aside the prefix. What words describe the operation itself? You'll need that distinction when the prefix becomes optional.

#### Rust practice · Turn words into a player command

An [enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) groups alternatives. Each alternative, or **variant**, can carry its own data. A player needs a track title to start a song. Pausing needs no title.

**Predict.** Which input will reach `_ => continue` in the first `match`? Run this [scratch program](../README.md#rust-experiments) and compare.

```rust
enum Action {
    Play(String),
    Pause,
}

fn main() {
    for line in ["play Blue", "pause", "play Blue Moon"] {
        let words: Vec<&str> = line.split_whitespace().collect();
        let action = match words.as_slice() {
            ["play", title] => Action::Play(title.to_string()),
            ["pause"] => Action::Pause,
            _ => continue,
        };
        match action {
            Action::Play(title) => println!("Playing {title}"),
            Action::Pause => println!("Paused"),
        }
    }
}
```

`collect` gathers borrowed words into a vector. `as_slice` lends a view of that sequence to `match`. The first match builds a value and the second uses it. Where does the title become an independent `String`?

<details>
<summary>Explain the missing track</summary>

You see `Playing Blue` and `Paused`. The [slice pattern](https://doc.rust-lang.org/reference/patterns.html#slice-patterns) `["play", title]` requires exactly two words. `play Blue Moon` has three, so `continue` skips the rest of that iteration. The call to `to_string` copies the matched title into an owned string.

</details>

For the database, decide what information each statement needs. A parser can return a `Result` so the caller learns why a line failed. Aim to call it without a terminal. If you work directly with an iterator, how will you detect a leftover word?

**Check.** `explain select` gives `scan users`. Both `explain select 1` and `explain .exit` give `error: syntax` and keep the shell open. Now recognize the three-word insert shape after the prefix.

### 2. Distinguish spelling from value

An ID must contain only ASCII digits and have a value from 1 through 4294967295. Can Rust's number parser enforce both rules on its own?

**Predict.** For each input below, write down whether Rust will return a number and whether the database should accept the ID. Run this in [`target/try.rs`](../README.md#rust-experiments). In [`parse::<u32>()`](https://doc.rust-lang.org/std/primitive.str.html#method.parse), `u32` tells Rust which type to produce.

```rust
fn main() {
    for text in ["0007", "+7", "0", "4294967296"] {
        println!("{text} -> {:?}", text.parse::<u32>());
    }
}
```

<details>
<summary>Compare the two sets of answers</summary>

Rust returns `Ok(7)` twice, then `Ok(0)`, then an overflow error. [Unsigned integer parsing](https://doc.rust-lang.org/std/primitive.u32.html#method.from_str_radix) allows a leading plus and zero fits in a `u32`. Only `0007` meets both database rules. Once you have just the number 7, you can't tell which spelling produced it. Look at [`is_ascii_digit`](https://doc.rust-lang.org/std/primitive.u8.html#method.is_ascii_digit) to check the original bytes.

</details>

#### Rust practice · Give a conversion error meaning

Stage 1 used `?` to return an I/O error. Here you want the caller to recognize a problem with one field and keep the session open. Try this dial setting in the scratch file.

```rust
#[derive(Debug)]
enum DialError {
    BadSetting,
}

fn setting(text: &str) -> Result<u8, DialError> {
    text.parse::<u8>().map_err(|_| DialError::BadSetting)
}

fn main() {
    for text in ["3", "loud", "4"] {
        println!("{:?}", setting(text));
    }
}
```

[`map_err`](https://doc.rust-lang.org/std/result/enum.Result.html#method.map_err) leaves successful values alone. On failure it calls a small unnamed function, a **closure**. Here `|_|` ignores the original error and the closure returns `DialError::BadSetting`. Change `loud` to `256`. Why does the caller see the same error? A `u8` only holds values through 255.

**Check.** Preview each ID from the first experiment with the name `Ada`. The shell should accept one, report `error: id` for the other three and still accept `explain select`.

### 3. Measure names in UTF-8 bytes

Revisit [the practice test](../tests/practice.rs). The four characters in `café` occupy five bytes. A name gets 16 bytes. How many copies of `é` fit if each needs two bytes? What happens if you add one ASCII letter?

Use [`str::len`](https://doc.rust-lang.org/std/primitive.str.html#method.len) to measure space. For allowed text, look at the characters yielded by [`chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars). [`char::is_alphanumeric`](https://doc.rust-lang.org/std/primitive.char.html#method.is_alphanumeric) understands Unicode. The underscore is also allowed.

For a first pass, let the statement own the name as a `String`, like the player owns a title. The input buffer can then change independently.

<details>
<summary>Optional design · Borrow the name during a preview</summary>

A borrowed `&str` points into the input. An enum storing it needs a lifetime parameter such as `'a` to describe how long that reference is valid. What would happen if you cleared the input before printing the borrowed name? Rust prevents that change while the reference is still needed. Revisit this choice when a row must survive many reads in stage 3.

</details>

**Check.** Preview ID `7` with `Zoë_2`, then `bad!`, then `Zoë_2` again. The middle reply should be `error: name`. Both other replies should preserve the original name.

## Requirements

1. Keep the [session rules](contract.md#session-and-lines-stage-1). Recognize exactly `explain select` and `explain insert ID NAME` using Unicode whitespace between words. `ID` and `NAME` each stand for one word. Use lowercase command words. A preview does no work on rows. This stays true in stage 3.
2. Validate in the order below. On the first failure print just the indicated error line on stdout, then prompt again. Each output line ends in LF. Leave stderr empty.
3. For a valid select preview print `scan users`. For a valid insert preview print `insert users ID NAME` with one ASCII space between words. Print the decimal ID without leading zeros. Preserve the name exactly.

| Priority | Check | Failure |
| --- | --- | --- |
| 1 | Complete shape including prefix, command spelling and number of words | `error: syntax` |
| 2 | Insert ID consists only of ASCII digits 0–9 and has value 1 through 4294967295 inclusive. Leading zeros are fine. | `error: id` |
| 3 | Name occupies 1 through 16 UTF-8 bytes inclusive. Each character is alphanumeric by Rust's definition or `_`. | `error: name` |

### Predict the first error

Write down the first rule that decides each line. Try them in one session. Which edits change the reply? Which one leaves it unchanged?

```text
explain insert +1
explain insert +1 bad!
explain insert 1 bad!
explain insert 1 ''
```

<details>
<summary>Compare your decisions</summary>

The missing name makes the first line `error: syntax`. Adding a name completes the shape, so the sign now gives `error: id`. Removing the sign exposes `error: name`. The last line also gives `error: name`. Two quotes form a word here, and neither character is allowed in a name.

</details>

<details>
<summary>Boundary inputs used by the checks</summary>

- Syntax errors include `explain` alone, `explain .exit`, `explain explain select`, `EXPLAIN select`, `explain SELECT`, `explain select 1`, `explain select;`, `explain insert`, `explain insert +1 `, `explain insert 1 Ada Lovelace` and `explain insert -1 ! extra`.
- Invalid IDs include `+1`, `-1`, `0`, `000`, `1.5`, `1x`, `0x10`, the full-width digit `１`, `4` followed by NUL, `4294967296` and `999999999999999999999999`. Valid examples include `1`, `0007`, `000000000000000000001` and `4294967295`.
- Valid names include `A`, `_`, `_9`, `Zoë_2`, `李`, `abcdefghijklmnop` and `éééééééé`. Invalid examples include `abcdefghijklmnopq`, `ééééééééa`, `bad!`, `a` then NUL then `b`, `'Ada'`, `%41` and `Ada;`. No decoding takes place.
- The spacing check includes a tab, repeated spaces and an em space (U+2003) between ID and name.

</details>

## Test your own code

Choose a short table of input strings and predicted parser outcomes. Loop over them in a [unit test](01-shell.md#test-your-own-code). Include the input in your assertion's failure message so you can tell which case failed. If you named the test with `parse` in its name, run `cargo test --offline parse` and confirm the name appears.

Try ID `4294967295` (accepted) beside `4294967296` (ID error), then name `éééééééé` (accepted) beside `ééééééééa` (name error). Include one case with two faults. Checking only that something failed would miss a mistake in the order. How can you check which error you got?

## Check your work

From `sqlite-from-scratch/`, try a preview, two overlapping errors and a scan.

```sh
printf 'explain insert 007 Ada\nexplain insert +1\nexplain insert +1 bad!\nexplain select\n.exit\n' | cargo run --offline --quiet
```

Expect the following stdout, where `␠` makes the last space visible. There is no final newline. No rows have been written.

```text
db> insert users 7 Ada
db> error: syntax
db> error: id
db> scan users
db>␠
```

Run your own tests, then recheck both stages.

```sh
cargo test --offline
./course test 2
```

## Hints

<details>
<summary>The checker accepts my simple examples but rejects the one with Zoë_2</summary>

Inspect the separators in the input log. A tokenizer limited to ASCII whitespace leaves an em space inside a word. How many words does your parser receive?

</details>

<details>
<summary>+1 becomes 1, or a very large ID panics</summary>

A successful conversion tells you the value fits. Read the optional sign rule in [the integer documentation](https://doc.rust-lang.org/std/primitive.u32.html#method.from_str_radix) for radix 10 (decimal). A failed conversion is also a normal result for this grammar. Where does it become a line error?

</details>

<details>
<summary>Eight accented letters and an extra ASCII letter still fit</summary>

Write the length of each character in UTF-8 underneath it. Which quantity does your comparison use? Check the exact limit as well as one byte over.

</details>

## Checkpoint questions

1. Why can't you recover the original spelling of an ID from a parsed number?
2. What information would the next stage have to reconstruct if your parser returned only the formatted preview?
3. Why might a name pass the character check and still fail the length check?

<details>
<summary>Discuss the answers</summary>

1. `7` and `0007` produce the same value. Any rule about spelling needs access to the original token.
2. To execute an insert, the database needs to identify the operation and recover the numeric ID and the name. A typed statement can give both the preview and the executor those values directly.
3. Nine copies of `é` are all alphabetic, but they take 18 bytes. Each test answers a different question.

</details>

### Architecture checkpoint

Trace `explain insert 7 Ada` from the input buffer to the reply. Now cross out `explain`. Mark the work the two paths could share. Circle the values that must survive the next read for a real insert.

## Going further

SQLite's [tokenizer and parser](https://sqlite.org/arch.html) also interpret text in stages. SQLite then generates instructions for a virtual machine. Its [`EXPLAIN`](https://sqlite.org/lang_explain.html) can show those instructions. Our preview describes just one operation in the course's own language.

**Optional experiment.** Predict how many distinct replies you'll see for `explain insert 07 Ada`, `explain insert 7 Ada` and `explain insert 7 ADA`. Try them. Which differences disappear during parsing, and which survive into the preview?

[Continue to stage 3 · Store and scan rows](03-table.md)
