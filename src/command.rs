pub enum Command {
    Exit,
    Unknown,
}

impl Command {
    pub fn parse(input: &str) -> Command {
        match input {
            "exit" => Command::Exit,
            _ => Command::Unknown,
        }
    }
}
