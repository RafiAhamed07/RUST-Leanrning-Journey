fn main(){

    let number = 6;

    if number % 2 == 0 {
        println!("number is even");
    } else {
        println!("number is odd");
    }

    let label = if number % 2 == 0 { "even" } else { "odd" };
    println!("number is {}", label);

}