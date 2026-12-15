use chrono::Local;
use std::thread;
use std::time::Duration;

fn main() {
    loop {
        print!("\x1B[2J\x1B[1;1H");
        let now = Local::now();
        println!("{}", now.format("%Y-%m-%d %H:%M:%S"));
        thread::sleep(Duration::from_secs(1));
    }
}