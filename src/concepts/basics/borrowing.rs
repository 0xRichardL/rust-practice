fn length(text: &str) -> usize {
    text.len()
}

fn add_exclamation(text: &mut String) {
    text.push('!');
}

#[test]
fn borrows_and_modifies_a_string() {
    let mut message = String::from("hello");

    // A shared reference allows reading without taking ownership.
    assert_eq!(length(&message), 5);

    // A mutable reference allows modifying the borrowed value.
    add_exclamation(&mut message);
    assert_eq!(message, "hello!");
}

fn increment(n: &mut i32) {
    *n += 1;
}

#[test]
fn borrows_and_modifies_a_number() {
    let mut number = 10;
    increment(&mut number);
    assert_eq!(number, 11)
}

#[test]
fn overlapping_borrow_error() {
    // Uncomment this example to reproduce E0502: overlapping shared and mutable borrows.
    // let mut n = 10;
    // let r = &n;     // Shared borrow begins.
    // let m = &mut n; // Error: a mutable borrow requires exclusive access.
    // *m += 1;
    // println!("{r}"); // Last use of r; the shared borrow is active until here.
}

#[test]
fn overlapping_borrow_fix() {
    let mut n = 10;

    // Grant exclusive mutable access to n.
    let m = &mut n;

    // Dereference m to modify n. The mutable borrow ends after this last use.
    *m += 1;

    // The mutable borrow has ended, so a shared borrow is now permitted.
    let r = &n;
    assert_eq!(*r, 11);
    println!("{r}");
}

#[test]
fn vector_borrow_prevents_invalidation() {
    let mut numbers = vec![1, 2, 3];

    // Uncomment this example to reproduce the overlapping-borrow error.
    // let first = &numbers[0];
    // numbers.push(4); // May reallocate the buffer, invalidating first.
    // println!("{first}"); // Keeps the original shared borrow active.

    // Finish using the shared reference before mutating the vector.
    let first = &numbers[0];
    assert_eq!(*first, 1);

    // The shared borrow has ended, so push can borrow the vector mutably.
    numbers.push(4);

    // A new reference can point to the element after any reallocation.
    let first = &numbers[0];
    assert_eq!(*first, 1);
    assert_eq!(numbers, vec![1, 2, 3, 4]);
}
