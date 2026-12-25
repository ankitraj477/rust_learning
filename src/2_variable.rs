fn main(){

    let name="Ankit";
    let age= 23;

    println!("hi my name is {} and my age is {}",name,age);

    // won't work
    // let  x = 5;
    // println!("Before: {}", x);
    // x = 10;
    // println!("After: {}", x);

    // if you want to change the value of a variable, you must use the mut keyword (which means mutable/changeable)
    let mut y = 5;
    println!("Before: {}", y);
    y = 10;
    println!("After: {}", y);

    // A name that starts with a digit gives an error, because Rust thinks it is a number: let 2name will give error. Always try to use Snake case for variable 

    // example
    let player_name = "Jenny";
    let mut level = 1;
    let mut points = 0;

    // Jenny wins a round
    points = points + 100;
    level = level + 1;

    println!("Player: {}", player_name);
    println!("Level: {}", level);
    println!("Points: {}", points);

    // product of variable
    let product = "Notebook";
    let price = 5;
    let quantity = 3;
    let total_price = price * quantity;

    println!("Product: {}", product);
    println!("Quantity: {}", quantity);
    println!("Total price: {}", total_price);

}