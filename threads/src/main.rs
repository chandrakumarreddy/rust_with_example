use std::{thread, time::Duration};

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("current value {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });

    let second_handle = thread::spawn(|| {
        thread::sleep(Duration::from_millis(100));
        println!("main: doing other work");
    });
    handle.join().unwrap();
    second_handle.join().unwrap();
    println!("Done");
}
