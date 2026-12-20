# Language fundamentals

## Bindings and integer types

`let` introduces an immutable binding. `let mut` permits reassignment within its type. A second `let` with the same name introduces a new binding (shadowing), which may have a different type.

```rust
let mut count = 0;
count += 1;
let count = count as i64;
```

Rust determines types at compile time, often from context. An integer literal without a type defaults to `i32` when inference has no stronger constraint.

| Type | Typical use |
| --- | --- |
| `i32` | Signed values between −2³¹ and 2³¹ − 1 |
| `i64` | Signed values between −2⁶³ and 2⁶³ − 1 |
| `usize` | Unsigned lengths and indices, sized for the target architecture |
| `bool` | `true` or `false`, including control-flow conditions |

Choose an integer type that represents intermediate results as well as final answers. Widen operands before performing arithmetic. A later cast cannot recover data lost to overflow.

```rust
let n = 50_000_i32;
let n = i64::from(n);
let square = n * n;
assert_eq!(square, 2_500_000_000);
```

An `as` cast can truncate a narrowing integer conversion or reinterpret a signed value when converting to an unsigned integer. For example, `(-1_i32) as usize` produces `usize::MAX`. Overflowing arithmetic is checked by default in debug builds and wraps by default in release builds.

## Functions and expressions

Function parameter types and non-unit return types are declared explicitly. A final expression supplies a value when it has no trailing semicolon. An explicit `return` can exit early.

```rust
fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}
```

Conditions must be `bool`. If an `if` expression produces a value, its branches must have compatible types.

## Loops and ranges

```rust
for i in 0..3 {
    println!("{i}"); // 0, 1, 2
}

let mut remaining = 3;
while remaining > 0 {
    remaining -= 1;
}
```

`start..end` excludes the end, while `start..=end` includes it. Integer ranges with the start greater than the end are empty. A `while` loop evaluates its condition before each iteration. Loop counters updated manually must make progress toward termination.

| Construct | Typical use |
| --- | --- |
| `for` | Visit a range or iterable sequence |
| `while` | Repeat until a condition changes |

Use `assert_eq!(actual, expected)` to verify a result. For numeric functions, check zero or empty input, a representative value, and a value near the supported upper bound.

## References

- [Variables and mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [Data types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [Control flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
