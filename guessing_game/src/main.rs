use std::{cmp::Ordering, io};

use rand::RngExt;

fn main() {
    println!("Guessing game");
    let secret_number: u32 = rand::rng().random_range(1..=100);
    loop {
        println!("Please enter the input");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("please enter the number");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Guess is Lower"),
            Ordering::Greater => println!("Guess is Higher"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
