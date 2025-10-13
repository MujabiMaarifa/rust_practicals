//write a program that calculates the area of a rectangle

#[derive(Debug)]

struct Rectangle(f32, f32);
struct Triangle(f32, f32);
impl Triangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.0 > other.0 && self.1 > other.1
    }
}

struct Circle {
    radius: f32,
    pie: f32,
}
impl Circle {
    fn area(&self) -> f32 {
        self.radius * self.pie
    }
}
impl Rectangle {
    fn can_hold(&self, sq: &Square) -> bool {
        self.0 > sq.0 && self.1 > sq.0
    }
}

struct Square(f32);
impl Square {
    fn square(&self) -> f32 {
        self.0 * self.0
    }
}
impl Square {
    fn can_hold_circle(&self, radii: &Circle) -> bool {
        self.0 > (radii.radius * 2.0)
    }
}
fn main() {
    let area1 = Rectangle(23.0, 20.0);
    let area2 = Triangle(5.0, 12.0);
    let area3 = Circle {
        radius: 14.0,
        pie: 3.142,
    };
    let area4 = Square(30.0);

    println!("The area of the rectangle is: {} units squared", rect_area(&area1));
    println!("The area of the triangle is: {} units squared", tri_area(&area2));
    println!("The dimensions of the rectangle are: {:#?}", &area1);
    println!("The area of the circle is: {} squared units", area3.area());
    println!("The area of the square is: {} squared units", area4.square());
    //check if the triangle can hold our rectangle -- expected output is false
    println!("Can the triangle hold the rectangle: {}", area2.can_hold(&area1));
    println!("Square can fit into the Rectangle: {}", area1.can_hold(&area4));
    println!("Circle can fit in the Square: {}", area4.can_hold_circle(&area3));
}

fn rect_area(rectangle: &Rectangle) ->f32 {
    rectangle.0 * rectangle.1
}

fn tri_area(triangle: &Triangle) -> f32 {
    (triangle.0 * triangle.1) / 2.0
}

