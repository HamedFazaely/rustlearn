use rand::Rng;
use std::cmp::Ordering;
use std::io;

const MAX_GUESS: u32 = 7;

fn main() {
    let mut guess_count: u32 = 0;
    println!("guess the number");
    let mut secret_number = rand::thread_rng().gen_range(1..=100);
    loop {
        println!("please input your guess");
        let mut guess = String::new();
        match io::stdin().read_line(&mut guess) {
            Ok(0) => {
                println!("good bye");
                break;
            }
            Ok(_) => {}
            Err(_) => {
                println!("error reading input");
                break;
            }
        }
        let guessed_num: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("please enter a number");
                continue;
            }
        };

        println!("your guess is {guessed_num}");
        if !(1..=100).contains(&guessed_num) {
            println!("please enter a number in range [1..100]");
            continue;
        }
        guess_count += 1;
        println!("your guess count is {guess_count} and max guess count is {MAX_GUESS}");
        match guessed_num.cmp(&secret_number) {
            Ordering::Less => {
                println!("too low!");
            }
            Ordering::Greater => {
                println!("too high!");
            }
            Ordering::Equal => {
                println!("you won after {guess_count} guesses");
                if play_again() {
                    println!("guess a number in range 1..100");
                    secret_number = rand::thread_rng().gen_range(1..=100);
                    guess_count = 0;
                    continue;
                } else {
                    println!("thank you for playing");
                    break;
                }
            }
        }

        if guess_count >= MAX_GUESS {
            println!("game over. secret number is {secret_number}");
            if play_again() {
                guess_count = 0;
                secret_number = rand::thread_rng().gen_range(1..=100);
                continue;
            }
            println!("thank you for playing");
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
