use std::env;
use std::fs;
use std::io::ErrorKind::Interrupted;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let filepath = &args[2];
    let output_filepath = &args[3];

    // println!("Running program at {}", &args[0]);
    // println!("Searching for {}", query);
    // println!("Searching for {}", filepath);

    fn copy_file(input_filepath: &String, output_filepath: &String ){
        let _ = fs::copy(input_filepath, output_filepath);
    }

    copy_file(filepath, output_filepath);
}
