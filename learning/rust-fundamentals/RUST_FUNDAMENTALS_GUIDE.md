# Learning Guide: Rust Fundamentals

> Created: 2026-12-20  
> Guide version: 1  
> Target slug: rust-fundamentals

## Learning contract

| Field | Value |
| --- | --- |
| Desired outcome | Solve beginner competitive programming problems confidently in Rust. |
| Current level | Rust beginner with experience in multiple programming languages. |
| Success criteria | Independently write, run, debug, and test Rust solutions using fundamental language features, standard collections, and common problem-solving patterns. |
| Total active-learning budget | 4 hours |
| Constraints | Stable Rust, standard library, Cargo unit tests, single-threaded programs. |

## Priority and scope

### Must learn

- Essential Rust syntax and type system.
- Ownership, borrowing, and references.
- Structs, enums, and pattern matching.
- Arrays, vectors, strings, and slices.
- Iterators and closures.
- Sorting and binary search.
- Marker tables, frequency tables, maps, and sets.
- Competitive programming input and output.

### Supporting knowledge

- Integer overflow and index safety.
- Reading generic type notation and common trait requirements.
- Compiler error interpretation.
- Time and space complexity.
- Basic unit testing.

### Deliberately deferred

- Multithreading and asynchronous programming.
- Advanced lifetimes and custom trait implementations.
- Smart pointers and unsafe Rust.
- Advanced collections such as `BinaryHeap` and `BTreeMap`.
- Graph algorithms, dynamic programming, prefix sums, and other algorithmic techniques.
- Production error handling and advanced Cargo project organization.

## Roadmap

Each unit includes concept review, hands-on application, and mastery checking.

| ID | Unit | Observable outcome | Knowledge to learn | Practice and mastery evidence | Estimate |
| --- | --- | --- | --- | --- | ---: |
| LG-01 | Language fundamentals | Write a standalone Rust program. | `let`, `mut`, shadowing, type inference, `i32`, `i64`, `usize`, `bool`, numeric casts, functions, expressions, ranges, `if`, `for`, `while`. | Implement a numerical function using loops and conditions. Verify results with assertions, explain range boundaries, and select a suitable integer type for large results. | 25 min |
| LG-02 | Ownership and borrowing | Pass data between functions safely. | Move semantics, `Copy`, `Clone`, scope, shared references, mutable references, borrowing rules, dereferencing. | Run the repository's ownership and borrowing examples. Predict which snippets compile, repair ownership errors, and write functions that consume, read, and modify values. | 40 min |
| LG-03 | Data modeling and matching | Represent structured data and handle alternative outcomes. | Tuples, destructuring, `struct`, basic `impl` methods, `enum`, `match`, `if let`, `Option`, `Result`, `unwrap`. | Model a score record with a struct and method, classify it with an enum, and handle successful parsing, failed parsing, present values, and missing values. | 25 min |
| LG-04 | Arrays, vectors, and strings | Store and manipulate common input data safely. | `[T; N]`, `Vec<T>`, `&[T]`, `&mut [T]`, `vec!`, `push`, `pop`, indexing, `get`, slicing, `String`, `&str`, UTF-8, `bytes()`, `chars()`. | Create and modify arrays and vectors, pass subranges to functions, handle missing indexes, and process an ASCII string. Explain byte length versus character count. | 35 min |
| LG-05 | Iterators and closures | Transform collections using idiomatic Rust. | `iter()`, `iter_mut()`, `into_iter()`, closures, `enumerate`, `map`, `filter`, `sum`, `collect`, laziness. | Filter and transform numbers, collect results, calculate their sum, and update values in place. Explain when each iteration method borrows or consumes a vector. | 30 min |
| LG-06 | Sorting and searching | Arrange and query comparable values. | `sort`, `sort_unstable`, `sort_unstable_by_key`, tuple keys, `Reverse`, `dedup`, `binary_search`, `partition_point`, stable ordering. | Sort numbers and records in different orders, remove duplicates, locate existing and missing values, and find the first value meeting a threshold. Run the existing binary search tests. | 30 min |
| LG-07 | Marker and frequency tables | Choose and apply efficient lookup structures. | Boolean marker arrays, indexed frequency counters, `HashSet`, `HashMap`, `contains`, `insert`, `get`, `entry().or_insert()`, dense versus sparse keys. | Detect duplicates and count occurrences using both indexed tables and hash collections. Explain their time and memory costs and test empty, repeated, and boundary values. | 30 min |
| LG-08 | Contest I/O and application | Complete an end-to-end competitive programming solution. | `stdin`, `Read::read_to_string`, `split_whitespace`, `parse`, `println!`, buffered output with `BufWriter`, basic tests. | Read a list of integers from standard input, produce sorted distinct values and frequency counts, and verify output against sample and boundary cases. | 25 min |
| | | | | **Planned total** | **240 min** |

For each unit, allocate approximately 20% to concept review, 60% to coding, and 20% to retrieval and verification.

## Milestones

| Milestone | Units | Cumulative time | Evidence |
| --- | --- | ---: | --- |
| Language foundations | LG-01–03 | 90 min | Write functions and handle ownership and typed outcomes. |
| Collection fluency | LG-04–05 | 155 min | Manipulate and transform Rust collections. |
| Problem-solving patterns | LG-06–07 | 215 min | Apply sorting, searching, marking, and counting. |
| Contest readiness | LG-08 | 240 min | Complete and test a simple contest solution independently. |

## Compact reference

### Ownership

| Expression | Purpose |
| --- | --- |
| `value` | Pass an owned value |
| `&value` | Borrow for reading |
| `&mut value` | Borrow for modification |
| `value.clone()` | Create an owned copy where supported |

### Data structure selection

| Structure | Common use |
| --- | --- |
| `[T; N]` | Fixed-size array |
| `Vec<T>` | Growable array |
| `&[T]` | Borrowed sequence |
| `Vec<bool>` | Marker table |
| `Vec<usize>` | Indexed frequency table |
| `HashSet<T>` | Membership and duplicate detection |
| `HashMap<K, V>` | Frequency counting and key-value lookup |

### Competitive programming patterns

| Pattern | Rust approach | Complexity |
| --- | --- | --- |
| Sort | `sort_unstable()` | O(n log n) time |
| Deduplicate sorted values | `dedup()` | O(n) time |
| Binary search | `binary_search()` | O(log n) time |
| Lower bound | `partition_point(\|x\| *x < target)` | O(log n) time |
| Mark visited values | `vec![false; size]` | O(1) indexed access |
| Count bounded integers | `vec![0; size]` | O(n + size) time |
| Count arbitrary keys | `HashMap::entry()` | Expected O(n) total time |

### Workspace commands

```sh
cargo test concepts::basics::ownership
cargo test concepts::basics::borrowing
cargo test algorithms::binary_search
cargo test
```

## Sources

1. [The Rust Programming Language](https://doc.rust-lang.org/stable/book/) — official fundamentals and ownership model.
2. [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — runnable language examples.
3. [Rustlings](https://rustlings.rust-lang.org/) — practical learning exercises.
4. [Rust standard collections](https://doc.rust-lang.org/std/collections/index.html) — data structure selection and complexity.
5. [Rust slice documentation](https://doc.rust-lang.org/std/primitive.slice.html) — sorting and searching operations.
6. [Rust iterator documentation](https://doc.rust-lang.org/std/iter/index.html) — iteration and transformations.
7. [Rust string documentation](https://doc.rust-lang.org/std/primitive.str.html) — string operations and UTF-8 behavior.
8. [Rust I/O documentation](https://doc.rust-lang.org/std/io/index.html) — standard input and buffered output.
9. [Competitive Programmer's Handbook](https://cses.fi/book/book.pdf) — foundational competitive programming techniques.

## Research limits

- The four-hour budget prioritizes Rust language fluency and foundational contest techniques. More advanced algorithm practice requires further study.
