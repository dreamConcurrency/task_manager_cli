use std::io::{ self, Write};

pub fn read_user_input(prompt: &str) -> u8 {
    loop {
        print!("{}", prompt);
        let _ = io::stdout().flush();

        let mut user_input = String::new();
        if io::stdin().read_line(&mut user_input).is_err() {
            println!("Error reading input, please try again!");
            continue
        };

        match user_input.trim().parse::<u8>() {
            Ok(num) => return num,
            Err(_) => println!("Error! Invalid input!"),
        }
    }
} 

pub fn read_title_input(prompt: &str) -> String {
    loop {
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        let mut user_input = String::new();

        io::stdin().read_line(&mut user_input).expect("Invalid input");

        match user_input.trim().parse::<String>() {
            Ok(title) => return title,
            Err(_) => println!("Error! Invalid input!"),
        }
    }
}

pub fn read_description_input(prompt: &str) -> String {
    loop {
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        let mut user_input = String::new();

        io::stdin().read_line(&mut user_input).expect("Invalid input");

        match user_input.trim().parse::<String>() {
            Ok(description) => return description,
            Err(_) => println!("Error! Invalid input!"),
        }
    }
}
