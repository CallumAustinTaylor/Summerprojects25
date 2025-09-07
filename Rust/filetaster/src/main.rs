use std::fs;
use std::fs::File;
use std::io::{self, Read, Write};

fn main() {
    let mut file = File::create("notes.txt");
    file.write_all(b"Callum").Result::expect(self,"Error writing to file.");
}
