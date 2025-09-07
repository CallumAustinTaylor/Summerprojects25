# vim:fileencoding=utf-8:foldmethod=marker
# Expression vs Statement {{{
## A statement
Does not evaluate to a value.

## An expression
Does evaluate to something.

## Semicolon Rule
Expressions do not include ending semicolons. If you add a semicolon to the end of an expression, you turn it into a statement, and it will then not return a value. Keep this in mind as you explore function return values and expressions next.


# Creates 
You can have crate binaries and crate libraries. 

## Crate Binaries 
Crate binaries must have a main.rs.

## Crate Libraries 
Crate libraries are crates containing types, functions, etc.. that don't require a main.rs.
# }}}
# Modules {{{
Modules are parts of code within a subcrate of a crate which are made public with the pub keyword.

## Syntax
`pub` is a keyword that makes a module public or a struct public or anything public to any files in a crate above. They may be brought into scope with the mod or use keyword. 

The syntax of bringing a mod into scope uses the name of each subcrate followed by a `::`. 

Child moduels are not in scope of parent modueles, it's the oppisite way around to ownership and variable scope. So if you want to use a module that's the child of a parent module, like here:
```
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() {}
    }
}

pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    front_of_house::hosting::add_to_waitlist();
}
```
... you'll have to make the child modules pub mod.

```
mod front_of_house {
    pub mod hosting {
        fn add_to_waitlist() {}
    }
}
// -- snip --
```
By making a parent module public, you can allow it's ancestor modules refer to it, not access its inner code. Since fn add_to_waitlistis still private, it will result in a compile error.  

This example will now compile:
```
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

// -- snip --
```

### Super
```
super::xyz
```
is the equivilent of going up one level in the code. It allows you to reference other functions within the code that is not within the scope below a mod.
```
fn deliver_order() {}

mod back_of_house {
    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }

    fn cook_order() {}
}
```

### As 
You can alias a type with as.
```
use std::fmt::Result;
use std::io::Result as IoResult;

fn function1() -> Result {
    // --snip--
}

fn function2() -> IoResult<()> {
    // --snip--
}
```

### pub use
If you wanna reexport something to another crate, you can use pub use.
```
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

### use with curly brackets
You can use curly brackets to include two different parts of a crates submods on the same depth or deeper, just like a tuple!!
```
use std::{cmp::Ordering, io};
```
#### self
self can be used to import the level at which you ended at or the common part. 
```
use std::io::{self, Write};
```
self imports io:: aswell as Write there.

### Glob operator (*)
The glob operator (*) brings all child public items into scope.
```
use std::collections::*;
```
### Using multiple libraries in a crates 
Using multiple libraries in a crate, you connect them by using them in the main lib.rs file thereby bringing them into scope for the compiler. There's more, but just read this here: https://doc.rust-lang.org/stable/book/ch07-05-separating-modules-into-different-files.html


### Mod 
`mod` is explicit in the way it brings one keyword into scope. 

### Use 
`use` is implicit in the way it creates a shortcut for future use of any submods.
# }}}
# Common collections {{{  
## Vectors {{{
To get a value from a vector, you can either use array syntax or get(x) which provides you with an option enum:
```
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }
```
If you use array syntax, you need to reference otherwise, it will take ownership.

If you use array syntax and try to access something outside of the scope of the vector, the program will panic. If you use get(), it will not panic as it handles a None Option.

### Enum Vectors {{{
You can use an enum to store multiple types within a vector. Each variant of the enum can hold a different type while you can let a variable = the vector which holds the different variants of the enum.
```
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
```
}}}
}}}
# UTF-8 encoded text with String {{{
format!() joins two strings.
```
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
```
push_str() appends one string with a str. 
    - This does not take ownerchip.
You can also use + operator to add two strings together.
```
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = s1 + "-" + &s2 + "-" + &s3;
```
To iterate over a string, you want to turn it into a &str or str, then use the .chars() method in a for loop:
```
for c in "Зд".chars() {
    println!("{c}");
}
```
returning:
```
З
д
```
This safely returns each caracter, accounting for differing character byte sizes (cyrillic has 2bytes per char.)
If you would like the unicode scalar value (byte) of each character, you can use the .byte() method.
```
for b in "Зд".bytes() {
    println!("{b}");
}
```
returning: 
```
208
151
208
180
```
}}}
## Hash maps {{{
Hash maps are defined by HashMap<K, V>. 
 - Keys are represented by type K.
 - Values are stored by type V.

### Creating a hash map {{{
You can use ::new to create a new hashmap.
You can add more elements with the .insert method. 
```
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
```
}}}
### Reading a hash map {{{ 
```
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
```
scores.get() checks for the referenced team name. 
 - unwrap return an option<&V> which in some cases can return None.
.copied handles the None option by creating an Option<i32> as opposed to an Option<&i32> (averting the possibility of a missing reference).  
.unwrap_or() sets score to 0 if there is no entry for the V key.

You can then iterate over the hash map with a for loop.
```
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }
```
}}}
### Hash maps and ownership{{{
Just like regular, types that include the copy trait like i32 will copy into a hash map.
Types that don't use the copy trait like String will not copy but will become owned by the hash map.
```
    use std::collections::HashMap;

    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are invalid at this point, try using them and
    // see what compiler error you get!
```
 - field_name and field_value will not be usable after they move into the hash map.
}}}
### Updating a hash map {{{
You can grow the pairs of key and value pairs.
You cannot have more than one value per key.
You can have multiple keys assocaited to a value.
Any time you insert a value to a key, the old value will be replaced.
```
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25);

    println!("{scores:?}");
```
}}}
### Adding a key and a value only if a key isn't present {{{
The idea here is that if there isn't a key, we should insert a key and a value with that new key.
We can use the entry method to check for a key and if the key does or does not exist we can do the following:
```    
    use std::collections::HashMap;

    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);

    println!("{scores:?}");
```
 - IF the key DOES exist, the .or_insert() method will NOT insert 50.
 - IF the key DOES NOT exist, the .or_insert() method WILL insert 50.
 - .or_insert() will also return a mutable reference (&mut V).
}}}
### Updating a value based on the old value {{{
```
    use std::collections::HashMap;

    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");
```
The logic of this is as follows:
.split_whitespace() is a method by which a str can be split by the whitespace between each word into subslices.
For as many times as text.split_whitespace can run, it will do the body of the function.
.or_insert() returns a mutable reference (%mut V) for the specified key (K) (word).
The mutable reference is stored in count (&mut V). 
We then store (&mut V) in count. 
Since a reference cannot be assigned to, we must dereference (*) and then we can finally do count += 1; since it's derefernced.
This allows each word (K) to have a unique value (V) which increments up by 1.
}}}
### Hashing functions {{{
By default, HashMap uses a hashing function called SipHash that can provide resistance to denial-of-service (DoS) attacks involving hash tables1. This is not the fastest hashing algorithm available, but the trade-off for better security that comes with the drop in performance is worth it. If you profile your code and find that the default hash function is too slow for your purposes, you can switch to another function by specifying a different hasher. A hasher is a type that implements the BuildHasher trait. We’ll talk about traits and how to implement them in Chapter 10. You don’t necessarily have to implement your own hasher from scratch; crates.io has libraries shared by other Rust users that provide hashers implementing many common hashing algorithms.
}}}
}}}
}}}
# Error handling {{{
## panic! {{{
panic! is a macro that unwinds and backs up the stack cleaning it of anything the program has done. 

There is an alternative to panic! which is abort. you can call something to abort within the appropriate profile in the Cargo.toml file. 
```
[profile.release]
panic = 'abort'
```

N.B. You can find the stack trace of a panic in the error message.  
}}}
## Result<T, E> {{{
Result<T, E> is an enum that holds an Ok(T) and a Err(E) variant. 

In order to handle an Ok() or an Err() variant, you can use match. 
```
use std::fs::File;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    };
}
```
The function File::open() creates the result enum and you then handle it with a match.

In the case you want to handle the error and not panic!, you can use std::io::ErrorKind. Specifically, you can use NotFound in this case on the uncreated file to make your program make the file.
```
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };
}
```
The .kind() method checks for the kind of error and matches it with an enum from the std::io library. if it matches with NotFound, then it will create one. Else, the catch all enum _ will panic.

### Shortcuts for panic on error {{{
Using match works. But it can be very verbose.
We can use unwrap which will return the Ok(T) to the T like match. It will otherwise handle and panic on Err.
```
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt").unwrap();
}
```
The .expect() method allows us to also choose the panic message.
```
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt")
        .expect("hello.txt should be included in this project");
}
```
}}}
### Propagating Errors {{{
Propagating errors is where you retrun an error outside of a function to the calling function. 
```
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}
```
io::Error is a concrete type.
The first Err(e) is returned early if it's called.
The second Err(e) is returned if called since it's the last expression.
}}}
### The ? operator {{{
The ? operator is a truncated version of the code above, where it'll return the Err(e) result or the Ok(T) result to the calling function.
```
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}
```
It also impliments the from. READ MORE ABOUT THIS.

```
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username = String::new();

    File::open("hello.txt")?.read_to_string(&mut username)?;

    Ok(username)
}
```
This code chains the output of the implicit match that occurs within the ? on line 475. It then reads the Ok() output to a string, chaining it with another ? in case of failure. It then returns a statement with the Ok(username) to the function. Very beautiful, very powerful. (fish meme).

It can get EVEN SHORTER!!!!
```
use std::fs;
use std::io;

fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}
```
Yep... that's it... fs::read_to_string() does all the previous work that was less implicit and more explicit. it will open, error handle and output to the function. 

? can also be used on Option<T>. 
```
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
```
This will find the last char in a line of a given text.
 - The lines() method iterates the lines of the string. Effectively creating str.  
 - the next() method selects the first index. 
 - ? handles the possibility of no first line if there's None. 
 - chars() will break str[0] into chars, indexted.
 - last() will select the highest index number.
 - text is equal to all that.

 Note: Note that you can use the ? operator on a Result in a function that returns Result, and you can use the ? operator on an Option in a function that returns Option, but you can’t mix and match. The ? operator won’t automatically convert a Result to an Option or vice versa; in those cases, you can use methods like the ok method on Result or the ok_or method on Option to do the conversion explicitly.

Main () can return a unit (), so it can therefore return Result<(), E>. 
```
use std::error::Error;
use std::fs::File;

fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;

    Ok(())
}
```
Box<dyn Error> is a trait. 
For now, Box<dyn Error> can stand for any kind of error is allowed, because it allows any Err value to be returned early.
If the program returns an Err, it will return 0, just like in C. 
If the program returns (), it will return 1, just like C aswell. 
}}}
}}}
## To panic! or not to panic! {{{
panic! should be called in situations where you're using code you can't modify or otherwise situations that are not expected to fail.
Result should be called in situations where there is a possibility of failure.

You can impliment error handling with types, where the type can safely take and error handle an input assigned to it:
```
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}
```
self.value means that whatever input is given as value in new() will be input to the value() function. In the value() function, self is called in Guess, so it's Guess.value, which is i32. 
It is important that value is a private arm of the struct Guess, since you never want to allow the user to set Guess.value without calling the Guess::new function. It forces them to input the value into the function's condition gates. 
}}}
}}}
