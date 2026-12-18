fn main(){
    let s1 = String::from("Rafi Ahamed Fida");
    let len = calculate_length(&s1); // pass a reference to s1 to the function
    
    println!("The length of '{}' is {}.", s1, len); // s1 is still valid here
}

fn calculate_length(s: &String) -> usize { // take a reference to a String as parameter
    s.len() // return the length of the string
}