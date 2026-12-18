const MAX_POINTS: u32 = 100_000; // always immutable - type is required

fn main() {
    let mut a = 20; // mut makes the variable changable, otherwise immutable.
    println!("The value of a is: {}", a); // {} are the placeholders
    a = 6;
    println!("The value of a is: {}", a);


    // Shadowing
    let y = 5;
    println!("y is {}", y);

    let y = y*2;
    println!("y is {}", y);
}
