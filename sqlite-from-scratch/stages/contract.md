# Database contract

[Course](../README.md) · [Shell](01-shell.md) · [Explain](02-explain.md) · [Table](03-table.md)

These are the observable rules for the first three stages. The language is specific to this exercise. There is one table called `users`. No SQLite files or external database are involved.

## Session and lines (stage 1)

1. Start `db` without arguments. With **any** arguments, even one empty string, write exactly `usage: db\n` to stderr, leave stdout empty and exit 2. Do this without waiting for stdin. This takes priority over input, even `.exit`.
2. Otherwise stderr stays empty. Write `db> ` (one trailing space, no newline) to stdout and flush before **each** attempt to read a line, including the first and the one that discovers end of input (EOF). Use the same protocol through a pipe. Never echo input. All responses below go to stdout, one LF (`\n`) after each output line.
3. Read UTF-8, one command per line. LF ends a line, including in CRLF. Process a final nonempty fragment without LF once. At EOF exit 0 with no further output. An empty stream therefore produces exactly `db> `. Invalid UTF-8, actual I/O failures, resource exhaustion and arguments that aren't UTF-8 are outside the exercises and untested.
4. Split each line into words at runs of Unicode whitespace (Rust `str::split_whitespace`), ignoring outer whitespace. No quoting, comments, escapes, decoding or special treatment for `;` or NUL. Words and commands are case-sensitive. A blank line gives no reply. A lone `.tables` prints `users`. A lone `.exit` exits 0 immediately without a reply or another prompt. Ignore any remaining input. Extra words on either command give `error: syntax` and keep the session open.
5. For now all other lines give `error: syntax`. Stages 2 and 3 recognize specific statements before this fallback. Every line error prints just one response and returns to the prompt. Even after errors, normal exit status is 0.

## Statements and previews (stage 2)

1. Recognize `explain insert ID NAME` and `explain select`. Uppercase placeholders stand for individual words. Prefix `explain` exactly once here. Bare statements still give `error: syntax` until stage 3.
2. Apply these checks in order. Stop at the first failure.
   1. Unknown command, missing or extra word, or malformed prefix → `error: syntax`. In particular, `explain insert +1` has a missing name.
   2. An insert ID must consist of ASCII digits 0–9 only and represent 1 through 4294967295 inclusive. Leading zeros are allowed. Otherwise → `error: id`, even for `explain insert +1 bad!`.
   3. A name must occupy 1 through 16 UTF-8 bytes inclusive. Every character must be `_` or pass Rust `char::is_alphanumeric`. Otherwise → `error: name`. Preserve the exact spelling. An absent name fails the shape check.
3. A valid preview prints `insert users ID NAME` (decimal ID without leading zeros) or `scan users`, with single ASCII spaces. Never inspect or modify rows for a preview, even after stage 3.

## Execution and state (stage 3)

1. Each process starts with an empty table. Run bare `insert ID NAME` and `select`. Use the same shape, ID and name rules and error order as stage 2, even if the table contains the ID. Keep the stage 1 shell commands separate. A preview prefix applies only to statements.
2. Only a valid **bare** insert checks for a duplicate numeric ID. If present, print `error: duplicate`. Otherwise add one row and print `ok`. Different IDs may share a name. No exercise-specific row limit applies. The checks sample up to 12 rows.
3. A bare `select` prints each stored row as `ID NAME` in ascending **numeric** ID order, then `rows N`. Use a single ASCII space between fields, original names and unpadded decimal numbers. An empty table prints only `rows 0`.
4. Only a successful insert changes the table. All errors, previews, reads, blanks and `.tables` preserve every row. With `7 Ada` stored, `insert 007 bad! extra` gives `error: syntax`, `insert 007 bad!` gives `error: name`, `insert 007 Lin` gives `error: duplicate` and `explain insert 007 Lin` prints `insert users 7 Lin`. A subsequent scan still shows `7 Ada` and `rows 1` if that was the only row.

## Rule ledger

| Line | Stage 1 | Stage 2 | Stage 3 |
| --- | --- | --- | --- |
| Blank or shell command | Handle in shell | Same | Same |
| `explain` plus a statement | Syntax error | Validate, then preview | Same, even for a duplicate |
| Bare `insert` or `select` | Syntax error | Syntax error | Validate, then execute |
| Other unrecognized input | Syntax error | Same | Same |

Early checks use only examples whose answers still hold in later stages. The temporary syntax fallback for future forms is untested. The runner samples these rules and checks the program's output, streams and status. Internals are up to you.
