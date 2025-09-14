use std::str::FromStr;

/// 定义所有命令
#[derive(Debug)]
enum Command {
    PenSelect(u32), // P n
    PenDown,        // D
    PenUp,          // U
    MoveNorth(u32), // N n
    MoveSouth(u32), // S n
    MoveEast(u32),  // E n
    MoveWest(u32),  // W n
}

/// 解析错误
#[derive(Debug)]
enum ParseError {
    InvalidCommand,
    InvalidNumber,
}

impl FromStr for Command {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split_whitespace();
        let cmd = parts.next().ok_or(ParseError::InvalidCommand)?;
        let num = parts.next().map(|n| n.parse::<u32>().map_err(|_| ParseError::InvalidNumber));

        match cmd {
            "P" => Ok(Command::PenSelect(num.ok_or(ParseError::InvalidNumber)??)),
            "D" => Ok(Command::PenDown),
            "U" => Ok(Command::PenUp),
            "N" => Ok(Command::MoveNorth(num.ok_or(ParseError::InvalidNumber)??)),
            "S" => Ok(Command::MoveSouth(num.ok_or(ParseError::InvalidNumber)??)),
            "E" => Ok(Command::MoveEast(num.ok_or(ParseError::InvalidNumber)??)),
            "W" => Ok(Command::MoveWest(num.ok_or(ParseError::InvalidNumber)??)),
            _ => Err(ParseError::InvalidCommand),
        }
    }
}

/// 解析多行命令
fn parse_program(input: &str) -> Result<Vec<Command>, ParseError> {
    input
        .lines()
        .map(|line| {
            let line = line.split('#').next().unwrap().trim(); // 去掉注释
            if line.is_empty() {
                return Ok(None);
            }
            Command::from_str(line).map(Some)
        })
        .filter_map(|r| match r {
            Ok(Some(cmd)) => Some(Ok(cmd)),
            Ok(None) => None,
            Err(e) => Some(Err(e)),
        })
        .collect()
}

fn main() {
    let program = r#"
    P 2  # select pen 2
    D    # pen down
    W 2  # draw west 2cm
    N 1  # then north 1
    E 2  # then east 2
    S 1  # then back south
    U    # pen up
    "#;

    match parse_program(program) {
        Ok(commands) => {
            for cmd in commands {
                println!("{:?}", cmd);
            }
        }
        Err(e) => eprintln!("Parse error: {:?}", e),
    }
}
