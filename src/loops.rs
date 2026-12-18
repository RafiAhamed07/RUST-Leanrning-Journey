fn main() {
    let mut counter = 0;

    //loop

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("result is {}", result);

    // while loop
    let mut i = 10;
    while i != 0 {
        println!("i is {}", i);
        i -= 1;
    }


    // loop over range
    for i in 1..4{
        println!("{}", i);
    }

    let scores : [i32; 5] = [10, 20, 30, 40, 50];
    for score in scores{
        println!("score is {}", score);
    }

}