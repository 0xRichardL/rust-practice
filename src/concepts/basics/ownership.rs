#[test]
fn moves_copies_and_clones_values() {
    let original = String::from("hello");
    let new_owner = original;
    assert_eq!(new_owner, "hello");

    // Integers implement Copy, so both bindings remain usable.
    let first = 42;
    let second = first;
    assert_eq!(first, 42);
    assert_eq!(second, 42);

    // Cloning a String makes a separate owned value.
    let cloned = new_owner.clone();
    assert_eq!(new_owner, cloned);
}

#[test]
fn icorrect_ownership_usage() {
    let a = String::from("hello");
    // Uncomment below to fail the compile.
    // let b = a;
    // println!("{a} {b}");

    let b = a.clone();
    println!("{a} {b}");
}
