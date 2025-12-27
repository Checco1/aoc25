use std::fs::File;
use std::{env};
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("Advent of Code 205, Day1!");
    let mut pos: u32 = 50;
    let mut result = 0;

    if let Ok(lines) = read_lines(&args[1]) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) {
            if line.chars().next().unwrap() == 'L' {
                let new_line = line.replace("L", "");
                pos = rotate_left(pos, new_line.as_str().parse::<u32>().unwrap());
            } else {
                let new_line = line.replace("R", "");
                pos = rotate_right(pos, new_line.parse::<u32>().unwrap());
            }
            if pos == 0 {
                result = result + 1;
            }
        }
    }

    println!("Answer = {}", result);
}

fn rotate_left(mut pos: u32 , rot: u32) -> u32 {
    for _ in 1..=rot {
        if pos == 0 {
            pos = 99;
        } else {
            pos = pos - 1;
        }
    }
    return pos
}

fn rotate_right(mut pos: u32, rot: u32) -> u32 {
    for _ in 1..=rot {
        if pos == 99 {
            pos = 0;
        } else {
            pos = pos + 1;
        }
    }
    return pos
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}