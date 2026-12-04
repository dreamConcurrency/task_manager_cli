use std::io::{self, Write};

pub fn read_user_input(prompt: &str) -> u8 {
    loop {
        print!("{}", prompt);
        let _ = io::stdout().flush();

        let mut user_input = String::new();
        if io::stdin().read_line(&mut user_input).is_err() {
            println!("Error reading input, please try again!");
            continue;
        };

        match user_input.trim().parse::<u8>() {
            Ok(num) => return num,
            Err(_) => println!("Error! Invalid input!"),
        }
    }
}

pub fn read_string_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut user_input = String::new();

    io::stdin()
        .read_line(&mut user_input)
        .expect("Invalid input");

    user_input.trim().to_string()
}
