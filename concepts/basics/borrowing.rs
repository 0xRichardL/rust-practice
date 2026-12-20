fn length(text: &str) -> usize {
    text.len()
}

fn add_exclamation(text: &mut String) {
    text.push('!');
}

fn main() {
    let mut message = String::from("hello");

    // A shared reference allows reading without taking ownership.
    println!("Length: {}", length(&message));

    // A mutable reference allows modifying the borrowed value.
    add_exclamation(&mut message);
    println!("Message: {message}");
}
