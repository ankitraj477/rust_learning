fn main(){

    let num=3;
    match num{
    1 => println!("it's 1"),
    2 => println!("it's 2"),
    3=> println!("it's 3"),
    _ => println!("invalid")
    }

    // Multiple Matches

    match num{
        1|2|3|4 => println!("it's first 4"),
        5|6|7|8 => println!("it not first 4"),
        _ => println!("invalid")
    }

    // Match a Range of Values
    let age = 15;

  match age {
    0..=12 => println!("Child"),
    13..=19 => println!("Teenager"),
    _ => println!("Adult"),
  }

//   match with a Return Value
let day = 4;

  let result = match day {
    1 => "Monday",
    2 => "Tuesday",
    3 => "Wednesday",
    4 => "Thursday",
    5 => "Friday",
    6 => "Saturday",
    7 => "Sunday",
    _ => "Invalid day.",
  };

  println!("{}", result);
}