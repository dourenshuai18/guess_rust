#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn ishold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}
fn main() {
    let rec1 = Rectangle {
        width: 25,
        height: 1,
    };
    let rec2 = Rectangle {
        width: 2,
        height: 3,
    };
    let rec3 = Rectangle::square(32);
    println!("{}", rec1.area());
    println!("{}", rec1.ishold(&rec2));
    println!("{:#?}", rec1);
    println!("{:#?}", rec3);
}
