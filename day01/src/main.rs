use std::env;
use std::fs::read_to_string;
use regex::Regex;

fn main() {
    let re = Regex::new(r"(?<dir>[L|R])(?<dist>\d+)").unwrap();
    let args: Vec<String> = env::args().collect();
    let mut pos = 0;

    match read_to_string(args[0]) {
        Ok(contents) => {
            for line in contents.lines() {
                let matches = re.captures(line).unwrap();
                let dir = matches.name("dir").map_or("", |v| v.as_str());
                let dist = matches.name("dist").map_or(0, |v| v.as_str().parse().unwrap());
                
                match dir {
                    "L" => pos -= dist,
                    "R" => pos += dist
                }
            }
        },
        Err(contents) => {}
    }

    println!("Result is: {}", pos);
}
