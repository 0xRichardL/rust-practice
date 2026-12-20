# AGENTS.md

## Workspace

- Optimize for fast reading and learning through complete, working Rust examples.
- Organize exercises under `src/concepts/basics/`, `src/concepts/concurrency/`, `src/algorithms/`, `src/problems/leetcode/`, `src/problems/hackerrank/`, or `src/interviews/`.
- Keep each example self-contained and independently testable with Cargo. Use descriptive `snake_case.rs` filenames and unit tests. Declare each new file in its parent `mod.rs`.

## Code conventions

- Use the latest stable Rust and declare dependencies and the edition in the root `Cargo.toml`.
- Prefer idiomatic, readable code, the standard library, and minimal abstractions.
- Provide complete reference solutions by default. Explain non-obvious behavior with concise comments.
- Include inline unit tests and time/space complexity for algorithm and coding problem solutions where relevant.

## Verification

- Format changed modules with `cargo fmt`.
- Run `cargo check --tests` and `cargo test`, or filter tests by module name when practicing an individual exercise.
