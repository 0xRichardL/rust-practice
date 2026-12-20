# Learning Progress: Rust Fundamentals

> Guide: [RUST_FUNDAMENTALS_GUIDE.md](./RUST_FUNDAMENTALS_GUIDE.md)
> Last updated: 2026-12-20 16:48 +07

## Status

| Field | Value |
| --- | --- |
| Overall status | in progress |
| Accumulated reported active time | 0 minutes |
| Current unit | LG-02 — Ownership and borrowing |
| Next action | For `let mut n = 10; let r = &n; println!("{r}"); let m = &mut n; *m += 1;`, explain whether it compiles and what value is printed, then continue the consume/read/modify exercise. |

## Unit checklist

Use only `not started`, `in progress`, `completed`, `blocked`, `deferred`, or `skipped`. Use `skipped` for a learner-confirmed omission and `deferred` for a planned return. Check a box only for `completed`.

- [x] LG-01 — Language fundamentals — `completed`
- [ ] LG-02 — Ownership and borrowing — `in progress`
- [ ] LG-03 — Data modeling and matching — `not started`
- [ ] LG-04 — Arrays, vectors, and strings — `not started`
- [ ] LG-05 — Iterators and closures — `not started`
- [ ] LG-06 — Sorting and searching — `not started`
- [ ] LG-07 — Marker and frequency tables — `not started`
- [ ] LG-08 — Contest I/O and application — `not started`

## Current checkpoint

### Most recent session

- Session 1, 2026-12-20 14:29–16:31 +07, with 120 minutes planned.
- The planned window elapsed. LG-01 is complete and LG-02 is in progress. Actual active learning time was not reported; the elapsed wall time includes the repository refactor.
- Follow-up before committing: explained the memory-safety motivation for exclusive borrowing using a vector that may reallocate on `push`, and added a commented example and passing test to `borrowing.rs` at the learner's request.

### Last demonstrated evidence

- LG-01: repaired intermediate integer overflow by casting both `i32` operands to `i64` before multiplication. Both assertions in `integer_overflow.rs` passed with rust-script and were reverified with `cargo test integer_overflow` after the refactor.
- LG-01: corrected `sum_even_numbers` to use an inclusive `for` range, an even-number condition, and an explicitly typed `i64` accumulator with each addend widened before addition. All six assertions passed with `cargo test sum_even_numbers`.
- LG-01: explained that the expected large-test sum of about 2.5 billion exceeds the approximately 2.1-billion maximum of `i32`, justifying the `i64` accumulator.
- LG-01: explained that the initial value 1 exceeds the end 0, so `1..=0` yields zero iterations. All mastery evidence satisfied.
- LG-02: correctly explained that moving the owned string from `a` to `b` makes subsequent use of `a` invalid.
- LG-02: repaired the move error using `a.clone()` and added a passing test to `ownership.rs`. The existing ownership and borrowing tests and the new test passed with `cargo test concepts::basics`.
- LG-02: identified that the function signature declares how its inputs are used and the caller supplies the corresponding owned value or reference. Clarified that the parameter type governs the permitted access.
- LG-02: wrote `increment(&mut i32)` using dereferencing and a corrected overlapping-borrow example. At the learner's request, the two overlapping-borrow notes/tests were commented and placed in `borrowing.rs`, and an assertion for the corrected output was added. All eight basics tests passed.

### Recent misconceptions or fragile knowledge

- LG-02: expected overlapping shared and mutable borrows to compile. Explained that the shared borrow persists through its last use, and a mutable borrow requires exclusive access during that span. The learner reproduced the fixed arrangement; the alternate last-use diagnostic remains unanswered.

### Incomplete knowledge or work

- LG-02: ownership, move, copy, and clone diagnosis and repair demonstrated. Explained the overlapping-borrow error and showed how creating the shared reference after the final mutable use allows the program to print 11. Awaiting the last-use lifetime diagnostic before the consume/read/modify function exercise.

### Open questions

- None.

### Retrieval prompts

- None yet.

### Exact re-entry prompt

> For `let mut n = 10; let r = &n; println!("{r}"); let m = &mut n; *m += 1;`, explain whether it compiles and what value is printed, then continue the consume/read/modify exercise.

## Adaptations

- 2026-12-20: Moved the LG-01 overflow exercise into an editable Rust script at the learner's request.
- 2026-12-20: Use descriptive topic or problem names for practice scripts so they can serve as the learner's future reference. Renamed the current exercise to `integer_overflow.rs`.
- 2026-12-20: The learner refactored the repository into a Cargo library. Exercises now live in `src/`, use inline unit tests, and are registered in their parent `mod.rs`. Future exercises follow the updated AGENTS.md and use filtered `cargo test` commands.

## Session log

### Session 1 — 2026-12-20

- Planned time: 120 minutes.
- Actual active time: not reported. Elapsed wall time includes time spent refactoring the repository.
- Units worked: LG-01 (completed), LG-02 (in progress).
- Learner evidence: repaired integer overflow and implemented an inclusive even-number sum with an `i64` accumulator; passed six summation assertions; explained range and type choices. Diagnosed a moved `String`, repaired it with `clone`, and wrote an increment function using a mutable reference and a corrected overlapping-borrow example. All eight basics tests passed after the Cargo refactor and relocation of the two borrowing examples.
- Misconceptions or uncertainty: range bounds and arithmetic width resolved. Overlapping borrows require another diagnostic to confirm understanding of last-use lifetimes.
- Unresolved work: last-use diagnostic and functions that consume, read, and modify values for LG-02. Then verify full mastery before LG-03.
- Research notes: [Rust Book common programming concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html), [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html), [Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html), and [Clone](https://doc.rust-lang.org/std/clone/trait.Clone.html).
- Follow-up: added `vector_borrow_prevents_invalidation` as a reference example explaining why a vector's element cannot remain borrowed across a potentially reallocating mutation.
- Next prompt: For `let mut n = 10; let r = &n; println!("{r}"); let m = &mut n; *m += 1;`, explain whether it compiles and what value is printed, then continue the consume/read/modify exercise.
