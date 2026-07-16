mod command;

use command::Command;

use is_executable::IsExecutable;
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

const SHELL_COMMANDS: &[&str] = &["echo", "exit", "type"];

fn main() {
    // PATH
    let mut env_paths: Vec<PathBuf> = Vec::new();
    if let Some(paths) = env::var_os("PATH") {
        env_paths = env::split_paths(&paths).collect();
    }

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user command
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();

        match Command::parse(&buffer, &env_paths) {
            Command::Echo(arg) => println!("{}", arg.join(" ")),
            Command::Exit => break,
            Command::ExternalProgram(cmd, args) => {
                let output = std::process::Command::new(&cmd).args(&args).output();
                match output {
                    Ok(output) => {
                        io::stdout().write_all(&output.stdout).unwrap();
                        io::stderr().write_all(&output.stderr).unwrap();
                    }
                    Err(_err) => panic!(),
                };
            }
            Command::Unknown(input) => {
                println!("{}: command not found", input)
            }
            Command::Type(input) => {
                if SHELL_COMMANDS.contains(&input.as_str()) {
                    println!("{} is a shell builtin", input)
                } else {
                    if let Some(cmd_path) = get_executable_path(&input, &env_paths) {
                        println!("{} is {}", input, cmd_path.display())
                    } else {
                        println!("{}: not found", input)
                    }
                }
            }
        }
    }
}

fn get_executable_path(cmd: &str, env_paths: &Vec<PathBuf>) -> Option<PathBuf> {
    for path in env_paths {
        let file = path.join(cmd);
        if file.is_file() && file.is_executable() {
            return Some(file);
        }
    }
    None
}
