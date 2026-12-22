use core::num;
use std::{cmp::Ordering, io};
use rand::prelude::*;

fn main() {
    let secret_num = rand::rng().random_range(1..=100);
    
    println!("Guess the number!");
    loop{
        println!("Please input your guess:");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess : u32 = match guess.trim().parse(){
            Ok(number) => number,
            Err(_) => continue,
        };

        match guess.cmp(&secret_num) {
            Ordering::Less => println!("Too small!"),
            Ordering::Equal => {
                println!("You guessed it!");
                break;
            },
            Ordering::Greater => println!("Too BIG!")
        }
    }
}


