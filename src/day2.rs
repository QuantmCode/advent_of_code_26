const PROGRAM: &'static str = include_str!("../inputs/day2.txt");
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn calculate_distance() -> i32 {
    let mut operations = 0;
    let mut pointer = 0;
    for c in PROGRAM.trim().chars() {
        if c == WAYPOINTS[pointer] {
            operations += 6;
        } else {
            while c != WAYPOINTS[pointer] {
                increment_pointer(&mut pointer);
                operations += 1;
            }
        }
    }

    operations
}

fn calculate_furthest_distance() -> i32 {
    let mut operations = 0;
    let mut pointer = 0;
    for c in PROGRAM.trim().chars() {}
    operations
}
fn increment_pointer(pointer: &mut usize) {
    if *pointer >= 5 {
        *pointer = 0;
    } else {
        *pointer += 1;
    }
}
pub fn run_day(mode: String) {
    println!("{}", mode);
    match mode.as_str() {
        "normal" => println!("The distance the robot travels is {}", calculate_distance()),
        "furthest" => println!(
            "The furthest possible distance the robot can travel is {}",
            calculate_furthest_distance()
        ),
        _ => println!("Enter either 'normal' or 'furthest'"),
    };
}
