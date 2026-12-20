fn main(){
    let mut scores : Vec<i32> = Vec::new(); // dynamic array (vector) that can grow in size
    // let mut arr1: [i32; 3] = [1, 2, 3]; // fixed-size array with 3 elements

    scores.push(10);
    scores.push(20);
    scores.push(30);


    for score in &scores {
        println!("Score: {}", score);
    }

    println!("first score: {}", scores[0]);


    let owned: String = String::from("Hello"); // owned string
    let borrowed: &str = "World";

    println!("{}, {}!", owned, borrowed);


}