use std::io;

//fn str_to_u8(x: String) {
//let x: u8 = match x.trim().parse() {
//        Ok(num) => num,
//        Err(_) => continue,
//    };
//}
fn str_to_f32(x: &str) -> f32 {
    x.trim()
     .parse()
     .expect("There was an error converting to f32.")
}

fn main() {
    let mut fahrcel_choice = String::new();
    let mut conversion = String::new();

    let fahrcel_choice: u8 = 'fahrcel_loop: loop {
        println!("Welcome! Would you like to convert:\n1)Fahrenheit to Celsius?\n2)Celsius to Fahrenheit?");
   
        io::stdin()
            .read_line(&mut fahrcel_choice)
            .expect("There was an error reading the choice");
        
        
        let fahrcel_choice: u8 = match fahrcel_choice.trim().parse() {
            Ok(num) => break 'fahrcel_loop num,
            Err(_) => continue,
        };
    };
    
    if fahrcel_choice == 1 {
            
        println!("What temperature in Fahrenheit would you like to convert to Celsius?");
            
        io::stdin()
            .read_line(&mut conversion)
            .expect("There was an error reading the choice");
        
        let mut conversion = str_to_f32(&conversion);
        
        conversion = (conversion - 32.0) / 1.8;

        println!("Your input in Celsius is: {conversion}");

    } else if fahrcel_choice == 2 {
        
        println!("What temperature in Celsius would you like to convert to Fahrenheit?");
        
        io::stdin()
            .read_line(&mut conversion)
            .expect("There was an error reading the choice");
    
        let mut conversion = str_to_f32(&conversion);
        
        conversion = conversion * 1.8 + 32.0;
        
        println!("Your input in Fahrenheit is: {conversion}");
    }
}
