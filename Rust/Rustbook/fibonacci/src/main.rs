use std::io;

fn fibonacci(number: u32) -> f32 {
    
    let fibonacci: f32 = (1.618_f32.powf(number as f32) - (1.0_f32 - 1.618_f32).powf(number as f32)) / 2.236;
    
    fibonacci.round()
}

fn main() {
    let mut number = String::new();

    let number: u32 = loop {
        println!("Welcome! Which number of the Fibonacci sequence would you like to know?");

        io::stdin()
            .read_line(&mut number)
            .expect("There was an error reading the input");

        match number.trim().parse() {
            Ok(num) => break num,
            Err(_) => {
                number.clear();
                continue;
            }
        };
    };
    
    let fibonacci: String = fibonacci(number).to_string();

    println!("The number is: {fibonacci}");
}

// For this to work:
// Fibonacci adds the last two numbers.
// I need to select the nth number and have it print that. 
// I will have a String convert to a u32 which is nth Fibonacci number.
// I could use a for loop. 
// Fibonacci is calculated by adding the last two numbers in the sequence. 
// It starts at 0, 1, 1, 2, 3, 5...
//
