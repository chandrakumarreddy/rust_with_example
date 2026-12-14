struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn square(size: u32) -> u32 {
        size * size
    }

    fn can_hold(&self, r2: &Rectangle) -> bool {
        self.width > r2.width && self.height > r2.height
    }
}

fn main() {
    let r1 = Rectangle {
        width: 10,
        height: 12,
    };
    let r2 = Rectangle {
        width: 10,
        height: 12,
    };

    println!("Rectangle r1 width {0},{1}", r1.width, r1.height);
    println!("Area of Rectangle is {0}", r1.area());
    println!("Area of Square is {0}", Rectangle::square(2));
    println!("Area of Square is {0}", r1.can_hold(&r2));
}
