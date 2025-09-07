//This is to test for options. 
//I'll input something and if they input something bad, it's null. 
//Option<T> must detect some. If some else none. guhhhh. 
//Okay, if xyz
use std::io;
use std::string;

fn get_input() {
    'inputloop:loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("There was an error reading your input.");
        let input = input.trim();
        let result: Option<String>;
        if input.is_empty() {
            result = None;
        } else {
            result = Some(input.to_string());
        };
        match result {
            None =>{
                println!("You input nothing, please try again.");
            },
            Some(input) => {
                println!("{input}");
                break 'inputloop;
            }
        }
    }
}

fn main() {
    println!("Hello, I'm here to get an input from you and return it. Please input some text!");

    get_input();
}
