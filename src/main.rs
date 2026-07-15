mod command;

use command::Command;

use std::env;
use std::io::{self, Write};

const SHELL_COMMANDS: &[&str] = &["echo", "exit", "type"];

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user command
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();

        println!("{:?}", env::var("PATH"));

        match Command::parse(&buffer) {
            Command::Echo(arg) => println!("{}", arg.join(" ")),
            Command::Exit => break,
            Command::Unknown(input) => {
                println!("{}: command not found", input)
            }
            Command::Type(input) => {
                if SHELL_COMMANDS.contains(&input.as_str()) {
                    println!("{} is a shell builtin", input)
                } else {
                    println!("{}: not found", input)
                }
            }
        }
    }
}
