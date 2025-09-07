use serde::{Serialize, Deserialize};
use chrono::prelude::*;
use std::{path::Path, io::{self, Write}, fs::{File, OpenOptions}};

// In order to create a note file, I need to check the date and time. I can do this with chrono. 
// I'll start by making a mod that is called makenote. Inside that, I'll add more mods that are
// needed to do the job.

//ALL THIS -> .JSON. SO:

//{
//    id: 1,
//    name: Go to lidl,
//    description: go buy fruit,
//    date_of_creation: 13/09/2025,
//    due_date: String,
//
//    due_date
//        - recieves user input from stdin.
//        - format: Y-M-D.
//        - program must be able to read coming up due dates. 
//        - must warn user about unfinished tasks that are near due. 
//        - organised in .json by an index above (id)
//
//}
// In order to create a note file, I need to check the date and time. I can do this with chrono. 
// I'll start by making a mod that is called makenote. Inside that, I'll add more mods that are
// needed to do the job.

impl Note {
    fn due_date_error_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        if self.len() >= 1 && self.len() <= 2 {
            Ok(())
        } else {
            Err()
        }
    }
}


struct Note {
    id: u16,
    name: String,
    description: String,
    date_of_creation: String,
    due_date: String,
    completion: bool,
}

fn make_id() -> u16 {
    1
}

fn make_name() -> String {
    let mut input = String::new();
    
    println!("What would you like the name of this note to be?");
    
    io::stdin().read_line(&mut input).expect("There was an error reading the name of your note.");
    
    input
}

fn make_description() -> String {
    let mut input = String::new();
    
    println!("What would you like the description of this note to be?");
    
    io::stdin().read_line(&mut input).expect("There was an error reading the description of your note.");
    input
}

fn make_date_of_creation() -> String {
    check_date()
}

fn make_due_date() -> String {
    println!("Make a due date for your note Y-M-D, a '-' must seperate the day, month, and year.");
    
    let mut day = String::new();
    let mut month = String::new();
    let mut year = String::new();

    println!("What day of the month would you like this to be due?");
    io::stdin().read_line(&mut day).expect("There was an error reading the due date of your note.");
    println!("What month would you like to be due?");
    io::stdin().read_line(&mut month).expect("There was an error reading the due date of your note.");
    println!("What year would you like this to be due?");
    io::stdin().read_line(&mut year).expect("There was an error reading the due date of your note.");

    let input = String::from("{day}-{month}-{year}");

    input
}

pub fn make_completion(notetype:u8) -> bool {
    //1 == new note, 2 == later completed note. I will impliment completion later.
   if notetype == 1 {
       let completion:bool = false;
       completion
   } else if notetype == 2 {
       let completion:bool = true;
       completion
   } else {
       println!("There was an unexpected error making the completion type of the note!");
       panic!()
   }
}

fn make_struct() -> Note {
    let id = make_id();
    let name = make_name();
    let description = make_description();
    let date_of_creation = make_date_of_creation();
    let due_date = make_due_date();
    let completion = make_completion(1);
    let note = Note {
        id,
        name,
        description,
        date_of_creation,
        due_date,
        completion,
    };

    note
}
/// Everything above here will be religated to the struct!!
pub fn check_date () -> String {
    let date: DateTime<Local> = Local::now();
    
    date.format("%d-%m-%Y").to_string()
}

fn create_note (date: &String) -> std::io::Result<()> {
    let dir = "/home/callum/Documents/Notes/";
    let path = Path::new(dir).join(format!("{date}.txt"));
    
    File::create(path)?;
    
    Ok(())
}

pub fn make_note() -> Result<(), Box<dyn std::error::Error>> {
    let date: String = check_date();

    create_note(&date)?;

    println!("{date} successfully created!");
    
    Ok(())
}

// Everything for arguments go below here:

pub fn daily_note(date: String) -> Result<u8, Box<dyn std::error::Error>> {
    println!("What would you like to write?");
    
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).expect("There was an issue reading your input for dailynote.");
    
    let dir = "/home/callum/Documents/Notes/";
    let path = Path::new(dir).join(format!("{date}.txt"));
    
    let mut file = OpenOptions::new()
        .create(true)   // create if it doesn't exist
        .write(true)    // open for writing
        .append(true)   // or .truncate(true) for overwriting
        .open(path)?;

    if !buf.ends_with('\n') {
        buf.push('\n');
    }
            
    file.write_all(buf.as_bytes())?;

    Ok(1)
}
