use crate::get_executable_path;

pub enum Command {
    Echo(Vec<String>),
    Exit,
    ExternalProgram(String, Vec<String>),
    Unknown(String),
    Type(String),
}

impl Command {
    pub fn parse(input: &str, env_paths: &Vec<std::path::PathBuf>) -> Command {
        let mut inputs = input.trim_end().split_whitespace();
        let cmd = inputs.next().unwrap_or("");
        let args: Vec<String> = inputs.map(str::to_string).collect();

        match cmd {
            "echo" => Command::Echo(args),
            "exit" => Command::Exit,
            "type" => Command::Type(args.join(" ")),
            _ if get_executable_path(cmd, env_paths).is_some() => {
                Command::ExternalProgram(cmd.to_string(), args)
            }
            _ => Command::Unknown(input.trim_end().to_string()),
        }
    }
}
