# Rust Practice

A personal library project for learning Rust through small concept demos, algorithms, coding problems, and interview exercises. Each exercise can be tested independently.

## Layout

| Path | Purpose |
| --- | --- |
| `src/concepts/basics/` | Language, modules, standard library, files, CLI, and errors |
| `src/concepts/concurrency/` | Async, threads, channels, synchronization, processes, subprocesses, and cleanup |
| `src/algorithms/` | Algorithm implementations with nearby tests |
| `src/problems/leetcode/` | LeetCode exercises |
| `src/problems/hackerrank/` | HackerRank exercises |
| `src/interviews/` | Company and mock interview exercises |

## Setup

Install the tools on macOS with Homebrew.

```sh
brew install rust
```

For a rustup-managed toolchain, install [rustup](https://rustup.rs/) first and run the following commands.

```sh
rustup default stable
```

Check the installed versions.

```sh
rustc --version
cargo --version
```

Keep the tools current with `brew upgrade rust` or `rustup update stable`.

## Run and test

Run these commands from the repository root.

```sh
cargo test
cargo test concepts::basics::ownership
cargo test concepts::concurrency::threads
cargo test algorithms::binary_search
```

Use `cargo check --tests` to check the practice modules without running them. Add `-- --nocapture` to `cargo test` to see any printed output.

## Add an exercise

Create a file such as `src/concepts/basics/new_topic.rs` with an exercise and its tests.

```rust
#[test]
fn adds_numbers() {
    assert_eq!(2 + 3, 5);
}
```

Declare it in `src/concepts/basics/mod.rs` so Cargo and rust-analyzer can discover it.

```rust
mod new_topic;
```

Run it with `cargo test new_topic`.

## External dependencies

The root `Cargo.toml` specifies the Rust edition and dependencies for all modules. Add a dependency with a command such as `cargo add serde_json` when needed.
