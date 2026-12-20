# Rust Practice

A personal workspace for learning Rust through small concept demos, algorithms, coding problems, and interview exercises. Each Rust file can be read, run, and tested on its own.

## Layout

| Path | Purpose |
| --- | --- |
| `concepts/basics/` | Language, modules, standard library, files, CLI, and errors |
| `concepts/concurrency/` | Async, threads, channels, synchronization, processes, subprocesses, and cleanup |
| `algorithms/` | Algorithm implementations with nearby tests |
| `problems/leetcode/` | LeetCode exercises |
| `problems/hackerrank/` | HackerRank exercises |
| `interviews/` | Company and mock interview exercises |

## Setup

Install the tools on macOS with Homebrew.

```sh
brew install rust rust-script
```

For a rustup-managed toolchain, install [rustup](https://rustup.rs/) first and run the following commands.

```sh
rustup default stable
cargo install rust-script --locked
```

Check the installed versions.

```sh
rustc --version
cargo --version
rust-script --version
```

Keep the tools current with `brew upgrade rust rust-script`, or, if using rustup, `rustup update stable` followed by `cargo install rust-script --locked`.

## Run and test

Run these commands from the repository root.

```sh
rust-script concepts/basics/ownership.rs
rust-script concepts/concurrency/threads.rs
rust-script algorithms/binary_search.rs
rust-script --test algorithms/binary_search.rs
```

`rust-script` compiles each file as needed and caches the generated build. Every script uses a `main` function and can include unit tests in a `#[cfg(test)]` module. See the [rust-script documentation](https://rust-script.org/).

The installed `rust-script` defaults to Rust edition 2021, even with the latest compiler. For a script using Rust 2024 edition-specific features, put this manifest at the top of the file.

````rust
//! ```cargo
//! [package]
//! edition = "2024"
//! ```

fn main() {
    println!("Rust 2024");
}
````

## External dependencies

Declare dependencies at the top of a script when needed.

```rust
// cargo-deps: serde_json="1"

fn main() {
    let data = serde_json::json!({ "language": "Rust" });
    println!("{data}");
}
```
