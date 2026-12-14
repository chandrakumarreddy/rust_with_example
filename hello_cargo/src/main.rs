use std::{cmp::Ordering, io};

use rand::RngExt;

fn main() {
    println!("Guessing game");
    let secret_number = rand::rng().random_range(1..=100);
    loop {
        println!("Guess the number > :");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Please enter the number");
        let guess: u32 = match guess.trim().parse() {
            Ok(val) => val,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => {
                println!("Lower")
            }
            Ordering::Greater => {
                println!("Greater")
            }
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
