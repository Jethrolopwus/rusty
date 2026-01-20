// =================================
// Rust Function: are reusable block of code that takes input perform a specific task and returns an output.
// =================================

// Expression versus Statement
// Statement: An instruction that performs some action but does not return a value but unit value.
// Expression: An instruction that evaluates to a value.


fn my_function ( s: &str ) {
    println!("{}", s);
}

// function that can return a value
fn multiplication(num1: i32, num2: i32) -> i32 {
    println!("Multiplying {} and {}", num1, num2);
    num1 * num2
}

// function that returns a tupple
fn basic_maths(num1: i32, num2: i32, num3: i32) -> (i32, i32, i32) {
    (num1 + num2 + num3, num1 - num2 - num3, num1 * num2 * num3)
}

// mutability in function parameters
// By default, function parameters are immutable. To make them mutable, use the mut keyword.

fn prints_numbers (x: &mut i32) {
    *x += 1;
    println!("The incremented value is: {}", x);
}
fn print_values (x: i32){
    let mut x = x;
    x += 5;
    println!("The incremented value is: {}", x);
}

fn print_immutable_values (x:i32) ->i32 {
    let x = x + 5;
    x
}


fn main() {
    my_function("This is my first function which return a string slice!");

    let result = multiplication(5, 6);
    println!("The result of multiplication is: {}", result);


   let answer = basic_maths(10, 15, 20);
    println!("The results of basic maths operations are: Addition: {}, Subtraction: {}, Multiplication: {}", answer.0, answer.1, answer.2);

    //calling a mutable  function parameter
    let mut num = 10;
    prints_numbers(&mut num);

    let value = 20;
    print_values(value);

    let immutable_value = 30;
    // immutable_value = immutable_value + 5; // This line would cause an error because immutable_value is not mutable
    let new_value = print_immutable_values(immutable_value);
    println!("The new value after adding 5 is: {}", new_value);

}
