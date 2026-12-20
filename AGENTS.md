# AGENTS.md

## Workspace

- Optimize for fast reading and learning through complete, working Rust examples.
- Organize scripts under `concepts/basics/`, `concepts/concurrency/`, `algorithms/`, `problems/leetcode/`, `problems/hackerrank/`, or `interviews/`.
- Keep each example self-contained and independently runnable with `rust-script`. Use descriptive `snake_case.rs` filenames and a `main` function.

## Code conventions

- Use the latest stable Rust. Declare external dependencies and edition requirements inline when needed.
- Prefer idiomatic, readable code, the standard library, and minimal abstractions.
- Provide complete reference solutions by default. Explain non-obvious behavior with concise comments.
- Include inline unit tests and time/space complexity for algorithm and coding problem solutions where relevant.

## Verification

- Format changed scripts with `rustfmt` using the script's edition.
- Run each changed script with `rust-script <file.rs>` and its tests with `rust-script --test <file.rs>` when present.
