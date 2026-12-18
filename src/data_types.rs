fn main(){
    // scalars

    let age : u32 = 18; // non negative 32 bit integer
    let num : i32 = -100; // signed 32 bit integer; "default for numbers if not specified"
    let temperature : f32 = 36.6; // 32 bit floating point number
    let float_num : f64 = 255.5; // 64 bit floating point number
    let is_active : bool = true; // boolean
    let grade : char = 'A'; // a single character

    println!("Age: {}, Num: {}, Temperature: {}, Float Num: {}, Is Active: {}, Grade: {}", age, num, temperature, float_num, is_active, grade);

    // compound types

    // tuple

    let person : (&str, u32, u32) = ("John", 30, 500000); // tuple with a string and two unsigned integers
    println!("{} is {} years old and has a salary of {} TK", person.0, person.1, person.2); // accessing tuple elements using dot notation

    // array

    let scores : [u32; 5] = [90, 80, 70, 60, 50]; // array of unsigned integers with a fixed size of 5
    println!("Scores: {:?}", scores); // printing the entire array using debug formatting

}