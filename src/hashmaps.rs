use std::collections::HashMap; // Standard library's HashMap

fn main(){

    let mut ages: HashMap<String, u32> = HashMap::new(); // create a new HashMap

    ages.insert(String::from("Rafi"), 30); // insert key-value pairs
    ages.insert(String::from("Fida"), 25);


    if let Some(age) = ages.get("Rafi") { // get value by key
        println!("Rafi's age is {}", age);
    } else {
        println!("Rafi's age not found");
    }

    for (name, age) in &ages { // iterate over key-value pairs
        println!("{} is {} years old", name, age);
    }

}