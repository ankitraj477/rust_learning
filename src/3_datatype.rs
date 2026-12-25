fn  main(){
//  Rust do not need to be declared with a specified type
let my_num = 5;         // integer
let my_double = 5.99;   // float
let my_letter = 'D';    // character
let my_bool = true;     // boolean
let my_text = "Hello";  // string

// However, it is possible to explicitly tell Rust what type a value should be:
let my_num: i32 = 5;          // integer
let my_double: f64 = 5.99;    // float
let my_letter: char = 'D';    // character
let my_bool: bool = true;     // boolean
let my_text: &str = "Hello";  // string

/*
Basic data types in Rust are divided into different groups:

Numbers - Whole numbers and decimal numbers (i32, u32, f64)
Characters - Single letters or symbols (char)
Strings - Text, a sequence of characters (&str)
Booleans - True or false values (bool)
*/

/*
Number types are divided into two groups: integer types and floating point types.

Integers (i32 and u32)
Integer types are used to store whole numbers without decimals.

Two common integer types are i32 and u32:

i32 can store positive and negative whole numbers
u32 can only store zero or positive whole numbers
The u in u32 means unsigned, which means the value cannot be negative. This makes u32 useful for values such as age, counts, and sizes.
*/
let temperature: i32 = -5;
let age: u32 = 25;

println!("Temperature: {}", temperature);
println!("Age: {}", age);

/*
Rust has more number types than i32, u32 and f64. The number in the name is the size of the type in bits. A bigger type can store bigger numbers:

Type	Stores
i8	Whole numbers from -128 to 127
u8	Whole numbers from 0 to 255
i32	Whole numbers from -2147483648 to 2147483647
u32	Whole numbers from 0 to 4294967295
i64	Whole numbers from -9223372036854775808 to 9223372036854775807
u64	Whole numbers from 0 to 18446744073709551615
f32	Decimal numbers, with about 7 correct digits
f64	Decimal numbers, with about 15 correct digits
There are also i16, u16, i128 and u128, and usize, which Rust uses for sizes and index numbers

If you do not write a type, Rust uses i32 for whole numbers and f64 for decimal numbers. A value that does not fit in its type, like let x: u8 = 256;, gives a compile error.
*/

}