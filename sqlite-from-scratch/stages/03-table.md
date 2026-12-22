# Stage 3 · Store and scan rows

[Stage 2](02-explain.md) · [Course](../README.md) · [Contract](contract.md) · [Checks](../tester/stages/s03.py)

In this stage your shell runs statements and remembers the rows until the program ends:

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

## What to build

Run `insert` and `select` when they appear without `explain`:

| Line | Reply |
| --- | --- |
| `insert ID NAME`, if the ID is new | `ok` |
| `insert ID NAME`, if the ID already exists | `error: duplicate` |
| `select` | Each row as `ID NAME`, in numeric ID order, and then `rows N`. |

The following rules also apply:

- **IDs are unique.** The ID is the table's **primary key**, the value that identifies a row. `2` and `02` are the same ID. Two rows can have the same name.
- **Validation comes first.** Use the rules and the order from stage 2, and check for a duplicate last.
- **Previews don't look at the table.** `explain insert 2 Sol` succeeds even if ID 2 exists.
- **Only a successful insert changes the table.** After any error, every row is still there with its original name.
- **Each run starts with an empty table.** Nothing is saved when the program ends.

For the exact rules, see [the contract](contract.md#execution-and-state-stage-3).

## Steps

Run every command from `sqlite-from-scratch/`.

### 1. Accept statements without the prefix

Parse `insert ID NAME` and `select` with the parser from stage 2, whether or not the line starts with `explain`. For now, reply `ok` to every valid insert and `rows 0` to every select.

**Check:** `select` prints `rows 0` and `insert 7 Ada` prints `ok`. `insert +7 Ada` prints `error: id`. `explain select` still prints `scan users`.

### 2. Store the rows

Create a collection for the rows and add each valid insert to it. Then make `select` print every row and the count, in any order for now.

The collection must last for the whole session, so create it before the loop starts. A [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html) is a good first choice. Each row needs its own copy of the name, because the input line is cleared before the next command. If your statement already owns a `String`, you can move it into the row.

**Check:** `insert 0007 Ada` prints `ok`. `select` then prints `7 Ada` and `rows 1`. If you restart the program, `select` prints `rows 0`.

<details>
<summary>Optional practice: Move a value into a vector</summary>

[Run this program](../rust-notes.md#run-a-scratch-program), then add `println!("{title}");` after the call to `push` and compile it again:

```rust
fn main() {
    let title = String::from("Blue");
    let mut playlist = Vec::new();
    playlist.push(title);
    println!("{playlist:?}");
}
```

The first version prints `["Blue"]`. The second doesn't compile, because `push` moved the string into the vector and `title` can't be used anymore.

</details>

### 3. Print the rows in order

Print the rows in ascending ID order. Compare the IDs as numbers: as text, `10` comes before `2`. You can keep the rows sorted when you add them, or sort a list of references before you print. For the second option, see [`sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key).

A scan must not use up the table. Loop over a reference to the collection, so that the rows are still there for the next `select`.

**Check:** Run `insert 10 Mina`, `insert 2 Zoë` and then `select` twice. Both scans print `2 Zoë`, `10 Mina` and `rows 2`.

<details>
<summary>Optional practice: Loop over a list twice</summary>

[Run this program](../rust-notes.md#run-a-scratch-program), then remove the `&` before `playlist` and compile it again:

```rust
fn main() {
    let playlist = vec!["Blue", "Gold"];
    for song in &playlist {
        println!("{song}");
    }
    println!("Tracks remaining: {}", playlist.len());
}
```

The first version prints both titles and `Tracks remaining: 2`. Without the `&`, the loop takes ownership of the vector, so the call to `len` doesn't compile.

</details>

### 4. Reject duplicate IDs

Before you add a row, check whether its ID is already in the table. If it is, print `error: duplicate` and leave the table alone.

For a vector, [`Iterator::any`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.any) tells you whether at least one item meets a condition. You write the condition as a closure, such as `|item| condition`.

**Check:** In a new session, run these commands:

| Command | Reply |
| --- | --- |
| `insert 7 Ada` | `ok` |
| `explain insert 007 Lin` | `insert users 7 Lin` |
| `insert 007 Lin` | `error: duplicate` |
| `select` | `7 Ada` and `rows 1` |

The last command matters most. The error message can be correct even if the program replaced Ada's name.

<details>
<summary>Optional design: Use an ordered map</summary>

A [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) stores values by key and keeps the keys in order, so you don't need to sort. Be careful with its `insert` method: if the key exists, it replaces the old value. The [entry API](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html) lets you check whether a key is taken before you write.

</details>

## Test your own code

Have your table return the result of an insert instead of printing it. A test can then check both the result and the rows.

Write tests for these cases, and create a new table in each one:

- Insert a row, then insert the same ID with a different name. Check the error and that the original name is still there.
- Insert `4 bad!`, then `4 Bo`. The first fails and the second succeeds.
- Scan twice and compare the results.

## Check your work

The file [guest-list.txt](../examples/guest-list.txt) contains a complete session. Read it and predict the output, then run it:

```sh
cargo run --offline --quiet < examples/guest-list.txt
```

<details>
<summary>Compare the output</summary>

There's a space after the last prompt.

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
db> 
```

</details>

Then run your tests and the course checks. Check the release build too, because it handles integer overflow differently:

```sh
cargo test --offline
./course test 3
./course test 3 --release
```

<details>
<summary>Which error comes first?</summary>

Suppose the table contains only `9 Rae`. These lines run in order:

| Line | Reply | Reason |
| --- | --- | --- |
| `insert 009 bad! extra` | `error: syntax` | There's an extra word. |
| `insert +9 bad!` | `error: id` | The ID is checked before the name. |
| `insert 009 bad!` | `error: name` | The name is checked before duplicates. |
| `explain insert 009 Kit` | `insert users 9 Kit` | A preview doesn't look at the table. |
| `insert 009 Kit` | `error: duplicate` | ID 9 exists. |
| `select` | `9 Rae`, `rows 1` | No insert has succeeded. |
| `insert 8 Bo` | `ok` | ID 8 is new. |
| `select` | `8 Bo`, `9 Rae`, `rows 2` | Both rows are stored. |

</details>

<details>
<summary>Edge cases in the checks</summary>

- **Syntax errors:** `insert 7`, `insert 8 Bo extra`, `select extra`, `.exit now` and `INSERT 8 Bo`.
- **Invalid IDs:** `insert 0 A` and `insert 4294967296 A`. The IDs 1 and 4294967295 are valid.
- **Invalid names:** `insert 8 ééééééééa` and `insert 8 A` followed by NUL and `B`.
- **Duplicates:** Repeating `insert 7 Ada` is a duplicate, even with the same name.
- **Order:** One check inserts IDs 1 through 12 in random order. To repeat an order, use the `--seed` flag, as in `./course test 3 --only --seed 19`.

</details>

## Hints

<details>
<summary>An insert succeeds, but select prints rows 0</summary>

Find the line that creates your collection. How many times does it run during one session?

</details>

<details>
<summary>The duplicate error is right, but the name changed</summary>

Find the first line that can change the old row. Does it run before or after you check for a duplicate?

</details>

<details>
<summary>I get error: duplicate for an invalid name</summary>

Try the same statement with `explain`. Do both paths validate the statement before anything looks at the table?

</details>

## Checkpoint questions

1. Which parts of a row must outlive the input line?
2. Why can `explain insert 2 Sol` succeed when `insert 2 Sol` fails?
3. What can a second `select` tell you that the first can't?

<details>
<summary>Compare your answers</summary>

1. The ID and the name. The ID is a number, so it's copied. The name needs its own `String`.
2. The preview only checks that the statement is valid. Running the insert also checks whether the ID is taken.
3. It shows whether the first scan removed or changed any rows.

</details>

## Optional: Compare with SQLite

A duplicate key breaks a rule about what the table can contain. Databases call this a [constraint violation](https://sqlite.org/lang_conflict.html).

Your table might look at every row to find an ID. SQLite uses an [index](https://sqlite.org/queryplanner.html) to find a key without reading the whole table. To see the difference, count the comparisons your search makes for a missing ID with four rows, then with eight.

[Next: Review](review.md)
