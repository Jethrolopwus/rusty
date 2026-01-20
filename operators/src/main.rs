// ==========================================
// Operators in Rust
//=========================================

fn main() {
    // Arithmetic Operators
    let a = 10;
    let b = 3;

    let sum = a + b;          // Addition
    let difference = a - b;   // Subtraction
    let product = a * b;      // Multiplication
    let quotient = a / b;     // Division
    let remainder = a % b;    // Modulus

    println!("Arithmetic Operators:");
    println!("Sum: {}", sum);
    println!("Difference: {}", difference);
    println!("Product: {}", product);
    println!("Quotient: {}", quotient);
    println!("Remainder: {}", remainder);

    // Comparison Operators
    let x = 5;
    let y = 10;

    println!("\nComparison Operators:");
    println!("x == y: {}", x == y); // Equal to
    println!("x != y: {}", x != y); // Not equal to
    println!("x < y: {}", x < y);   // Less than
    println!("x > y: {}", x > y);   // Greater than
    println!("x <= y: {}", x <= y); // Less than or equal to
    println!("x >= y: {}", x >= y); // Greater than or equal to

    // Logical Operators
    let p = true;
    let q = false;

    println!("\nLogical Operators:");
    println!("p && q: {}", p && q); // Logical AND
    println!("p || q: {}", p || q); // Logical OR
    println!("!p: {}", !p);         // Logical NOT

    // assignment Operators
    let mut c = 15;
    c += 5;  // Addition assignment
    c -= 3;  // Subtraction assignment
    c *= 2;  // Multiplication assignment
    c /= 4;  // Division assignment
    c %= 3;  // Modulus assignment
    println!("\nAssignment Operators:");
    println!("Final value of c: {}", c);    
    
    // Bitwise Operators
    let m = 0b1010; // 10 in binary
    let n = 0b1100; // 12 in binary 
    println!("\nBitwise Operators:");
    println!("m & n: {:04b}", m & n); // Bitwise AND
    println!("m | n: {:04b}", m | n); // Bitwise OR
    println!("m ^ n: {:04b}", m ^ n); // Bitwise XOR
    println!("!m: {:04b}", !m);       // Bitwise NOT
    println!("m << 1: {:04b}", m << 1); // Left Shift
    println!("n >> 1: {:04b}", n >> 1); // Right Shift  


    // ==========================================
    // Associativity,
    //  explicit booleans on conditions
    //  operator overloading 
    // =========================================

    //associativity example
    let x = 8/4/2;  // ((8/4)/2) due to left associativity
    let mut y = 42;
   // x = y += 1;  // y = y + 1;  which gives an error of mismatch types 

    // right to left associativity
    // =, +=, -=, *=, /=, %=, &=, |=, ^=, <<=, >>=

    let mut a =  1;
    let mut b =  2;
    let mut c =  3;
    // b += c += 42; 

    // explicit booleans on conditions
    let x = 0;
    if x != 0 {}


    // operator overloading
    let a = 10 + 20; // integer addition
    let b = String::from("Hello, ") + "world!"; // string concatenation
    println!("\nOperator Overloading:");
    println!("Integer addition: {}", a);
    println!("String concatenation: {}", b);



    // ==========================================
    // Operators precedence
    // ==========================================

    let result = 3 + 4 * 2; // multiplication has higher precedence than addition
    println!("\nOperator Precedence:");
    println!("3 + 4 * 2 = {}", result); 

    let expression = 16/4 *2; // division and multiplication have the same precedence, evaluated left to right
    println!("16 / 4 * 2 = {}", expression);
    let complex = (3 + 5) * 2; // parentheses alter precedence
    println!("(3 + 5) * 2 = {}", complex);

 

}
