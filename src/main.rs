#[allow(unused_imports)]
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

        match cmd {
            "exit" => break,
            _ => println!("{}: command not found", cmd),
        }
    }
}
