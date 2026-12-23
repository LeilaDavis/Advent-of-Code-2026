use std::{collections::HashMap, fs};

fn main() {
    // Read input from file
    if let Ok(input_string) = fs::read_to_string("day1.txt") {
        let input_iter = input_string.split('\n');
        // Hash map to hold number of times each ID appears
        let mut counts: HashMap<&str, i32> = HashMap::new();
        // Increment number of times current ID has appeared
        for item in input_iter {
            counts
                .entry(item)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
        }
        // Convert hash map to vector
        let mut ordered_counts = counts.iter().collect::<Vec<_>>();
        // Sort by count (asc) for part 2
        ordered_counts.sort_by_key(|entry| entry.1);
        let mut ordered_iter = ordered_counts.iter();

        // For part 1, use .rev() on ordered_iter and use the result of this to get desc order

        // Get first three IDs in list which will be those with the lowest count
        if let Some(first) = ordered_iter.next()
            && let Some(second) = ordered_iter.next()
            && let Some(third) = ordered_iter.next()
        {
            // Convert string IDs to integers
            if let Ok(num1) = first.0.parse::<i32>()
                && let Ok(num2) = second.0.parse::<i32>()
                && let Ok(num3) = third.0.parse::<i32>()
            {
                let answer = num1 * num2 * num3;
                println!("Answer: {}", answer);
            } else {
                println!("Failed: Top IDs were not valid numbers");
            }
        } else {
            println!("Failed: Not enough IDs to get top 3");
        }
    } else {
        println!("Failed: Couldn't open input file")
    }
}
