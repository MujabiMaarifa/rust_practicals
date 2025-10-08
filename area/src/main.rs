//write a program that calculates the area of a rectangle

#[derive(Debug)]

struct Rectangle(u32, u32);
struct Triangle(u32, u32);

fn main() {
    let area1 = Rectangle(23, 20);
    let area2 = Triangle(5, 12);
    

    println!("The area of the rectangle is: {} units squared", rect_area(&area1));
    println!("The area of the triangle is: {} units squared", tri_area(&area2));
    println!("The dimensions of the rectangle are: {:#?}", &area1);
}

fn rect_area(rectangle: &Rectangle) -> u32 {
    rectangle.0 * rectangle.1
}

fn tri_area(triangle: &Triangle) -> u32 {
    (triangle.0 * triangle.1) / 2
}
