pub enum Command {
    Echo(Vec<String>),
    Exit,
    Unknown(String),
    Type(String),
}

impl Command {
    pub fn parse(input: &str) -> Command {
        let mut inputs = input.trim_end().split_whitespace();
        let cmd = inputs.next().unwrap_or("");
        let args: Vec<String> = inputs.map(str::to_string).collect();

        match cmd {
            "echo" => Command::Echo(args),
            "exit" => Command::Exit,
            "type" => Command::Type(args.join(" ")),
            _ => Command::Unknown(input.trim_end().to_string()),
        }
    }
}
