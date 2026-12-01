// io comes from std (the standard library)
use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    // String::new 
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed {guess}");
}
