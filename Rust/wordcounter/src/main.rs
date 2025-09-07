use std::io;

fn get_initial_size(word_to_be_counted: &str) -> usize {
    let count:usize = if !word_to_be_counted.is_empty() {
        1
    } else {
        0
    };
    count
}

fn wordcounter(words: &str) -> usize {
    let mut count = get_initial_size(words);

    for c in words.chars() {
        if c == ' ' {
            count += 1;
        }
    }
    count
}

fn main() {
    let mut input = String::new();

    println!("Welcome to the wordcounter, let's count some words:");

    io::stdin().read_line(&mut input).expect("There was an error reading the input.");

    let input = input.trim_end();

    let wordcount:usize = wordcounter(input);

    println!("The total number of words is: {wordcount} words.")
}
