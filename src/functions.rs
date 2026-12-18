fn main() {
    greet("Rafi");
    greet("Ahamed");
    greet("Fida");

    println!("sum = {}", add(5, 10));
} 

fn greet(name: &str) {
    println!("Hello, {}!", name);
}


fn add(a: i32, b : i32) -> i32{
    return a+b;
}