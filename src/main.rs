mod command;

use command::Command;

use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user command
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();

        match Command::parse(&buffer) {
            Command::Echo(arg) => println!("{}", arg.join(" ")),
            Command::Exit => break,
            Command::Unknown(input) => {
                println!("{}: command not found", input)
            }
        }
    }
}
