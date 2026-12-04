use std::io as input;

mod day1;
fn main() {
    let mut day_to_run = String::from("main");
    input::stdin().read_line(&mut day_to_run).unwrap();
}
