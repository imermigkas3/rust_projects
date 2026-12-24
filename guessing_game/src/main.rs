use std::cmp::Ordering;
use std::io;
use rand::Rng;
fn main() {
    println!("Guess the number!");
    // "::" means "look inside this name." Whatever is on the left is a container (a crate, a module, or a type), and whatever is on the right is something defined in it.
    // the contrast is with ".", which goes after a value
    let secret_number = rand::thread_rng().gen_range(1..=100);
    loop {

        println!("Please input your guess.");
        let mut guess = String::new();
        // the stdin function returns an instance 
        // of std::io::Stdin, which is a type that represents
        // a handle to the standard input for your terminal
        io::stdin() 
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("You guessed: {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}