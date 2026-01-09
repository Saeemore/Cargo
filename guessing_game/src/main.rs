use rand::Rng;
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("Guessing number");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    // println!("Generated secret number {secret_number}");
    loop {
        println!("Please guess the number!");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess: u32 = guess.trim().parse().expect("Failed to parse");
        match guess.cmp(&secret_number) {
            Ordering::Equal => println!("You win!"),
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
        }
    }
}
