# Stage 3 · Store and scan rows

[Stage 2](02-explain.md) · [Course](../README.md) · [Contract](contract.md) · [Checks](../tester/stages/s03.py)

Make the shell remember a guest list for one session. Your program should be able to refuse a change and show you exactly what it kept. Run commands from `sqlite-from-scratch/`.

```text
db> insert 10 Mina
ok
db> insert 2 Zoë
ok
db> insert 02 Sol
error: duplicate
db> select
2 Zoë
10 Mina
rows 2
db> .exit
```

**What changes.** Stage 2 rejected bare statements. Now `insert ID NAME` and `select` execute, using exactly the same statement validation as their previews. Keep `explain` working. A preview stops before looking at the table, even if executing the statement would fail.

## One number identifies one row

A **primary key** identifies a row uniquely. Here the ID is the key. `2` and `02` identify the same user. Two people can share a name.

A valid instruction can still fail. To find out whether `insert 2 Sol` is well formed, you only need the words on that line. To find out whether you can add the row, you also need the current table. This is why **when** you check matters.

A failed change can be easy to miss. Suppose the program prints `error: duplicate` but the next scan says `2 Sol`. The message looks right. The guest list is wrong. The requirement that the original row survive is a rule about **state**, the information that carries over to the next command.

## Step by step

### 1. Keep rows alive between commands

Draw two boxes. Put the input text and the statement in a box labeled “one command.” Put everything needed by the next `select` in a box labeled “one session.” Which box should survive when the input string is cleared?

Start with a [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html) if you're unsure which collection to use. A vector can grow as you add rows. Its `push` method takes ownership of the value you give it.

#### Rust practice · Move a title into a playlist

Run this [scratch program](../README.md#rust-experiments). Then add `println!("{title}");` after the call to `push`. Predict which line the compiler will flag before you compile again.

```rust
fn main() {
    let title = String::from("Blue");
    let mut playlist = Vec::new();
    playlist.push(title);
    println!("{playlist:?}");
}
```

<details>
<summary>Find the move and the later use</summary>

The first run prints `["Blue"]`. In the second, Rust reports a borrow of a moved value. Find the line marked as the move. The vector now owns the string. The new line tries to read it through the old variable. Printing the vector still works because the vector owns its contents.

</details>

Back in the database, an insert might already own a `String` from stage 2. Could you [move it](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#variables-and-data-interacting-with-move) into a row? If the statement borrows the name, [`str::to_owned`](https://doc.rust-lang.org/std/primitive.str.html#method.to_owned) can make an independent copy. Where will those bytes live when the next command replaces the line?

**Check.** Start with `select` on an empty table. Expect `rows 0`. Then try `insert 0007 Ada` and check for `ok`. Use a debugger or a temporary print to stderr to inspect the collection when the next command arrives. Can you still find Ada? Remove the diagnostic before grading.

### 2. Check the key without losing the old value

Reuse [stage 2's field checks](02-explain.md#requirements). A preview can return its description as soon as it has a valid statement. An actual insert must also ask whether its numeric key is free.

For a vector, picture looking through the rows one by one. When can you stop early? When do you have to reach the end?

[`Iterator::any`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.any) stops at the first match. It takes a **predicate**, a function that answers yes or no for one item. You can write one as a closure like `|item| condition`. Compare this with the closure in [the dial example](02-explain.md#rust-practice--give-a-conversion-error-meaning). Which field of a row determines the answer here?

<details>
<summary>Optional design · Use an ordered map</summary>

A [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) associates keys with values and visits keys in order. An ordered map can spare you a separate sort. Read the return value of [`insert`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.insert) carefully. By the time it tells you about an old value, which name is stored? Compare the [entry API](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html), which distinguishes an occupied key from a vacant one before a write.

</details>

**Check.** In a fresh session, run `insert 7 Ada`, `explain insert 007 Lin` and `insert 007 Lin`. You should see `ok`, `insert users 7 Lin` and `error: duplicate`. Keep this sequence. You'll need one more observation to know whether Ada survived.

### 3. Scan without consuming the table

A reader might run `select` twice. Can the second scan still reach every row?

#### Rust practice · Play the same list twice

**Predict.** In this [scratch program](../README.md#rust-experiments), which line still needs the playlist after the loop? Run it, then remove the `&` from `&playlist` and compile again. Look for the operation that takes ownership this time.

```rust
fn main() {
    let playlist = vec!["Blue", "Gold"];
    for song in &playlist {
        println!("{song}");
    }
    println!("Tracks remaining: {}", playlist.len());
}
```

<details>
<summary>Explain the compiler diagnostic</summary>

The first run prints both titles and `Tracks remaining: 2`. [Iterating over a shared reference](https://doc.rust-lang.org/book/ch08-01-vectors.html#iterating-over-the-values-in-a-vector) lets the loop borrow each item. Without `&` the loop takes the vector by value. Rust flags the later call to `len`. Restore the borrow and try a second loop over the same playlist.

</details>

Now consider order. Compare `2` and `10` as text and then as numbers. Which comes first each way? For a vector, you can keep the rows ordered as you add them or sort a temporary list of references for display. Read [`sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key) and decide what type of key will produce numeric order.

**Check.** Start a fresh session, repeat the three commands from step 2, then run `select`. Expect `7 Ada` followed by `rows 1`. Exit.

In another fresh session, repeat the opening conversation and scan twice before leaving. Restart and try `select` again. Which action changed the count?

## Requirements

1. Keep the [shell](contract.md#session-and-lines-stage-1) and [preview](contract.md#statements-and-previews-stage-2) behavior. Each process starts empty. Recognize bare lowercase `insert ID NAME` and `select` as well as their previews. Each response line goes to stdout with one LF. Prompt again after errors. Stderr stays empty during a session.
2. Use this order for statements. Stop at the first failing check. A blank line or dot command still belongs to the shell.
   1. Check the entire shape, including word count, command spelling and at most one `explain` prefix. Report `error: syntax` for a bad shape.
   2. For inserts, require ASCII digits and a value from 1 through 4294967295, allowing leading zeros. Otherwise report `error: id`.
   3. For inserts, require 1 through 16 UTF-8 bytes of alphanumeric characters (`char::is_alphanumeric`) or underscores. Otherwise report `error: name`.
   4. A preview prints `scan users` or `insert users ID NAME` and stops here. Only a valid bare insert can produce `error: duplicate` for an existing numeric ID.
3. A successful insert adds exactly one row and prints `ok`. Different IDs may have identical names. There is no fixed row limit for this exercise.
4. A bare `select` prints `ID NAME` for each row in ascending numeric ID order, then `rows N` with the count. For an empty table, print the single line `rows 0`. Use single ASCII spaces, unpadded decimal numbers and the name exactly as entered.
5. Only a successful bare insert changes data. Failed commands, previews, scans, `.tables` and blank lines leave **all** rows intact. Leaving the program ends the session. There is no persistence across restarts.

### Predict the next scan

Start a new session with `insert 9 Rae`. For each line below, write down the reply and the rows left in the table. Now type the lines in order. If you disagree with the shell, find the first difference.

```text
insert 009 bad! extra
insert +9 bad!
insert 009 bad!
explain insert 009 Kit
insert 009 Kit
select
insert 8 Bo
select
```

<details>
<summary>Compare the deciding rules and replies</summary>

| Input | First deciding rule | Reply |
| --- | --- | --- |
| `insert 009 bad! extra` | Extra word | `error: syntax` |
| `insert +9 bad!` | Sign on ID | `error: id` |
| `insert 009 bad!` | Invalid name before duplicate | `error: name` |
| `explain insert 009 Kit` | Valid preview, no key lookup | `insert users 9 Kit` |
| `insert 009 Kit` | Same numeric key | `error: duplicate` |
| `select` | No write succeeded since setup | `9 Rae` then `rows 1` |
| `insert 8 Bo` | Valid, unused key | `ok` |
| `select` | Both rows survive | `8 Bo`, `9 Rae`, `rows 2` |

</details>

<details>
<summary>Other boundary inputs in the checks</summary>

- Missing fields (`insert 7`), extra words (`insert 8 Bo extra`, `select extra`, `.exit now`) and uppercase `INSERT 8 Bo` are syntax errors.
- `insert 0 A` and `insert 4294967296 A` fail the ID rule. The endpoints 1 and 4294967295 work. `insert 8 ééééééééa` and `insert 8 A` followed by NUL and `B` fail the name rule. Eight `é` characters fit.
- Repeating `insert 7 Ada` is a duplicate even with identical text. A preview of `insert 007 bad!` still fails the name rule. Whitespace includes tabs and U+2003 just as in stage 2.
- One scan uses IDs 1 through 12 inserted in shuffled order, with names `user_1` through `user_12`. Use `./course test 3 --only --seed 19` to repeat a particular order without updating progress.

</details>

## Test your own code

Give your table a way to report an outcome to its caller. Keeping the printing in the shell lets a test see the same outcome and inspect the table directly.

Write a **sequence test**. Arrange an initial row, attempt a conflicting insert and inspect both the returned error and the next scan. Which assertion would expose a hidden change even if every error string was right?

Now try `insert 4 bad!` with ID 4 free. Correct the name and try again. The corrected insert should succeed. Can you also show that `insert ５ Bo` rejects the full-width digit just as its preview does?

A test beside the table can see private helpers. To exercise the public interface instead, put a test file in `tests/` and import the library through `db::`. Build a fresh table for each independent test so test order can't change the result.

## Check your work

From `sqlite-from-scratch/`, read [the guest list](../examples/guest-list.txt) and predict both scans. Then run it as one session.

```sh
cargo run --offline --quiet < examples/guest-list.txt
```

<details>
<summary>Compare the guest list output</summary>

Here `␠` marks the final space on stdout. There is no final newline.

```text
db> rows 0
db> ok
db> ok
db> insert users 2 Sol
db> error: name
db> error: duplicate
db> 2 Zoë
10 Mina
rows 2
db>␠
```

</details>

Start a fresh session. Expect `db> rows 0\ndb> `. Then run your own tests and the cumulative checks in both build modes.

```sh
printf 'select\n.exit\n' | cargo run --offline --quiet
cargo test --offline
./course test 3
./course test 3 --release
```

## Hints

<details>
<summary>A successful insert is followed by rows 0</summary>

Mark the point at which the collection is created. How many times does that happen between startup and your second scan?

</details>

<details>
<summary>The duplicate error is right but the name changed</summary>

Trace the first operation that can modify the old row. Is the original name still present when you decide to reject the command?

</details>

<details>
<summary>I got error: duplicate for an invalid name</summary>

Try previewing the same bad statement. Both paths need the same validation result before the one that writes is allowed to consult the keys.

</details>

## Checkpoint questions

- What part of a row needs to outlive the buffer that held the command?
- Which line in the guest list demonstrates that explaining an insert doesn't guarantee it can succeed?
- What information does a second scan give you that the first can't?

<details>
<summary>Discuss the answers</summary>

1. Both the numeric ID and the name must survive. The ID is a number you can copy. The name needs storage independent of the reused input buffer.
2. `explain insert 02 Sol` succeeds even though Zoë has ID 2. The preview can establish that the statement is valid. Only execution checks whether the key is free.
3. A scan could print the right rows while removing them. A second scan can expose that mistake. Comparing names as well as counts also catches an accidental replacement.

</details>

## Going further

A duplicate key breaks a rule about what the table may contain. Databases call this a **constraint violation**. SQLite's [default `ABORT` policy](https://sqlite.org/lang_conflict.html) undoes changes from the failing statement while preserving earlier successful statements in the same transaction. Here each insert adds one row, so you can decide whether to allow the change before making it.

An [index](https://sqlite.org/queryplanner.html) lets SQLite locate keys without inspecting every row. An ordered index can also help deliver results in a requested order. Our scans always use numeric ID order. In SQLite, use [`ORDER BY`](https://sqlite.org/lang_select.html#the_order_by_clause) when the order matters.

**Optional experiment.** On paper, line up IDs 1 through 4. Predict how many comparisons a search from the beginning needs for ID 1, ID 4 and a missing ID. Trace the comparisons, then repeat with IDs 1 through 8, looking for the first, last and a missing key. Which searches got more expensive? If you used a vector, try counting comparisons in your program and remove the counter afterward.

You've built a working in-memory table and a shell that can explain its own statements. [Pause here for review](review.md).
