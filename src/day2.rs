//const PROGRAM: &'static str = include_str!("../inputs/day2.txt");
const PROGRAM: &str = "vbgyor";

fn calculate_distance() -> i32 {
    let mut operations = 0;
    let mut pointer = 0;
    for c in PROGRAM.chars() {
        if c == PROGRAM.chars().nth(pointer).unwrap() {
            operations += 6;
        }
        while c != PROGRAM.chars().nth(pointer).unwrap() {
            println!("{}", c);
            pointer += 1;
            operations += 1;
        }
    }

    operations
}

pub fn run_day() {
    println!("{}", calculate_distance());
}
