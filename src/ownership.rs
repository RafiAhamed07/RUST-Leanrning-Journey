fn main(){
    let s1 = String::from("hello"); // create a heap-allocated growable string different from &str
    // let s2 = s1; // move ownership of s1 to s2, s1 is no longer valid
    let s2 = s1.clone(); // clone s1 to s2, both are valid now

    println!("s1: {}", s1);
    println!("s2: {}", s2);
}