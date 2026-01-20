// =================== Variables in Rust ===================
 // A variable is a name we give to a value stored in memory which we can use and change in our program.
 // they are Name storage locations with a type that are use to hold data which can be reference and modified during program execution.

fn main() {
   // Example of variable declaration and initialization
    let  x: i32 = 10; 
    let y = 20.5; 
    println!("The value of x is: {} \nAnd the value of Y is : {} ", x, y);

    // Example of mutable variable
    let mut z = 15;
    println!("The initial value of z is: {}", z);
    z = 25; 
    println!("The modified value of z is: {}", z);

    // Scopes and Shadowing
    {
        let z = 30; 
        println!("The shadowed value of z in inner scope is: {}", z);
    }
    let s = z;
    println!("The value of z in outer scope is: {}", s);

    // shadowing example
    let a = 5;
    let a = a + 10;
    println!("The value of a after shadowing is: {}", a);

    let b = 2;
    let b = 2.05;
    println!("The value of b after shadowing is: {}", b);

    let c = 30;
    {
        let c = "Hello, Rust!";
        println!("The shadowed value of c in inner scope is: {}", c);
    }
    println!("The value of c in outer scope is: {}", c);

    // CONSTANTS
    const MAX_POINTS: u32 = 100_000;
    println!("The value of the constant MAX_POINTS is: {}", MAX_POINTS);


}
