use std::{collections::HashMap, error, fmt::Error, fs, hash::Hash, str::Chars, thread::current};

static WAYPOINT_PATTERN: &str = "oygbvr";

/// Create a hash map with waypoint colours as the key, and the number of times they
/// appear in the given instruction iterator as the value
fn count_colours(instructions: Chars<'_>) -> HashMap<char, i32> {
    let mut colour_counts: HashMap<char, i32> = HashMap::new();
    for item in instructions {
        colour_counts
            .entry(item)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }
    colour_counts
}

/// Find the distance from source to destination
fn distance_to_waypoint(source: char, destination: char) -> i32 {
    let mut distance = 1;
    let waypoint_iter = WAYPOINT_PATTERN.chars().cycle();
    // New iterator, move to be at the source colour
    let mut new_iter = waypoint_iter.skip_while(|c| *c != source);
    // Check if we are already at the destination
    if let Some(next_char) = new_iter.next() && next_char == destination {
        distance = 6;
        return distance
    }
    // Find distance to destination
    while let Some(current_colour) = new_iter.next() && current_colour != destination {
        distance += 1;
    }
    distance
}

/// Decrement the counter (hash map value) for the given colour, or remove it from
/// the hash map if the counter would become 0.
fn decrement_colour(colour: char, map: &mut HashMap<char, i32>) {
    let current_count = map.get(&colour);
    if current_count.is_some_and(|x| *x == 1) {
        map.remove(&colour);
    } else {
        map.entry(colour).and_modify(|counter| *counter -= 1);
    }
}

/// Given a list of colours and a starting colour, find the colour that is the furthest
/// away from the starting colour, and its distance from that colour.
fn find_optimal_colour(colours: Vec<char>, source: char) -> Option<(char, i32)> {
    let mut distances: Vec<(char, i32)> = vec![];
    for c in colours.iter() {
        let col_distance = (*c, distance_to_waypoint(source, *c));
        distances.push(col_distance);
    }
    distances.sort_by_key(|pair| pair.1);
    distances.last().copied()
}

fn main() {
    if let Ok(input_string) = fs::read_to_string("day2.txt") {
        /* -------------------------------------------------------------------------- */
        /*                                   Part 1                                   */
        /* -------------------------------------------------------------------------- */
        let mut waypoint_cycle = WAYPOINT_PATTERN.chars().cycle();
        let mut instructions = input_string.chars();
        let mut distance = 0;
        // Get next instruction
        while let Some(current_colour) = instructions.next() {
            // We always have to move by at least one, and if we're already there, 
            // the below while loop won't get run.
            distance += 1;
            // Cycle through waypoint pattern until current colour reached,
            // incrementing distance each time
            while waypoint_cycle.next() != Some(current_colour) {
                distance += 1;
            }

        }
        println!("Part 1 Answer: {}", distance);
    
        /* -------------------------------------------------------------------------- */
        /*                                   Part 2                                   */
        /* -------------------------------------------------------------------------- */
        // Reset instruction iterator
        instructions = input_string.chars();
        // Get hash map representing how many times each colour appears in the instructions 
        let mut instruction_counts = count_colours(instructions);
        // Start at red
        let mut current_colour = 'r';
        // Will hold rearranged instruction sequence
        let mut chosen_sequence: Vec<char> = vec![];
        distance = 0;
        // Repeat until no instructions are left: given current waypoint colour, find 
        // the next instruction that results in the robot moving the furthest distance,
        // add to distance total and sequence vector
        loop {
            // Get vector of all currently available colours
            let available_colours: Vec<_> = instruction_counts.keys().copied().collect();
            // If no available colours, leave loop:
            if available_colours.len() == 0 {
                break;
            }
            // Get optimal next instruction and its distance
            if let Some(chosen_pair) = find_optimal_colour(available_colours, current_colour) {
                let (chosen_colour, colour_distance) = chosen_pair;
                // Decrement chosen instruction
                decrement_colour(chosen_colour, &mut instruction_counts);
                // Update distance 
                distance += colour_distance;
                // Update current colour
                current_colour = chosen_colour;
                // Add to final sequence
                chosen_sequence.push(chosen_colour);
            } else {
                println!("Failed: Couldn't find a valid next waypoint instruction");
                break;
            }
        }
        println!("Part 2 instructions: {}", chosen_sequence.iter().cloned().collect::<String>());
        println!("Part 2 Answer: {}", distance);
    } else {
        println!("Failed: Couldn't open input file")
    }
}
