// =================================
// Data Types in Rust
// =================================


fn main() {
// =================================
// Primitive Data Types
// =================================
    // integer types:- are numeric data types that rep  whole numbers without a fractional component.
    // 32-bit signed integer
    let signed_num: i32 = 42;
    // 8-bit unsigned integer
    let unsigned_num: u8 = 255;
    // floating-point types:- are numeric data types that represent real numbers with a fractional component.
    // 64-bit floating-point number
    let float_num: f64 = 3.14159;
    // pointer-sized signed integer
    let arch_a: isize = -100;
    // platform-dependent unsigned integer
    let arch_b: usize = 5000;
    // character type:- represents a single Unicode scalar value.
    let letter: char = 'R';
    // boolean type:- represents a value that can be either true or false.
    let is_rust_fun: bool = true;
    println!("Signed Integer: {} \n Unsigned Integer: {} \n Floating Point Numbers: {} \n Platform specific integers {} \n Platform specific integers b {} \n Character Types: {} \n Bolean types: {}", signed_num, unsigned_num, float_num, arch_a, arch_b, letter, is_rust_fun);


 // =================================
// Compound Data Types
// =================================

    // tuple type:- is a collection of values of different types grouped together.
    let person: (&str, i32, f64) = ("Alice", 30, 5.5);
    let (name, age, height) = person;
    println!("Name: {}, Age: {}, Height: {}", name, age, height);

    // array type:- is a collection of values of the same type stored in contiguous memory locations.
    let numbers: [i32; 5] = [10, 20, 30, 40, 50];
    println!("First number: {}, Second number: {}", numbers[0], numbers[1]);

   // string slices:- are references to a sequence of UTF-8 encoded characters within a string.//
    let greeting: &str = "Hello, Rust!";
    println!("Greeting: {}", greeting);
    let fixed_str = "This is a fixed-size string slice.";
    println!("Fixed String Slice: {}", fixed_str);

    let mut dynamic_string = String::from("This is a dynamic string.");
    dynamic_string.push_str(" It can grow in size.");
    println!("Dynamic String: {}", dynamic_string);
    // vector type:- is a resizable array that can hold multiple values of the same type.

    let vec_1 = vec![1, 2, 3, 4, 5];
    let num_1 = vec_1[0];
    println!("Vector 1: {:?} \nand number index 1: {:?}", vec_1, num_1);
    let mut vec: Vec<i32> = Vec::new();
    vec.push(1);
    vec.push(2);
    vec.push(3);
    println!("mutable Vector: {:?}", vec);

    //empty tuple type:- also known as the unit type, is a special data type that represents an empty value.
    let unit: () = ();
    println!("Unit Type: {:?}", unit);
}

