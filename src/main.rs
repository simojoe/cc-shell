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

        // Sanitize
        let cmd = buffer.trim_end();

        match Command::parse(cmd) {
            Command::Exit => break,
            Command::Unknown => println!("{}: command not found", cmd),
        }
    }
}
