use std::{thread, time::Duration};

pub fn run() {
    println!("start poling and sleep!");

    loop {
        thread::sleep(Duration::from_millis(500));
    }
}
