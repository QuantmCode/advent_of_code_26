use std::io as input;

mod day1;
mod day2;
fn main() {
    println!("Enter which day you want to run: ");
    let mut day_to_run = String::from("");
    read_line(&mut day_to_run);

    let mut func_to_run = String::from("");

    match day_to_run.as_str() {
        "1" => {
            println!("Enter which function you want to run: ");
            read_line(&mut func_to_run);
            day1::run_day(func_to_run);
        }
        "2" => {
            println!("Enter which function you want to run: ");
            read_line(&mut func_to_run);
            day2::run_day(func_to_run);
        }
        _ => println!("Not implemented yet"),
    };
    day_to_run.clear();
}

fn read_line(buf: &mut String) {
    input::stdin()
        .read_line(buf)
        .expect("Please enter a valid string");
    *buf = buf.trim().to_string();
}
