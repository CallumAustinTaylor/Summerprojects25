fn main() {
    let x = 5;
    
    println!("The value of x is: {x}");

    {
        let x = x * 3;

        println!("The value of the x in the inner scope is {x}");
    }

    let x = x + x;

    println!("The value of the shadowing x is: {x}");

}
