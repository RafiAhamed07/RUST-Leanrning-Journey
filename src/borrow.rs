fn main(){
    let mut s1 = String::from("Hello");

    add_exclamation(&mut s1);

    println!("{}", s1);
    
}



fn add_exclamation(text: &mut String) {
    text.push('!');
}