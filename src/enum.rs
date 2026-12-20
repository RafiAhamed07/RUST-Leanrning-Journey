#[derive(Debug)]

enum TrafficLight { // an enum is a type that can be one of several variants
    Red,
    Yellow,
    Green,
}

enum Shape{
    Circle(f64), // tuple variant with radius
    Rectangle(f64, f64), // tuple variant with width and height
    Square(f64), // tuple variant with side length
    triangle(f64, f64, f64), // tuple variant with three sides
}

fn main(){
    let light = TrafficLight::Red;

    let c = Shape::Circle(2.0);
    let r = Shape::Rectangle(2.0, 3.0);
    let s = Shape::Square(2.0);
    let t = Shape::triangle(3.0, 4.0, 5.0);

    println!("Area of circle: {}", area(&c));
    println!("Area of rectangle: {}", area(&r));
    println!("Area of square: {}", area(&s));

    match light {
        TrafficLight::Red => println!("Stop!"),
        TrafficLight::Yellow => println!("Caution!"),
        TrafficLight::Green => println!("Go!"),
    }
}



fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => 3.14* radius * radius,
        Shape::Rectangle(width, height) => width * height,
        Shape::Square(side) => side * side,
        _ => 0.0, // default case for triangle or any other shape
    }
}