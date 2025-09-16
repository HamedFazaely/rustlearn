use rand::Rng;
use std::io;
fn main() {
    let max_guesses: u32 = 7;
    let mut guess_count: u32 = 0;
    println!("guess the number");
    let mut secret_number = rand::thread_rng().gen_range(1..=100);
    loop {
        println!("please input your guess");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read input");
        println!("your guess is {guess}");
        let guessed_num: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("please enter a number");
                continue;
            }
        };
        guess_count += 1;
        if guessed_num == secret_number {
            println!("you won after {guess_count} guesses");
            if play_again() {
                guess_count = 0;
                secret_number = rand::thread_rng().gen_range(1..=100);
                continue;
            }

            break;
        } else if guessed_num < secret_number {
            println!("try higher numbers");
        } else {
            println!("try a lower number");
        }
        if guess_count >= max_guesses {
            println!("game over. secret number is {secret_number}");
            if play_again() {
                guess_count = 0;
                secret_number = rand::thread_rng().gen_range(1..=100);
                continue;
            }
            break;
        }
    }
}

fn play_again() -> bool {
    let mut x = String::new();
    println!("want to play again?(y/n)");
    io::stdin()
        .read_line(&mut x)
        .expect("error reading user input");
    let answer = x.trim().to_lowercase();
    if answer == "y" || answer == "yes" {
        return true;
    }
    false
}
