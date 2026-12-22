# Stage 2 · Explain a statement

[Stage 1](01-shell.md) · [Course](../README.md) · [Contract](contract.md) · [Checks](../tester/stages/s02.py)

A **statement** is an instruction for the database. In this stage you build a parser that reads a statement and shows what it would do, without storing anything:

```text
db> explain insert 0007 Zoë
insert users 7 Zoë
db> explain select
scan users
db> explain select now
error: syntax
db> .exit
```

## What to build

Add two commands to your shell. `ID` and `NAME` each stand for one word:

| Line | Reply |
| --- | --- |
| `explain select` | `scan users` |
| `explain insert ID NAME` | `insert users ID NAME` |

These replies are called **previews**. A preview prints the ID without leading zeros and the name exactly as typed.

If a line is invalid, print one error. Check the rules in this order and stop at the first one that fails:

| Order | Rule | Error |
| --- | --- | --- |
| 1 | The command words and the number of words are correct. | `error: syntax` |
| 2 | The ID contains only the digits 0–9 and is from 1 through 4294967295. Leading zeros are allowed. | `error: id` |
| 3 | The name is 1 through 16 bytes long in UTF-8. Each character is `_` or passes `char::is_alphanumeric`. | `error: name` |

Everything from stage 1 still works. Without `explain`, `insert` and `select` are still syntax errors until stage 3. For the exact rules, see [the contract](contract.md#statements-and-previews-stage-2).

## Steps

Run every command from `sqlite-from-scratch/`.

### 1. Preview a select

**Parsing** turns text into values that your program can use. Write a parser that takes the words after `explain` and returns the statement they describe. Start with `select`, and print `scan users` for it.

Two choices make the later steps easier:

- Return a `Result`, so that the caller knows which error to print.
- Keep the `explain` prefix separate from the statement. Stage 3 runs the same statements without the prefix.

**Check:** `explain select` prints `scan users`. `explain select 1` and `explain .exit` both print `error: syntax`, and the shell stays open.

### 2. Preview an insert

Recognize `insert ID NAME` after the prefix: exactly three words. Print `insert users ID NAME`. For now, accept any word as the ID or the name.

An [enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) works well for the statement, because each variant can hold different data. An insert needs an ID and a name, but a select needs nothing. Store the name as a `String`, so that it doesn't depend on the input line.

**Check:** `explain insert 7 Ada` prints `insert users 7 Ada`. `explain insert 7` and `explain insert 7 Ada Lovelace` both print `error: syntax`.

<details>
<summary>Optional practice: Turn words into an enum</summary>

This music player accepts `play TITLE` and `pause`. [Run the program](../rust-notes.md#run-a-scratch-program):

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

It prints `Playing Blue` and `Paused`. The [slice pattern](https://doc.rust-lang.org/reference/patterns.html#slice-patterns) `["play", title]` matches exactly two words, so the program skips `play Blue Moon`.

</details>

<details>
<summary>Optional design: Borrow the name instead</summary>

The statement can hold a `&str` that points into the input line. The enum then needs a lifetime parameter such as `'a`, and you can't clear the line while the statement is in use. In stage 3, a stored row must outlive the line, so it needs its own copy of the name.

</details>

### 3. Validate the ID

Convert the ID to a `u32` with [`parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse). The largest `u32` is 4294967295, so `parse` enforces the upper limit. It doesn't enforce the other rules:

| Text | `parse::<u32>()` | Valid ID |
| --- | --- | --- |
| `0007` | `Ok(7)` | Yes |
| `+7` | `Ok(7)` | No, `+` isn't a digit |
| `0` | `Ok(0)` | No, too small |
| `4294967296` | Error | No, too large |

Check the characters yourself before you convert the text. The [`is_ascii_digit`](https://doc.rust-lang.org/std/primitive.u8.html#method.is_ascii_digit) method can help. When the ID is invalid, return an error that the shell prints as `error: id`.

**Check:** Preview each ID in the table with the name `Ada`. The first prints `insert users 7 Ada`, and the others print `error: id`.

<details>
<summary>Optional practice: Replace an error with your own</summary>

The [`map_err`](https://doc.rust-lang.org/std/result/enum.Result.html#method.map_err) method changes the error inside a `Result` and leaves a successful value alone. [Run this program](../rust-notes.md#run-a-scratch-program):

```rust
#[derive(Debug)]
enum DialError {
    BadSetting,
}

fn setting(text: &str) -> Result<u8, DialError> {
    text.parse::<u8>().map_err(|_| DialError::BadSetting)
}

fn main() {
    for text in ["3", "loud", "256"] {
        println!("{:?}", setting(text));
    }
}
```

It prints `Ok(3)` and then `Err(BadSetting)` twice. The word `loud` isn't a number, and 256 is too large for a `u8`. The `|_|` part is a **closure**, a small unnamed function, that ignores the original error.

</details>

### 4. Validate the name

The name limit is 16 bytes, not 16 characters. In UTF-8, some characters take more than one byte: `café` has four characters but five bytes. The [`len`](https://doc.rust-lang.org/std/primitive.str.html#method.len) method counts bytes.

To check which characters the name contains, use [`chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars) and [`is_alphanumeric`](https://doc.rust-lang.org/std/primitive.char.html#method.is_alphanumeric). Remember to allow `_`.

**Check:** Preview ID `7` with the names `Zoë_2`, `bad!` and `Zoë_2` again. The second prints `error: name`. The others print `insert users 7 Zoë_2`.

## Test your own code

Write a [unit test](../rust-notes.md#write-your-own-tests) that loops over a list of inputs and the result you expect for each. Include these cases:

- The largest valid ID, `4294967295`, and the next number, `4294967296`
- The 16-byte name `éééééééé` and the 17-byte name `ééééééééa`
- A line with two mistakes, such as `explain insert +1 bad!`

Check which error you get, not only that there is one. Otherwise, the test can't catch rules applied in the wrong order.

## Check your work

Run a session that includes lines with more than one mistake:

```sh
printf 'explain insert 007 Ada\nexplain insert +1\nexplain insert +1 bad!\nexplain insert 1 bad!\nexplain select\n.exit\n' | cargo run --offline --quiet
```

The output is the following, with a space after the last prompt:

```text
db> insert users 7 Ada
db> error: syntax
db> error: id
db> error: name
db> scan users
db> 
```

The second line is missing a name, so its shape is wrong and the ID is never checked.

Then run your tests and the course checks:

```sh
cargo test --offline
./course test 2
```

<details>
<summary>Edge cases in the checks</summary>

- **Syntax errors:** `explain`, `explain .exit`, `explain explain select`, `EXPLAIN select`, `explain SELECT`, `explain select 1`, `explain select;`, `explain insert`, `explain insert +1 `, `explain insert 1 Ada Lovelace` and `explain insert -1 ! extra`.
- **Valid IDs:** `1`, `0007`, `000000000000000000001` and `4294967295`.
- **Invalid IDs:** `+1`, `-1`, `0`, `000`, `1.5`, `1x`, `0x10`, the full-width digit `１`, `4` followed by NUL, `4294967296` and `999999999999999999999999`.
- **Valid names:** `A`, `_`, `_9`, `Zoë_2`, `李`, `abcdefghijklmnop` and `éééééééé`.
- **Invalid names:** `abcdefghijklmnopq`, `ééééééééa`, `bad!`, `'Ada'`, `%41`, `Ada;` and `a`, NUL, `b` as one word.
- **Spacing:** Words can be separated by tabs, repeated spaces or an em space (U+2003).

</details>

## Hints

<details>
<summary>Simple names work, but the check with Zoë_2 fails</summary>

That check separates the ID and the name with an em space. How many words does your parser receive?

</details>

<details>
<summary>+1 is accepted, or a very large ID panics</summary>

A successful `parse` only tells you that the number fits. For a very large ID, `parse` returns an error, which is a normal result here. Where do you turn it into `error: id`?

</details>

<details>
<summary>A name that's too long is accepted</summary>

Write down the number of bytes in each character of `ééééééééa`. Does your code count bytes or characters?

</details>

## Checkpoint questions

1. Why can't you check for a `+` sign after you convert the ID to a number?
2. Why is it better for the parser to return a statement than the finished preview text?
3. How can a name contain only valid characters and still be invalid?

<details>
<summary>Compare your answers</summary>

1. `7`, `0007` and `+7` all become the number 7, so the original spelling is lost.
2. Stage 3 needs the ID and the name to store a row. With only the preview text, you'd have to parse it again.
3. It can be too long. Nine copies of `é` are all letters, but they take 18 bytes.

</details>

[Next: Stage 3 · Store and scan rows](03-table.md)
