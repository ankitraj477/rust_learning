fn main(){

    // To convert one number type to another, write as followed by the new type

    let my_num :i32= 5;
    let my_num_2 :f64=5.5;
    let sum=my_num as f64 +my_num_2;

    println!("sum: {}",sum);

    let price: f64 = 9.99;
    let whole = price as i32;
    println!("{}", whole);

    // A u8 is a small unsigned integer type. It can only hold whole numbers from 0 to 255
    let small: u8 = 200;
let big = small as i32;
println!("big: {}", big);

let large: i32 = 300;
let tiny = large as u8;
println!("tiny: {}", tiny);//  Here, 300 does not fit in a u8, so the result is 44. Only cast to a smaller type when you know that the value fits.

// Numbers to Text
let year = 2025;
let text = year.to_string();
println!("{} has {} digits", text, text.len());

/*
From    	To	        How	                            Example
i32	        f64	        as	                            total as f64
f64	        i32	        as (the decimals are cut off)	9.99 as i32 is 9
&str    	i32	        parse()	                        let n: i32 = "42".parse().unwrap();
i32	        String	    to_string()	                    42.to_string()
*/

}