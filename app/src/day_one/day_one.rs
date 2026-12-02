use std::collections::HashMap;

pub fn find_most_common(list: &str) -> i64 {
    let mut store: HashMap<&str, i32> = HashMap::new();
    for line in list.lines() {
        store
            .entry(&line)
            .and_modify(|counter| *counter += 1)
            .or_insert(0);
    }
    let mut store_vec: Vec<_> = store.into_iter().collect();
    store_vec.sort_by(|a, b| b.1.cmp(&a.1));
    // let slice = &store_vec[0..3];
    let slice = &store_vec[store_vec.len() - 3..];
    let result: i64 = slice
        .iter()
        .map(|(k, _)| k.parse::<i64>().unwrap())
        .fold(1, |acc, x| acc * x);
    return result;
}

// suggested refactor:
// use std::collections::HashMap;

// Calculates the product of the top three most frequently occurring numbers
// found in the input string.
//
// The function returns a Result to handle cases where lines cannot be parsed as i64.
fn calculate_product_of_top_three(list: &str) -> Result<i64, String> {
    let mut store: HashMap<&str, i32> = HashMap::new();

    // 1. Count frequencies (O(N))
    for line in list.lines() {
        // The original logic counted the frequency of the line/item.
        store
            .entry(line)
            .and_modify(|counter| *counter += 1)
            .or_insert(0);
    }

    // Convert HashMap into a sortable Vec of (key, count) tuples.
    let mut store_vec: Vec<(&str, i32)> = store.into_iter().collect();

    // 2. Sort by count descending (O(N log N)). This is the performance bottleneck
    // but keeps the current structure.
    store_vec.sort_by(|a, b| b.1.cmp(&a.1));

    // 3. Select the top three items (or fewer if the input is small).
    // We use the slicing logic from the original implementation.
    let slice = &store_vec[store_vec.len().saturating_sub(3)..];

    // 4. Calculate the product of the keys (which are expected to be numbers).
    let mut product = 1;
    for (k, _) in slice.iter() {
        match k.parse::<i64>() {
            Ok(num) => {
                product *= num;
            }
            // CRITICAL FIX: Handle non-numeric lines instead of panicking.
            Err(_) => {
                return Err(format!("The line '{}' is not a valid integer and cannot be used in the product calculation.", k));
            }
        }
    }

    Ok(product)
}
