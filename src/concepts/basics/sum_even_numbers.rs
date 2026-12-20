// Sum all even integers from 1 through n, inclusive (0 <= n <= 100_000).
fn sum_even_numbers(n: i32) -> i64 {
    let mut x: i64 = 0;
    for i in 1..=n {
        if i % 2 == 0 {
            x += i as i64
        }
    }
    x
}

#[test]
fn sums_even_numbers() {
    assert_eq!(sum_even_numbers(0), 0);
    assert_eq!(sum_even_numbers(1), 0);
    assert_eq!(sum_even_numbers(2), 2);
    assert_eq!(sum_even_numbers(5), 6);
    assert_eq!(sum_even_numbers(6), 12);
    assert_eq!(sum_even_numbers(100_000), 2_500_050_000);
}
