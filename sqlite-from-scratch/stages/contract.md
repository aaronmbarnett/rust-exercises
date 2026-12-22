# Database contract

[Course](../README.md) · [Shell](01-shell.md) · [Explain](02-explain.md) · [Table](03-table.md)

This page lists the exact rules that the program must follow. Use it to look up details that a stage guide leaves out. How you organize your code is up to you.

## Session and lines (stage 1)

A **session** is one run of `db`.

### Startup

- The program takes no arguments.
- If there are any arguments, even one empty string, write exactly `usage: db\n` to stderr and nothing to stdout, then exit with status 2.
- Reject arguments before you read any input.

### Prompt and output

- Write `db> `, with one space at the end and no newline, before every attempt to read a line. This includes the first read and the read that finds the end of the input.
- Flush the prompt before you read.
- Behave the same way in a terminal and through a pipe. Never print the input back.
- Write all replies to stdout. End each line of a reply with one line feed (`\n`).
- Write nothing to stderr during a session.

### Input

- Input is UTF-8, with one command per line.
- A line ends with `\n` or `\r\n`. If the last line has no line ending, process it like any other line.
- At the end of the input, exit with status 0 and print nothing more. Empty input therefore produces exactly `db> `.

### Commands

- Split each line at Unicode whitespace, as Rust's `str::split_whitespace` does. Ignore whitespace at the start and end.
- Commands are case-sensitive.
- There are no quotes, comments, escapes or encoded characters. Treat `;` and NUL like any other character.

| Line | Behavior |
| --- | --- |
| Blank | Print nothing and prompt again. |
| `.tables` | Print `users`. |
| `.exit` | Exit immediately with status 0. Don't print a reply or another prompt, and ignore any remaining input. |
| Anything else, including extra words after a command | Print `error: syntax`. |

After an error, prompt again. Errors during a session don't change the exit status.

## Statements and previews (stage 2)

- Recognize `explain select` and `explain insert ID NAME`, where `ID` and `NAME` are one word each. The word `explain` appears exactly once.
- For a valid select, print `scan users`.
- For a valid insert, print `insert users ID NAME`, separated by single spaces. Print the ID without leading zeros and the name exactly as typed.
- A preview never reads or changes the table.

Check a statement in this order. Print only the first error:

| Order | Rule | Error |
| --- | --- | --- |
| 1 | The command words, the prefix and the number of words are correct. | `error: syntax` |
| 2 | The ID contains only the ASCII digits 0–9 and its value is from 1 through 4294967295. Leading zeros are allowed. | `error: id` |
| 3 | The name is 1 through 16 bytes long in UTF-8. Every character is `_` or passes `char::is_alphanumeric`. | `error: name` |

For example, `explain insert +1` is a syntax error because the name is missing. `explain insert +1 bad!` is an ID error.

## Execution and state (stage 3)

- Each run starts with an empty table.
- Run `insert ID NAME` and `select` without a prefix. Validate them in the same order as previews.
- After an insert passes validation, check whether its numeric ID exists. If it does, print `error: duplicate`. Otherwise, add one row and print `ok`.
- Different IDs can have the same name. There's no limit on the number of rows.
- For a select, print each row as `ID NAME` with a single space, in ascending numeric order. Then print `rows N`, where `N` is the number of rows. For an empty table, print only `rows 0`.
- Only a successful insert changes the table. Errors, previews, selects, blank lines and `.tables` leave every row as it was.

For example, suppose the table contains only `7 Ada`:

| Line | Reply |
| --- | --- |
| `insert 007 bad! extra` | `error: syntax` |
| `insert 007 bad!` | `error: name` |
| `insert 007 Lin` | `error: duplicate` |
| `explain insert 007 Lin` | `insert users 7 Lin` |
| `select` | `7 Ada`, then `rows 1` |

## Changes between stages

| Line | Stage 1 | Stage 2 | Stage 3 |
| --- | --- | --- | --- |
| Blank line, `.tables` or `.exit` | Handled by the shell | Same | Same |
| `explain` and a statement | `error: syntax` | Validate and preview | Same |
| `insert` or `select` alone | `error: syntax` | `error: syntax` | Validate and run |
| Anything else | `error: syntax` | Same | Same |

## What the checks don't cover

- The checks don't test invalid UTF-8, failed reads or writes, running out of memory or arguments that aren't UTF-8.
- The checks for an early stage still pass after you finish a later one. They don't test lines whose behavior changes, such as `select` in stage 1.
