use std::{collections::HashMap, fs};

fn main() {
    if let Ok(input_string) = fs::read_to_string("day3.txt") {
        /* -------------------------------------------------------------------------- */
        /*                                   Part 1                                   */
        /* -------------------------------------------------------------------------- */
        let mut input_iter = input_string.split("\n");
        // Get indices of all #s
        let mut squares_indices: Vec<(usize, usize)> = vec![];
        for (line_index, line) in input_iter.by_ref().enumerate() {
            for (char_index, c) in line.chars().enumerate() {
                if c == '#' {
                    squares_indices.push((line_index, char_index));
                }
            }
        }

        // Keep track of bottom left and right corners that are needed to
        // complete squares - mark as true if found
        let mut bottom_lefts_and_rights: HashMap<((usize, usize), (usize, usize)), bool> =
            HashMap::new();

        // Go through each pair of squares
        // TODO simplify so you don't have to do all the checks
        for i in 0..squares_indices.len() {
            let top_left = squares_indices[i];
            for s in &squares_indices {
                let top_right = *s;

                // Same square or not in same row
                if top_left == top_right || top_left.1 != top_right.1 {
                    continue;
                }

                // Check if the squares are the right way around (aka if "top left" is actually
                // left of "top right")
                if top_right.0 > top_left.0 {
                    continue;
                }

                // Get horizontal distance between the squares
                let distance = top_left.0 - top_right.0;
                // Check if this is a bottom left and right pair that we need for an
                // exising square, mark that pair as found if so
                if bottom_lefts_and_rights.contains_key(&(top_left, top_right)) {
                    bottom_lefts_and_rights.insert((top_left, top_right), true);
                }
                // Keep going as two squares can be both TL, TR and also BL, BR of
                // different squares

                // Calculate what the bottom left and right indices of this square
                // would be if it existed
                let bottom_left = (top_left.0, top_left.1 + distance);
                let bottom_right = (top_right.0, top_right.1 + distance);
                // Add bottom left and right indices to the map of ones to look for
                bottom_lefts_and_rights.insert((bottom_left, bottom_right), false);
            }
        }

        // Count number of squares
        let num_squares = bottom_lefts_and_rights.values().filter(|x| **x).count();
        println!("Part 1 answer: {}", num_squares);
    } else {
        println!("Failed: Couldn't read input from file")
    }
}
