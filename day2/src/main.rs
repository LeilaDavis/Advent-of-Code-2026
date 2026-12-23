use std::fs;

fn main() {
    /* -------------------------------------------------------------------------- */
    /*                                   Part 1                                   */
    /* -------------------------------------------------------------------------- */
    if let Ok(input_string) = fs::read_to_string("day2.txt") {
        let waypoint_pattern: [char; 6] = ['o', 'y', 'g', 'b', 'v', 'r'];
        let mut waypoint_cycle = waypoint_pattern.iter().cycle();
        let mut instructions = input_string.chars();
        let mut distance = 0;
        // Get next instruction
        while let Some(current_colour) = instructions.next() {
            // We always have to move by at least one, and if we're already there, 
            // the below while loop won't get run.
            distance += 1;
            // Cycle through waypoint pattern until current colour reached,
            // incrementing distance each time
            while waypoint_cycle.next() != Some(&current_colour) {
                distance += 1;
            }

        }
        println!("Part 1 Answer: {}", distance)
    
    /* -------------------------------------------------------------------------- */
    /*                                   Part 2                                   */
    /* -------------------------------------------------------------------------- */
    // TODO
    
    } else {
        println!("Failed: Couldn't open input file")
    }
}
