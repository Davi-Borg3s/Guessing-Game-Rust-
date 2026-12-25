use rand::Rng;
use std::io;
use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");

    let secret_number: u32 = rand::rng().random_range(1..=100);

    println!("The random number is: {}", secret_number);

    println!("Enter your guess:");

    let mut guess: String = String::new();

    io::stdin()
    .read_line(&mut guess)
    .expect("Failed to read input");

    let guess: u32 = guess.trim().parse().expect("Please enter a number!");

    println!("You said: {}", guess);

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Very low!"),
        Ordering::Greater => println!("Very loud!"),
        Ordering::Equal => println!("You got it right!"),
    }
}
