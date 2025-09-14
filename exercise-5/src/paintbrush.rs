use crate::command::Command;

#[derive(Debug)]
pub struct Position {
    pub(crate) w: i32,
    pub(crate) n: i32,
    pub(crate) e: i32,
    pub(crate) s: i32,
}

#[derive(Debug)]
pub struct Paintbrush {
    pub(crate) pen: i32,
    pub(crate) position: Position,
    pub(crate) is_down: bool,
}

impl Paintbrush {
    pub(crate) fn new() -> Self {
        Paintbrush {
            pen: 1,
            position: Position { w: 0, n: 0, e: 0, s: 0 },
            is_down: false,
        }
    }

    pub(crate) fn run(&mut self, commands: Vec<Box<dyn Command>>) {
        for cmd in commands {
            cmd.execute(self);
        }
    }
}
