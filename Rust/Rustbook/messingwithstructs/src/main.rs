use std::io;

struct Note {
    name: String,
    information: String,
}

impl Note {
    //The printnote() method outputs a tuple of strings which can be input into a println! macro or
    //into any appropriate funcion or macro. It is called by placing the variable assigned to the
    //values of the struct and by assigning a new tuple of variables where the first variable is
    //the name and the second is the information of the Note tuple. You call it by placing a .
    //syntax to the right of the variable assigned to the Note struct and placing the method to the
    //right of the . syntax. 
    fn printnote(&self) -> (String, String){
        (self.name.clone(), self.information.clone())
    }
   
    //write_to_note() is an associated function which adds the name and information field to the
    //Note struct. An associated function is called by assigning the struct to a variable and then
    //using the :: syntax, where the struct is on the left and the associated function is on the
    //right.
    fn write_to_note() -> Self {
        let mut name = String::new();
        let mut information = String::new();

        println!("Input your name.");
        io::stdin().read_line(&mut name).expect("There was an error reading name for write_to_note.");

        println!("Input your information.");
        io::stdin().read_line(&mut information).expect("There was an error reading information for write_to_note");
        Self {
            name,
            information,
        }
    }
}

fn main() {
    let note = Note::write_to_note();

    let (notename, noteinfo) = note.printnote();

    println!("Name: {notename}\nInformation: {noteinfo}");
}
