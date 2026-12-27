use std::env;
use std::fs;
use std::process;

fn main() {
    // Parse arguments

    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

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
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("PANIC: not enough arguments!");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}
