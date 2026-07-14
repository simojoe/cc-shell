#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    print!("$ ");
    io::stdout().flush().unwrap();

    loop {
        // Wait for user command
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();

        // Sanitize
        let cmd = buffer.trim_end();

        match cmd {
            _ => print!("{}: command not found", cmd),
        }
    }
}
