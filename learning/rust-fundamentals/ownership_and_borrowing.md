# Ownership and borrowing

## Ownership and moves

An owned value has a responsible owner. When its owner leaves scope, Rust drops the value and releases resources as appropriate. Assigning or passing an owned non-`Copy` value transfers ownership and makes the previous binding unavailable.

```rust
let first = String::from("hello");
let second = first;
println!("{second}"); // first has been moved
```

A `String` manages a heap buffer. Moving it transfers the buffer's ownership. It normally requires moving only the string's pointer, length, and capacity. Cloning a `String` copies the contents into a separate owned string and takes O(n) time and additional space for n bytes.

```rust
let a = 42;
let b = a;
assert_eq!(a, b); // Integers implement Copy.

let original = String::from("hello");
let duplicate = original.clone();
assert_eq!(original, duplicate);
```

`Copy` permits implicit duplication, while `Clone` requests explicit duplication with behavior depending on the type. The compiler can optimize physical moves or copies without changing their observable ownership semantics.

## Function parameter selection

| Parameter | Caller passes | Use |
| --- | --- | --- |
| `String` | `text` | Transfer ownership to the function |
| `&str` | `&text` | Read borrowed string contents |
| `&mut String` | `&mut text` | Modify a borrowed string |

```rust
fn consume(text: String) -> usize {
    text.len()
}

fn read(text: &str) -> usize {
    text.len()
}

fn append(text: &mut String) {
    text.push('!');
}
```

`&T` is a shared reference and `&mut T` is an exclusive mutable reference. Reference values do not own the underlying object. A borrow must remain valid for every use of the reference.

## Borrowing rules and dereferencing

Multiple shared borrows may coexist. A mutable borrow must have exclusive access to the relevant value while it is active. Rust can end a borrow after its final use, even when the reference binding remains in scope.

```rust
let mut n = 10;
let r = &mut n;
*r += 1;
assert_eq!(n, 11);
```

`*r` dereferences the reference, allowing access to its target. Method calls often perform dereferencing automatically. While an active shared borrow is used, mutating the borrowed value is prohibited. Returning a reference to a local value is prohibited because the value would be dropped upon return.

An overlapping borrow example would fail if a shared reference is created before an exclusive borrow and then read after it. Creating the shared reference after the mutable reference's final use works:

```rust
let mut n = 10;
let m = &mut n;
*m += 1;
let r = &n;
assert_eq!(*r, 11);
```

Common compiler diagnostics include use of a moved value, attempting overlapping mutable and shared borrows, and borrowing a value as mutable when its binding is immutable.

## Repository examples

```sh
cargo test ownership
cargo test borrowing
```

## References

- [Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [References and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html)
- [Clone](https://doc.rust-lang.org/std/clone/trait.Clone.html)
