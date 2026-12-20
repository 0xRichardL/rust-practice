use std::thread;

#[test]
fn sums_values_in_worker_thread() {
    let values = vec![1, 2, 3];

    // Move ownership of the vector into the spawned thread.
    let worker = thread::spawn(move || values.into_iter().sum::<i32>());

    // Join waits for the thread to finish and returns its result.
    let total = worker.join().expect("worker thread panicked");
    assert_eq!(total, 6);
}
