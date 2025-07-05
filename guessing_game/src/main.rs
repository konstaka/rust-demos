use rand::Rng;
use std::{cmp::Ordering, io};

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(0..100);

    // println!("The secret number is: {secret_number}");

    loop {
        println!("Input your guess:");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Error: could not read line");

        println!("Your guess was: {guess}");

        let guess = match guess.trim().parse::<u32>() {
            Ok(n) => n,
            Err(e) => {
                print!("That's not a number! --> ");
                println!("{}", e);
                continue;
            }
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Bigger!"),
            Ordering::Equal => {
                println!("That's it! You win.");
                break;
            }
            Ordering::Greater => println!("Smaller!"),
        }
    }
}
