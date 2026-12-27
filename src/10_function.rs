fn hello(){
    println!("hello");
}
fn greet(name: &str) {
  println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
  return a + b;
}
fn main(){
    hello();
    greet("sam");
    let sum = add(3, 4);
    println!("Sum is: {}", sum);
}