# Server contract

[Course home](README.md) · [Library checkpoints](src/lib.rs) · [Course checks](tests/course/)

This page lists the exact rules that the server must follow. Use it to look up details that a stage guide leaves out. How you organize your code is up to you.

Each numbered section belongs to the stage with the same number and adds to the sections before it. **Only build the sections up to your current stage.** When a later stage changes a rule, the checks for earlier stages still pass. For a summary, see [Changes between stages](#changes-between-stages).

The server is a small, local subset of HTTP. The routes, size limits and exit behavior are choices made for this course.

## 1. Listen

### Options

| Options | Result |
| --- | --- |
| None | Listen on port 4221. |
| `--port PORT` | Listen on `PORT`, written with the digits 0–9 only, from 0 through 65535. For 0, the operating system picks a free port. |

Later stages add `--directory`, `--idle-timeout` and `--max-connections`. These rules apply to every option:

- An unknown option, a missing value or an invalid value is an error.
- For an error, print an explanation to stderr and exit with a nonzero status. Don't panic.

### Startup

- Listen on the IPv4 loopback address, `127.0.0.1`, only.
- If the server can't listen on the port, handle it like an invalid option.
- When the server is listening, print exactly one line to stdout: `LISTENING 127.0.0.1:PORT`, where `PORT` is the port it's really using. Flush stdout.
- Print everything else to stderr.

### Connections

- Accept connections repeatedly. In stage 1, close each one without replying.
- In every stage, a connection that sends nothing gets no reply.

## 2. First response

- Read some input before you reply.
- Reply to a normal `GET /` request with `HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n`, then close the connection.
- Through stage 10, handle one request per connection.

These rules apply to every response in every stage:

- Start with `HTTP/1.1`, whatever version the client used.
- End each line of the head with CRLF (`\r\n`), and put a blank line before the body.
- Send exactly one `Content-Length`, with the correct value, even for errors.
- Send an empty body for errors and for `GET /`.
- You can add other valid fields.

The checks compare field names without regard to ASCII case. They check status codes but not the words after them.

## 3. Bound the head

The **head** is everything up to and including the first `\r\n\r\n`.

| Input | Result |
| --- | --- |
| A complete head of 8,192 bytes or fewer | Handle the request. |
| The first 8,192 bytes don't contain a complete `\r\n\r\n` | Send 431 and close, without waiting for more input. |
| The input ends before the head is complete | Close without replying. |

- The head can arrive in any number of reads.
- The limit includes the four bytes of `\r\n\r\n`. It doesn't include bytes after the head.
- Keep any bytes that arrive after the head. Later stages use them.

## 4. Parse the request line

Implement `http_server::parse_request_line` in [the library](src/lib.rs) and use it in the server. Its input is the request line without the CRLF. On success, it returns three string slices that point into the original bytes.

| Part | Rule |
| --- | --- |
| Separators | Exactly one ASCII space between the method and target, and between the target and version. No other whitespace anywhere. |
| Method | A **token**: one or more ASCII letters, digits or characters from ``!#$%&'*+-.^_`\|~``. |
| Target | Starts with `/`. Contains only visible ASCII characters (0x21–0x7e) and no `#`. |
| Version | `HTTP/`, one digit, a period and one digit. Case-sensitive. |

| Input | Parser result | Response |
| --- | --- | --- |
| Breaks a rule in the first table | `ParseError::Malformed` | 400, then close |
| Follows the rules, but the version isn't `HTTP/1.0` or `HTTP/1.1` | `ParseError::UnsupportedVersion` | 505, then close |
| `GET /` | `Ok` | 200 |
| A path with no route | `Ok` | 404 |

## 5. Headers

Each line between the request line and the blank line is a **field**: a name, a colon and a value.

- The name is a token, as defined in [section 4](#4-parse-the-request-line). The colon follows it immediately.
- Remove spaces and tabs from the start and end of the value.
- The value can't contain control bytes (0x00–0x1f or 0x7f), except tab. It can contain bytes greater than 0x7f, so don't assume that it's valid UTF-8.
- A line that starts with a space or tab is invalid.
- Compare field names without regard to ASCII case.
- HTTP/1.1 requires exactly one `Host` field with a nonempty value. In HTTP/1.0, `Host` is optional, but a repeated or empty one is still invalid.

If any field breaks these rules, send 400 and close.

| Request | Response |
| --- | --- |
| `GET /user-agent` | 200 with `Content-Type: text/plain`. The body is the exact bytes of the first `User-Agent` value, or empty if there isn't one. |

## 6. Routing

Turn the request target into a path in this order:

1. Remove the first `?` and everything after it. Don't check the removed part.
2. Decode each `%HH` escape in the path into one byte, where `HH` is two hexadecimal digits in either case. Decode once only, so `%252F` becomes `%2F`.
3. Compare the decoded path with the routes, byte for byte. Case matters.

A `+` stays a `+`. If an escape is invalid or a decoded byte is zero, send 400.

| Request | Response |
| --- | --- |
| `GET /echo/TEXT` | 200 with `Content-Type: text/plain`. The body is the decoded bytes after `/echo/`. They can be empty and can include slashes. |

Earlier routes still work.

## 7. Responses and methods

### The `write_head` function

Implement `write_head` in the library and use it in the server.

- Write `HTTP/1.1 `, the status text and CRLF. Then write each field in order as `Name: value\r\n`. Finish with CRLF.
- Don't add any fields. The caller supplies all of them, including `Content-Length`.
- Assume that the inputs are valid, because they come from your own server.
- Handle a writer that accepts only part of the data, and return any error to the caller.

### Methods

Use the first row that applies:

| Order | Request | Response |
| --- | --- | --- |
| 1 | The method isn't `GET`, `HEAD`, `POST`, `PUT`, `DELETE`, `OPTIONS`, `PATCH`, `TRACE` or `CONNECT` | 501 |
| 2 | The path has no route | 404 |
| 3 | The route doesn't support the method | 405, with an `Allow` field that lists the methods it supports |
| 4 | Supported `HEAD` | The same status and fields as `GET`, including `Content-Length`, but no body |

Every `GET` route also supports `HEAD`. Later stages add `POST` to some routes.

## 8. Binary bodies

### Body length

Work out the length of the request body before you choose a route:

| Request | Result |
| --- | --- |
| Both `Transfer-Encoding` and `Content-Length` | 400 in every stage |
| `Transfer-Encoding` only | 501 until stage 12 |
| `POST` with neither field | 411 |
| Another method with neither field | The body is empty. |
| `Content-Length` that's repeated, empty or contains anything except digits | 400 |
| `Content-Length` greater than 1,048,576 (1 MiB), including numbers too large for an integer type | 413, before you read the body |
| `Content-Length` from 0 through 1,048,576 | Read exactly that many bytes. |

- After an error in this table, close the connection.
- Read the whole body even if the route doesn't use it.
- The body can arrive in any number of reads. If the input ends early, close without replying.

### Echo route

`POST /echo` returns 200 with `Content-Type: application/octet-stream` and the exact request body. This route supports `POST` only.

## 9. Serve files

`--directory DIR` turns on the file route. `DIR` must be an existing directory. Without this option, the route doesn't exist.

`GET /files/NAME` and `HEAD /files/NAME` return 200 for the file `NAME` inside `DIR`. The body is the exact bytes of the file. `NAME` is the decoded path after `/files/`, and it can include subdirectories. Stream large files instead of loading them into memory.

| `NAME` | Response |
| --- | --- |
| Not valid UTF-8 | 400 |
| Contains a `..` component or a backslash, or starts with `/` | 403 |
| Is a symbolic link inside `DIR`, or goes through one | 403 |
| Empty, a directory or missing | 404 |

Check the name before you look for the file. For example, `missing/../x` gets 403.

Choose `Content-Type` from the file extension, without regard to ASCII case:

| Extension | `Content-Type` |
| --- | --- |
| `html` | `text/html` |
| `css` | `text/css` |
| `js` | `text/javascript` |
| `txt` | `text/plain` |
| `png` | `image/png` |
| Anything else | `application/octet-stream` |

These rules assume that no other program changes the directory during a request. They don't make it safe to serve a directory that other people can change.

## 10. Uploads

`POST /files/NAME` creates a file or replaces the whole file, then returns 201 with an empty body. It's available when `--directory` is set.

- Use the body rules from [section 8](#8-binary-bodies) and the name rules from [section 9](#9-serve-files).
- If the parent directory doesn't exist, send 404.
- Other programs must never see a partly written file. If the input ends early, an existing file stays as it was.
- Write to a temporary file with a unique name in the destination directory. Rename it when the whole body is written.
- Clients must not be able to read or write the temporary file by asking for its name.
- Send 201 only after the rename succeeds. If anything fails, delete the temporary file. If the server can't save the file, send 500.

Try uploads only in a directory whose files you can afford to lose.

## 11. Persistent connections

Handle more than one request on each connection.

| Request | After the response |
| --- | --- |
| Any version, with `close` in a `Connection` field | Close |
| HTTP/1.1 without `close` | Keep the connection open |
| HTTP/1.0 with `keep-alive` and without `close` | Keep the connection open |
| HTTP/1.0 with neither | Close |

- A request can have several `Connection` fields, and each can hold a comma-separated list. Check all of them, without regard to ASCII case.
- Send responses in the order of the requests, even if several requests arrive together.
- Read each request's whole body before you start the next request. Keep all bytes that you haven't used yet.
- Ordinary route errors, such as 404, don't close the connection.
- Always close after malformed input, a body length error, 413, 431, 505, an unsupported transfer coding or a failed read or write.

The checks for earlier stages that expect the connection to close send `Connection: close`.

## 12. Chunked input

An HTTP/1.1 request can use `Transfer-Encoding: chunked` instead of `Content-Length`. The value is compared without regard to ASCII case. This also works for `POST`.

A chunked body is a series of chunks followed by `0\r\n\r\n`. Each chunk is a size in hexadecimal digits, CRLF, that many bytes of data and CRLF.

| Input | Response |
| --- | --- |
| A size line that's malformed or longer than 128 bytes, including its CRLF | 400 |
| A missing CRLF after the data | 400 |
| A chunk extension (text after the size) or a trailer (a field after the last chunk) | 400 |
| More than one `Transfer-Encoding` field, or chunked input on HTTP/1.0 | 400 |
| Any other transfer coding, including a list in one field | 501 |
| A size that would take the total data over 1,048,576 bytes, including a hexadecimal size too large for an integer type | 413, before you read that chunk |

- After any of these errors, close the connection.
- Keep any bytes after the body. They belong to the next request.
- Responses still use `Content-Length`.

HTTP itself allows extensions and trailers. This course leaves them out.

## 13. Byte ranges

A `GET` request for a file can include one `Range` field. Positions start at zero, and both ends are included.

| Range | Bytes |
| --- | --- |
| `bytes=START-END` | From `START` through `END`. If `END` is past the end of the file, stop at the last byte. |
| `bytes=START-` | From `START` to the end of the file |
| `bytes=-COUNT` | The last `COUNT` bytes. If `COUNT` is larger than the file, send the whole file. |

| Request | Response |
| --- | --- |
| A range that selects at least one byte | 206 with those bytes, their length, the file's usual `Content-Type` and `Content-Range: bytes START-END/TOTAL` |
| A range that selects nothing: `START` is past the last byte, `END` is less than `START` or `COUNT` is zero | 416 with `Content-Range: bytes */TOTAL` |
| Any valid range on an empty file | 416 with `Content-Range: bytes */0` |
| A malformed range, another unit, more than one range or more than one `Range` field | Ignore the range and send the whole file with 200 |
| `Range` on a `HEAD` request | Ignore the range |

In the responses, `START` and `END` are the first and last positions sent, and `TOTAL` is the size of the file. Numbers in a range are decimal and must fit in a `u64`. A number that doesn't fit makes the range malformed.

## 14. Idle connections

`--idle-timeout SECONDS` sets how long the server waits for a client. The value is a decimal number from 1 through 4294967295. The default is 5.

- If no bytes arrive for that long, close the connection without replying. This applies before the first request, between requests and in the middle of a request.
- Each time bytes arrive, start the wait again.
- Limit how long a write can wait too.
- A failed or abandoned connection must never stop the server from accepting others.

## 15. Concurrent clients

- A client that stops sending must not delay other clients.
- Each connection has its own buffers and gets its responses in order.
- Move each stream to the thread that handles it. Share only settings that don't change.
- Keep accepting connections after a client fails.

## 16. Bounded pool

Implement `ThreadPool` in the library and use it in the server.

- `new(workers, capacity)` takes two positive numbers. Start no more than `workers` threads and reuse them for later jobs.
- `capacity` is the number of jobs that can wait. It doesn't include jobs that are running.
- `try_execute` either accepts a job and runs it exactly once, or returns `Err(Full)` immediately and never runs it.
- In the server, use **4 workers and 8 waiting slots**. Each connection is one job.
- If the pool is full, close the new connection immediately. Don't wait for a request.

Run overload tests only against your own local server.

## 17. Drain and stop

- When a `ThreadPool` is dropped, it stops accepting jobs, finishes every job it already accepted and joins its worker threads. Only then does the drop finish.
- `--max-connections N` makes the server stop after it accepts `N` connections. `N` is a positive decimal number that fits in a `usize`.
- Every accepted connection counts, including empty connections and those closed because the pool is full. Several requests on one connection count once.
- After `N` connections, stop accepting, finish the accepted ones and exit with status 0. Clients that are still connected must finish or time out first.
- Without the option, keep accepting connections.

The checks connect only for their tests. They don't make an extra connection to find out whether the server is ready.

## Changes between stages

| Behavior | Earlier stages | Later stages |
| --- | --- | --- |
| Reply to a connection that sends data | Stage 1: none | Stage 2: 200 |
| Response to a complete head | Stages 2–3: always 200 | Stage 4: depends on the request |
| Request methods | Stages 2–6: not checked | Stage 7: 404, 405 or 501 when a request isn't supported |
| Requests per connection | Stages 2–10: one | Stage 11: many |
| `Transfer-Encoding: chunked` | Stages 8–11: 501 | Stage 12: accepted |
| Clients handled at the same time | Stages 1–14: one | Stage 15: many. Stage 16: 4, with 8 waiting |

## What the checks don't cover

The checks test a sample of these rules. They can't tell you whether every design choice is sound, so write your own tests for cases that they might miss.
