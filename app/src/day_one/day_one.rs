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
