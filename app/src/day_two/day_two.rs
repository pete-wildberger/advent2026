use indexmap::IndexMap;
use std::collections::HashMap;

// part one
pub fn walk_program(data: &str) -> Result<i32, String> {
    let instructions = group_instructions(data);
    println!("{instructions}");
    let order_vec = vec![('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)];
    let order: HashMap<_, _> = order_vec.iter().map(|&(k, v)| (k, v)).collect();
    let matrix = get_distance_table(&order_vec);
    let mut result = ('r', 0);
    for c in instructions.chars() {
        if c.is_whitespace() {
            break;
        }
        result = get_result(result, c, &order, &matrix)?;
    }
    let (_, distance) = result;
    return Ok(distance);
}

fn get_result(
    current: (char, i32),
    c: char,
    order: &HashMap<char, i32>,
    distance_matrix: &[[i32; 6]; 6],
) -> Result<(char, i32), String> {
    let (current_position, current_distance) = current;
    if current_position == c {
        let next_distance = current_distance + 6;
        return Ok((current_position, next_distance));
    }

    if let (Some(curr_ref), Some(next_ref)) = (order.get(&current_position), order.get(&c)) {
        let curr = *curr_ref;
        let next = *next_ref;
        let distance: i32 = distance_matrix[curr as usize][next as usize];
        return Ok((c, current_distance + distance));
    } else {
        return Err(String::from("Panic"));
    }
}

fn get_distance_table(order: &Vec<(char, i32)>) -> [[i32; 6]; 6] {
    let mut table = [[0; 6]; 6];
    let mut index = 0;
    for (_, dis) in order {
        for i in 0..6 {
            let val = i as i32 - dis;
            table[index][i] = if val <= 0 { 6 + val } else { val }
        }
        index = index + 1;
    }
    return table;
}

fn group_instructions(data: &str) -> String {
    let order_vec = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    let mut groups: IndexMap<char, usize> = IndexMap::new();
    for ch in data.chars() {
        *groups.entry(ch).or_insert(0) += 1;
    }
    let mut result = String::from("");
    for it in &order_vec {
        if let Some(count) = groups.get(it) {
            let group_str: String = std::iter::repeat(it).take(*count).collect();
            result.push_str(&group_str);
        };
    }
    return result;
}

// AI refactor
// use indexmap::IndexMap;
// use std::collections::HashMap;
//
// // part one
// pub fn walk_program(data: &str) -> Result<i32, String> {
//     let instructions = group_instructions(data);
//     // The original implementation included a println!("{instructions}"); which is removed for library cleanliness.
//     let order_vec = vec![('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)];
//     let order: HashMap<char, i32> = order_vec.iter().map(|&(k, v)| (k, v)).collect();
//     let matrix = get_distance_table(&order_vec);
//
//     let mut result = ('r', 0);
//     for c in instructions.chars() {
//         if c.is_whitespace() {
//             break;
//         }
//         result = get_result(result, c, &order, &matrix)?;
//     }
//
//     // Extract and return the final distance value
//     Ok(result.1)
// }
//
// fn get_result(
//     current_state: (char, i32),
//     next_char: char,
//     order: &HashMap<char, i32>,
//     distance_matrix: &[[i32; 6]; 6],
// ) -> Result<(char, i32), String> {
//     let (current_color, current_distance) = current_state;
//
//     // If the color is the same, the distance increases by 6
//     if current_color == next_char {
//         return Ok((current_color, current_distance + 6));
//     }
//
//     // Look up the required colors and calculate the distance
//     let next_ref = order.get(&next_char)
//         .ok_or_else(|| String::from("Unknown target color"))?;
//     let current_ref = order.get(&current_color)
//         .ok_or_else(|| String::from("Unknown current color"))?;
//
//     // Access the pre-calculated distance matrix using the color indices
//     let distance = distance_matrix[current_ref as usize][*next_ref as usize];
//
//     Ok((next_char, current_distance + distance))
// }
//
// const MATRIX_SIZE: usize = 6;
//
// fn get_distance_table(order: &Vec<(char, i32)>) -> [[i32; MATRIX_SIZE]; MATRIX_SIZE] {
//     let mut table = [[0; MATRIX_SIZE]; MATRIX_SIZE];
//     for (index, (_, dis)) in order.iter().enumerate() {
//         for i in 0..MATRIX_SIZE {
//             // Logic preservation: calculate distance based on puzzle rules
//             let value = i as i32 - dis;
//             table[index][i] = if value <= 0 { MATRIX_SIZE as i32 + value } else { value };
//         }
//     }
//     table
// }
//
// fn group_instructions(data: &str) -> String {
//     let order_vec = vec!['r', 'v', 'b', 'g', 'y', 'o'];
//     let mut groups: IndexMap<char, usize> = IndexMap::new();
//
//     // Count occurrences of each color
//     for ch in data.chars() {
//         if order_vec.contains(&ch) {
//             *groups.entry(ch).or_insert(0) += 1;
//         }
//     }
//
//     // Build the sequence string based on the predefined color order
//     order_vec.into_iter()
//         .filter_map(|it| groups.get(&it).map(|count| std::iter::repeat(it).take(*count).collect::<String>()))
//         .collect::<Vec<String>>()
//         .join("")
// }
