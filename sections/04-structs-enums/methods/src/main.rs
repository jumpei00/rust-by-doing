#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn square(size: u32) -> Self {
        Self::new(size, size)
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn widen(&mut self, amount: u32) {
        self.width += amount;
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn into_dimensions(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

fn main() {
    let mut rect = Rectangle::new(30, 50);
    println!("area: {}", rect.area());

    rect.widen(10);
    println!("widen: {:?}, area: {}", rect, rect.area());

    let square = Rectangle::square(20);
    println!("square: {}", rect.can_hold(&square));

    let dims = rect.into_dimensions();
    println!("dims = {:?}", dims);
}
