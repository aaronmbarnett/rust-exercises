# How to read the Rust standard library documentation

[Course guide](README.md) · [Stage 1](stages/01.md#step-3-bind-the-listener-and-find-its-address)

Open [TcpListener](https://doc.rust-lang.org/std/net/struct.TcpListener.html) online or run `rustup doc --std` and search for `TcpListener` in your local copy. The summary at the top tells you what the type does. To answer a specific question, jump to the method that interests you.

## Read a signature

Find [accept](https://doc.rust-lang.org/std/net/struct.TcpListener.html#method.accept) under **Implementations**. Read the signature from left to right.

- **What do I need to call it?** `&self` borrows the listener. You can use it again after the call. Other methods take `&mut self` for an exclusive borrow or `self` to take ownership. An associated function like `bind` has no receiver, so you can call it before you have a listener.
- **What do I get back?** In `io::Result<T>`, the `T` is the value you get on success. The parentheses inside the result of `accept` group two values into a tuple. Follow the links to learn what each one represents.
- **What can go wrong?** The error in an `io::Result` is an `io::Error`. Look for an **Errors** section and read the description for conditions that can cause a failure.

## Find an argument type that works

The signature of [bind](https://doc.rust-lang.org/std/net/struct.TcpListener.html#method.bind) uses a trait called [ToSocketAddrs](https://doc.rust-lang.org/std/net/trait.ToSocketAddrs.html). Follow the trait link and look under **Implementors** to see which types you can pass. On a type's own page, **Trait Implementations** shows the same relationship from the other direction.

## Adapt an example

The **Examples** section shows how to call a method. Examples often use `unwrap()` to keep the focus on the successful case. Before you borrow that pattern, decide what your program should do if the call fails. Should the server stop, or could it still serve another client?
