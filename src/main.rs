use rand::Rng;
use std::io;

const MAX_GUESS: u32 = 7;

fn main() {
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
        guess_count += 1;
        if guess_count >= MAX_GUESS {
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
    loop {
        println!("want to play again?(y/n)");
        let mut x = String::new();
        match io::stdin().read_line(&mut x) {
            Ok(0) => return false,
            Ok(_) => match x.trim().to_lowercase().as_str() {
                "y" | "yes" => return true,
                "n" | "no" => return false,
                _ => {
                    println!("please answer with yes or no");
                    continue;
                }
            },
            Err(_) => {
                println!("erorr reading input");
                return false;
            }
        }
    }
}
