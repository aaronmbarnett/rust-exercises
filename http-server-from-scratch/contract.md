# Server contract

[Course home](README.md) · [Rust checkpoints](src/lib.rs) · [Readable tests](tests/course/)

Use this page to look up details while building. Each numbered section adds to the previous ones. **Only implement through your current stage.** When a later stage changes a rule, earlier checks use inputs that still work. This is a deliberately limited local HTTP server. Choices such as routes, limits and exit behavior belong to this exercise.

## 1. Listen

Run `cargo run -- --port 4221`. Bind IPv4 loopback only. Default port 4221. Allow decimal digits from 0 through 65535, where 0 lets the OS choose. After binding, print exactly one line to stdout, `LISTENING 127.0.0.1:4221` with the **actual** port, and flush it. Use stderr for diagnostics. For all options, reject unknown, missing or invalid arguments with an explanation on stderr and nonzero exit. Handle bind failures the same way. Accept and close connections repeatedly. An empty connection gets no reply, even in later stages.

## 2. First response

Read something first. For a normal `GET /` request send `HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n`, then close. Through stage 10 handle one request per connection. Always use HTTP/1.1 in responses, CRLF after each line and a blank line before the body. Send one accurate Content-Length on every final response, including errors. Extra valid fields are fine. Use empty bodies for errors and for `GET /`. Field names compare without ASCII case. The grader checks status codes, not reason phrases.

## 3. Bound the head

Wait for the first `\r\n\r\n`, even across reads. The head, including that delimiter, may occupy **8192 bytes**. If the first 8192 bytes contain no complete delimiter, send 431 and close. Body bytes do not count. Drop incomplete requests on EOF without a reply. Save bytes read ahead for later stages.

## 4. Parse the request line

Implement and use `http_server::parse_request_line` from [the library](src/lib.rs). Input excludes CRLF. Return three slices of the original bytes as strings. Require exactly one ASCII space between each pair, no other whitespace. Method is a nonempty HTTP token (ASCII letters, digits and `!#$%&'*+-.^_\x60|~`, where `\x60` denotes the backtick). Target starts with / and contains only visible ASCII, no fragment (#). Version has the case-sensitive shape `HTTP/D.D`, each D one digit. Malformed input gives `Malformed` and 400. Other well-shaped versions besides HTTP/1.0 and HTTP/1.1 give `UnsupportedVersion` and 505. Close on either. Route GET / to 200 and unknown paths to 404.

## 5. Headers

Require a token name immediately followed by a colon on each line. Reject folding, stray control bytes (except horizontal tab in values) and DEL. Trim outer spaces and tabs from values. Require exactly one nonempty Host for 1.1, optional for 1.0. Reject duplicate or empty Host. Errors give 400 and close. `GET /user-agent` returns the first trimmed User-Agent value as bytes, or empty if absent, with 200 and `Content-Type: text/plain`. Avoid assuming all field bytes are UTF-8.

## 6. Routing

Split at the first ? and ignore the query. Decode %HH bytes in the path exactly once before matching. Keep + literal. Invalid escapes and decoded NUL give 400. Paths compare byte for byte with case. `GET /echo/TEXT` returns the decoded suffix, including slashes or an empty suffix, with 200 and `Content-Type: text/plain`. Keep the earlier routes.

## 7. Responses and methods

Implement and use `write_head` from the library. Write `HTTP/1.1 `, the supplied status text and CRLF, then each supplied field in order as `Name: value\r\n`, then CRLF. Inputs here are trusted response metadata. Add no fields in this helper. Handle short writes, propagate errors. HEAD mirrors GET status and headers (including length) but sends no body. Recognize GET, HEAD, POST, PUT, DELETE, OPTIONS, PATCH, TRACE and CONNECT. For the origin-form targets in this course, unknown method gives 501, unknown route 404, known route with disallowed method 405 plus Allow listing the supported methods. All existing GET routes support HEAD. Later POST routes extend the allowed sets.

## 8. Binary bodies

`POST /echo` returns 200 with the exact body and `Content-Type: application/octet-stream`. This route supports POST only. Check framing before selecting the route. Require Content-Length for POST (411 if absent). Otherwise a missing length means zero. Accept a single nonempty decimal value, zero through **1 MiB (1048576 bytes)** inclusive. Reject invalid or repeated lengths with 400, excessive decimal values (including overflow) with 413 before reading the body. Refuse Transfer-Encoding with 501 until stage 12. Transfer-Encoding together with Content-Length always gives 400. Close on framing errors. Consume exactly the declared bytes even for ignored bodies. Handle split reads and early EOF as in stage 3.

## 9. Serve files

Enable `GET /files/NAME` and HEAD with `--directory DIR` pointing to an existing directory. Without it the route is absent. Return 200 and the exact file bytes. Use text/html, text/css, text/javascript, text/plain and image/png for html, css, js, txt and png extensions respectively (ASCII case insensitive), otherwise application/octet-stream. Support nested directories. Empty names, directories and missing files give 404. Reject decoded .. components, absolute paths after the prefix, backslashes and **any symlink below DIR** with 403. File names in this exercise must be UTF-8 (400 otherwise). Stream large files. Use a private fixture tree with no external filesystem changes during requests. These rules alone cannot protect a shared directory against races.

## 10. Uploads

Add POST to the enabled file route. Use stage 8 framing and stage 9 path rules. Create or fully replace a file, returning 201 and an empty body. Missing parent directories give 404. Never expose a partial upload or truncate the original on early EOF. Write a unique temporary file in the destination directory, then rename after the complete write. Clean up on failure. Keep the exercise local, using only disposable files.

## 11. Persistent connections

Serve requests repeatedly on one connection. HTTP/1.1 persists by default. HTTP/1.0 needs an explicit keep-alive. Match Connection tokens across fields and comma lists case-insensitively. A close token wins. Send responses in order even when requests arrive together. Consume declared bodies before reusing the stream and preserve all unread bytes. Allow reuse after ordinary route errors such as 404. Close on malformed input, framing errors, 413, 431, 505, unsupported transfer codings and I/O failures. Earlier tests that depend on closure use Connection: close.

## 12. Chunked input

Accept a single Transfer-Encoding of chunked (case insensitive) on HTTP/1.1 as an alternative to Content-Length, including POST. Read hexadecimal sizes followed by CRLF, that many bytes and CRLF, ending with `0\r\n\r\n`. Bound each size line to 128 bytes including CRLF. Check the **sum** against stage 8's limit before taking each chunk (413). Reject malformed sizes, missing delimiters, extensions, nonempty trailers, repeated Transfer-Encoding fields or HTTP/1.0 chunking with 400. Other transfer codings, including lists of codings in one field, get 501. An all-hex size too large to represent also exceeds the body limit (413). Close on these errors. Preserve pipelined bytes. Output still uses Content-Length. Extensions and trailers are deliberately outside this subset.

## 13. Byte ranges

On file GET support a single Range field with `bytes=start-end`, `bytes=start-` or `bytes=-count`. Indices start at zero and include both ends. Clamp the end or suffix to the file. Send 206 with the selected bytes, their length and `Content-Range: bytes start-end/total`. Unsatisfiable ranges (including zero suffix, reversed endpoints and any range on an empty file) give 416 with `Content-Range: bytes */total`. Ignore malformed, multiple or unsupported ranges and Range on HEAD. Use decimal u64 numbers. An overflowing number counts as malformed.

## 14. Idle connections

Add `--idle-timeout SECONDS` (positive decimal u32, default 5). Close silently after that much read inactivity, including before the first request, between requests and midway through a message. Received bytes restart the idle interval. Bound writes too. A broken connection must never take down the listener.

## 15. Concurrent clients

A stalled client must not block another client. Keep each connection's requests in order and its buffers private. Move owned streams to workers and share immutable configuration. Keep serving after client failures.

## 16. Bounded pool

Implement and use `ThreadPool` in the library. `new(workers, capacity)` takes positive counts. Run at most that many jobs concurrently on reusable workers. The capacity counts waiting jobs. `try_execute` accepts a move-only job exactly once or returns `Err(Full)` without waiting for space. Never run a rejected job. In the server use **4 workers and 8 waiting slots**, one connection per job. Close excess connections promptly without waiting for a request. Scripted overload is local only.

## 17. Drain and stop

Dropping the pool stops submissions, finishes all accepted jobs and joins the workers before returning. Add optional `--max-connections N` (positive decimal usize). After N accepts, including empty or rejected connections, stop accepting and drain the pool. Exit successfully. Without the flag, keep listening. There is no test readiness connection beyond the printed address. The finite limit models a shutdown trigger. Long-lived clients still need to finish or time out.
