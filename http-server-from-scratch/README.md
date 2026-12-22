# Build an HTTP server from scratch in Rust

[All exercises](../README.md) · [Start stage 1](stages/01.md) · [Server contract](contract.md) · [Testing guide](testing.md) · [Course checks](tests/course/)

What happens between typing an address in a browser and seeing a page? In this course you'll write the program on the other end of that connection. By the end you'll be able to explain why one read can contain half a request or two whole requests, whose memory a parsed path points into, and what happens when every worker is busy.

You'll build one server across 17 stages. Each stage pairs a working feature with a Rust skill and a look at how that problem changes in production. The implementation uses safe Rust and the standard library. Write the server yourself. The course supplies a starting point, a protocol to implement, and tests you can inspect.

## Get started

You should be able to read functions, loops, structs and simple `match` expressions. A first acquaintance with `&` and `&mut` helps. You'll practice borrowing in context before you need to write a lifetime annotation. No networking background is assumed.

Use macOS or Linux, including WSL 2, with Rust 1.85 or newer (edition 2024) and permission to open local TCP sockets. The optional manual checks use curl and netcat (`nc`). The compiler, Cargo and the standard library are enough to build and grade offline. External reading links are optional.

Run commands **in this directory**, where Cargo picks up the course alias.

```sh
rustc --version
cargo test --offline
cargo course status
cargo course test
```

The first command checks your version. The practice test in [tests/practice.rs](tests/practice.rs) demonstrates a partial read. The course runner should then report a missing readiness line. That's your starting point. An error about a missing tool or inability to bind a socket means your environment needs attention.

1. Open [Stage 1](stages/01.md). Read what to build, then follow the steps in order. Each step ends with a check.
2. Edit [src/main.rs](src/main.rs). Run `cargo check` often. Read the compiler's first diagnostic before chasing later ones. In Stage 1, [write your first unit test](stages/01.md#3-write-your-first-unit-test) as soon as the parser is ready.
3. Try `cargo run -- --port 4221` in one terminal and the guide's client commands in another. Stop the manual server with Ctrl+C when you're done.
4. Finish the tests from the stage's **Test it** section. Run `cargo test`, then `cargo course test`. If a check fails, compare the escaped request and response with the rules in the guide.
5. Answer the checkpoint questions before you open the answers. The optional practice and reading are extra. Keep a working copy before starting the next stage.

[Reading Rust documentation](rustdoc.md) walks you through a method signature. The [testing guide](testing.md) explains where tests go, how to run some of them instead of all, and how to try out a guide's Rust examples in a scratch file.

## Course map

| Stage | Feature | Rust practice | Testing | Beyond the exercise |
| --- | --- | --- | --- | --- |
| [01](stages/01.md) | Listen on localhost | Ownership, errors, `?` | Your first unit test | Load balancers and network namespaces |
| [02](stages/02.md) | Reply with 200 OK | Byte slices, `Read`, `Write`, cleanup | I/O without a network | TLS and protocol negotiation |
| [03](stages/03.md) | Read a complete head | Mutable borrows, bounded buffers | Boundaries and every split | Memory limits per connection |
| [04](stages/04.md) | Parse the request line | Borrowed structs and lifetimes | Integration tests and error variants | Allocation costs and parser libraries |
| [05](stages/05.md) | Read header fields | Iterators, collections, `Option` | Test helpers and readable bytes | Proxies and trust boundaries |
| [06](stages/06.md) | Route decoded paths | Enums, pattern matching, `Cow` | Table-driven tests | Routers and middleware |
| [07](stages/07.md) | Write responses and support HEAD | Traits, generics, custom errors | Fake writers | Negotiation and compression |
| [08](stages/08.md) | Read binary bodies | Checked arithmetic, precise reads | Checking what's left over | Streaming and backpressure |
| [09](stages/09.md) | Stream static files | Paths, files, copying bytes | Temporary directories | CDNs, caching and kernel I/O |
| [10](stages/10.md) | Accept uploads | Cleanup and failure recovery | Failure paths and regression tests | Object storage and durability |
| [11](stages/11.md) | Keep connections open | Borrow scopes and buffer reuse | A handler without sockets | Connection pools, HTTP/2 and HTTP/3 |
| [12](stages/12.md) | Decode chunked bodies | State machines | A one-byte-at-a-time reader | Intermediaries and framing |
| [13](stages/13.md) | Serve byte ranges | Seeking and reader adapters | Choosing cases | Media delivery and resumable downloads |
| [14](stages/14.md) | Handle idle clients | Durations and error classification | Constructed errors and port 0 | Deadlines and retries |
| [15](stages/15.md) | Serve concurrent clients | Threads, `move`, `Send`, `Sync`, `Arc` | Threads in tests | Event loops and asynchronous I/O |
| [16](stages/16.md) | Bound the worker pool | Channels, locks, closures, trait objects | Channels instead of sleeps | Queues and overload |
| [17](stages/17.md) | Drain and shut down | `Drop`, joins, RAII | Testing shutdown | Health checks and deployments |
| [Afterward](stages/18.md) | Trace one deployed request | Map your code to the Rust ecosystem | Property tests and fuzzing | Caching, scaling and observability |

## How feedback works

| Command | Effect |
| --- | --- |
| `cargo course status` | Mark passed stages and show the next guide. |
| `cargo course test` | Recheck saved stages plus the next one. After completion, repeat all 17. |
| `cargo course test 5` | Check stages 1 through 5, saving each consecutive success. |
| `cargo course test 5 --only` | Check only stage 5 without changing progress. |
| `cargo course test -v` | Include bounded, escaped wire traces and server diagnostics on successful checks too. |
| `cargo course reset` | Forget local progress. Your source and tests stay intact. |
| `cargo test` | Run your ordinary Rust tests independently of the graded checks. |

The [runner](runner/src/main.rs) stores the highest completed stage in `.course-progress`. It stops on the first failure and preserves your previous high point. To revisit a lesson without advancing, use its number and `--only`. A compiler error can prevent any stage from running because the exercises share one program.

Most checks start the compiled binary in a temporary directory and send actual TCP messages. Port zero requests a fresh port. No probe connection is needed. The default-port check is skipped if something already uses 4221. Failures show recent events. In traces, `\r\n` represents two actual bytes. Long payloads are abbreviated.

Three Rust checkpoints call [src/lib.rs](src/lib.rs) directly. Leave all the stubs in place until you reach them, since the grader compiles together. You may rename underscored parameters and organize your modules freely. Keep the public signatures, and use your implementations in the server.

- Stage 4 checks that fields borrow the original input.
- Stage 7 tries your writer with short writes and a failing destination.
- Stages 16 and 17 submit jobs directly and observe capacity, reuse and shutdown.

Read the tests when curious. [Basics](tests/course/basics.rs), [files and framing](tests/course/storage.rs) and [concurrency](tests/course/workers.rs) are organized in course order. The [contract](contract.md) collects rules across stages. The grader samples those rules. It cannot tell you whether every design choice is sound. Add tests for the cases you think it missed.

## Use the server

After stage 9, run `cargo run -- --directory examples/site` and try [the example site](http://127.0.0.1:4221/files/index.html). It sends requests to your server and displays the bytes it receives. A browser may open speculative connections that occupy a single-threaded listener. Use curl while developing, and come back after stage 15. Use a disposable copy of the directory for upload experiments.

Keep this project on loopback. The course implements a teaching subset of HTTP/1.1 and limited 1.0 compatibility. It intentionally omits authentication, encryption and many production safeguards. Each guide calls out the consequences. The [final chapter](stages/18.md) connects the pieces.

## Getting unstuck

- Run `rustup doc --std` or `rustup doc --book` if you installed local Rust documentation. Read the signature, especially which arguments are moved or borrowed. Use `rustc --explain E0502` as an example of looking up a compiler diagnostic.
- Reproduce a failing case with a tiny in-memory unit test before returning to the socket. Use `cargo fmt --check` and `cargo clippy --all-targets` if you have those components.
- Use the hints one at a time. If you use an AI assistant, ask for explanations and debugging questions. [Tutor guidance](AGENTS.md) keeps the implementation work in your hands.
