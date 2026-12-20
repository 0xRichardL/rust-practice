fn main() {
    let original = String::from("hello");
    let new_owner = original;
    println!("Moved value: {new_owner}");

    // Integers implement Copy, so both bindings remain usable.
    let first = 42;
    let second = first;
    println!("Copied values: {first}, {second}");

    // Cloning a String makes a separate owned value.
    let cloned = new_owner.clone();
    println!("Cloned values: {new_owner}, {cloned}");
}
