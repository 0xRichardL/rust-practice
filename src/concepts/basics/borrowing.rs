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
