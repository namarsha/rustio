use std::env;
use std::fs;

fn main() {
    // Parse arguments

    let args: Vec<String> = env::args().collect();

    let config = Config::new(&args);

    println!("Running program at {}", &args[0]);
    println!("Searching for {}", config.query);
    println!("Searching for {}", config.file_path);

    // Read Files

    let contents = fs::read_to_string(config.file_path).expect("should be able to read a file");

    println!("from file: {}", contents);
}

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn new(args: &[String]) -> Config {

        if args.len() < 3{
            panic!("PANIC: not enough arguments!");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Config { query, file_path }
    }
}
