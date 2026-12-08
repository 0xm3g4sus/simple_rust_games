use std::io::{self, Write};
use rand;

fn num_guessing_game() {

	let mut user_guess = String::new();

	let random_num = rand::random_range(0..=100);

	let mut attempts: u32 = 0;

	loop {
		print!("Guess a number 0-100: ");
		io::stdout().flush().unwrap();
		user_guess.clear();
		io::stdin()
			.read_line(&mut user_guess)
			.expect("Read failed!");

		let parsed_user_guess: i32 = match user_guess.trim().parse() {
			Ok(val) => val,
			Err(e) => {
				println!("ERROR: {e}");
				continue;
			}
		};
		attempts += 1;
		if parsed_user_guess == random_num {
			println!("OK");
			println!("The number was: {random_num}");
			println!("Total attempts: {attempts}.");
			break;
		} else {
			if parsed_user_guess > random_num {
				println!("Too big!");
			}
			else {
				println!("Too small!");
			}
		}
	}
}

fn main() {
	num_guessing_game();
}
