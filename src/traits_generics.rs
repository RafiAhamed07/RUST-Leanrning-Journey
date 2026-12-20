fn largest <T: PartialOrd + Copy>(list : &[T]) -> T { // generic function
    let mut largest = list[0];

    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }

    largest
}

trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    headline: String,
}

struct Tweet {
    text: String,
}



impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.headline)
    }
}



impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("Tweet: {}", self.text)
    }
}


fn main(){

    let nm = vec![34, 50, 25, 100, 65]; // vector of integers
    println!("The largest number is {}", largest(&nm));

    let char_vec = vec!['y', 'm', 'a', 'q']; // vector of characters
    println!("The largest char is {}", largest(&char_vec));



    let article = Article {
        headline: String::from("Breaking News!, rust is awesome!"),
    };
    let tweet = Tweet {
        text: String::from("Just learned about Rust traits and generics!"),
    };

    println!("{}", article.summarize());
    println!("{}", tweet.summarize());
}