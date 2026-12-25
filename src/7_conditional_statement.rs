fn main(){

    let a=5;
    let b=7;

    if a>b{
        println!("a is greater");
    }else if b>a{
        println!("b is greater");
    }else{
        println!("same");
    }

    // Using if as an Expression

    let time=20;
    let greeting= if time<28{
        println!("good afternoon");
    }else{
        println!("good night");
    };

    let greeting_2 = if time < 28 {
    "Good morning"
    } else {
        "Good evening"
    };

    println!("{}", greeting_2);
    
    let time = 20;
    let greeting = if time < 18 { "Good day." } else { "Good evening." };
    println!("{}", greeting);
}