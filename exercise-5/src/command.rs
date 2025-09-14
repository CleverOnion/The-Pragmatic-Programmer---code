use crate::paintbrush::Paintbrush;

pub trait Command {
    fn execute(&self, brush: &mut Paintbrush);
}
pub struct Pen(pub i32);
impl Command for Pen {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.pen = self.0;
        println!("pen: {}", brush.pen);
    }
}

pub struct PenUp;
impl Command for PenUp {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.is_down = false; // 注意 pen up 是抬笔，应该 false
        println!("is_down: {}", brush.is_down);
    }
}

pub struct PenDown;
impl Command for PenDown {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.is_down = true; // 落笔
        println!("is_down: {}", brush.is_down);
    }
}

pub struct West(pub i32);
impl Command for West {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.position.w += self.0;
        println!("west: {}", self.0);
    }
}

pub struct North(pub i32);
impl Command for North {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.position.n += self.0;
        println!("north: {}", self.0);
    }
}

pub struct East(pub i32);
impl Command for East {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.position.e += self.0;
        println!("east: {}", self.0);
    }
}

pub struct South(pub i32);
impl Command for South {
    fn execute(&self, brush: &mut Paintbrush) {
        brush.position.s += self.0;
        println!("south: {}", self.0);
    }
}
