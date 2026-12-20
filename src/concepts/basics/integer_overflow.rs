// Repair the integer overflow in this function.
fn product(a: i32, b: i32) -> i64 {
    a as i64 * b as i64
}

#[test]
fn multiplies_without_overflow() {
    assert_eq!(product(3, 4), 12);
    assert_eq!(product(50_000, 50_000), 2_500_000_000);
}
