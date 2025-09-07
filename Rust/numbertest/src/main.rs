fn main() {
    let number = 5;
    let msg = if number < 10 {
        "Too small."
    } else if number > 9 && number < 21 {
        "Just right!"
    } else {
        "Too big!"
    };
    println!("{}", msg);
}
