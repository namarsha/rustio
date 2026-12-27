use std::env;
use std::fs;


fn main() {

    // Parse arguments 
    
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let filepath = &args[2];


    println!("Running program at {}", &args[0]);
    println!("Searching for {}", query);
    println!("Searching for {}", filepath);

    // Read Files

    let contents = fs::read_to_string(filepath).expect("should be able to read a file");

    println!("from file: {}", contents);

}
