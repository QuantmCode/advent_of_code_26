const PROGRAM: &'static str = include_str!("../inputs/day2.txt");
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn calculate_distance() -> i32 {
    let mut operations = 0;
    let mut pointer = 0;
    for c in PROGRAM.chars() {
        if c == WAYPOINTS[pointer] {
            println!(
                "c is equal to waypoints pointer! c: {} | pointer: {}  | WAYPOINTS pointer: {}",
                c, pointer, WAYPOINTS[pointer]
            );
            operations += 6;
        } else {
            while c != WAYPOINTS[pointer] {
                println!("{}", c);
                increment_pointer(&mut pointer);
                operations += 1;
            }
        }
    }

    operations
}
fn increment_pointer(pointer: &mut usize) {
    if *pointer < 5 {
        *pointer += 1;
    } else {
        *pointer = 0;
    }
}
pub fn run_day() {
    println!("{}", calculate_distance());
}
