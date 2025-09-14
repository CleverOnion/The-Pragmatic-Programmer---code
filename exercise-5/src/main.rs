use crate::command::{Command, East, North, Pen, PenDown, PenUp, South, West};
use crate::paintbrush::Paintbrush;

mod paintbrush;
mod command;

fn main() {
    let mut brush = Paintbrush::new();

    let program: Vec<Box<dyn Command>> = vec![
        Box::new(Pen(2)),
        Box::new(PenDown),
        Box::new(West(2)),
        Box::new(North(1)),
        Box::new(East(2)),
        Box::new(South(1)),
        Box::new(PenUp),
    ];

    brush.run(program);

    println!("{:?}", brush);
}
