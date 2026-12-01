use std::error::Error;

pub fn structure_data(contents: &str) -> Vec<(&str, i32)> {
    let mut result: Vec<(&str, i32)> = Vec::new();
    for line in contents.lines() {
        let (direction, count) = line.split_at(1);
        result.push((direction, count.parse::<i32>().unwrap()))
    }
    return result;
}

fn handle_num_range(num: &i32) -> i32 {
    if *num > 99 {
        let res: i32 = num - 100;
        return res;
    }
    if *num < 0 {
        let res: i32 = 100 + num;
        return res;
    }
    return *num;
}

fn handle_dial(state: i32, turn: (&str, i32)) -> Result<i32, Box<dyn Error>> {
    let (direction, count): (&str, i32) = turn;

    // Calculate the next state based on the direction.
    let next_state = match direction {
        "L" => state - count,
        "R" => state + count,
        // If the direction is unsupported, we return the custom error immediately.
        _ => return Err(format!("Unsupported input format: '{}'", direction).into()),
    };

    // The state is valid, so calculate the final, wrapped state.
    let final_state = handle_num_range(&next_state);

    // Convert the final i32 state into the required String format.
    Ok(final_state)
}

pub fn get_password(data: Vec<(&str, i32)>, start: i32) -> Result<i32, Box<dyn std::error::Error>> {
    let mut current_state = start;
    let mut zeroes = 0;

    for (direction, count) in data {
        // Use the '?' operator to handle potential errors from handle_dial
        let next_state = handle_dial(current_state, (direction, count))?;

        if next_state % 100 == 0 {
            zeroes += 1;
        }
        current_state = next_state;
    }

    // We return the final count (zeroes) wrapped in Ok()
    Ok(zeroes)
}
