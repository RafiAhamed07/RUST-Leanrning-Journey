#[derive(Debug)] // auto generate debug printing support

struct User {
    name: String,
    age: u8,
    active : bool,
}


fn main(){

    let user1 = User {
        name: String::from("Fida"),
        age: 24,
        active: true,
    };

    println!("{} is {} years old and is active: {} -> direct print", user1.name, user1.age, user1.active);

    println!("{} -> from impl", user1.decribe());
}

impl User{
    fn decribe(&self) -> String {
        format!("{} is {} years old and is active: {}", self.name, self.age, self.active)
    }
}