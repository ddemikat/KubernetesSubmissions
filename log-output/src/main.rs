use rand::{distr::Alphanumeric, RngExt};
use std::thread;
use std::time::Duration;
use chrono::prelude::Local;

fn main() {
    let random_string = generate_string();

    loop {
        let time = Local::now();
        println!("{time}: {random_string}");
        thread::sleep(Duration::from_secs(5));
    }
}

fn generate_string() -> String {
    const STRING_LEN: usize = 20;
    let mut rng = rand::rng();

    (0..STRING_LEN)
        .map(|_| rng.sample(Alphanumeric) as char)
        .collect()
}
