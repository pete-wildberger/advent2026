mod day_one;
use day_one::find_most_common;
use std::env;
use utils_lib::files::read_file;

// day_one
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::current_dir()?.join("./files/day_one.txt");
    let contents = read_file(path.to_str().ok_or("Path is not valid UTF-8")?)?;
    let result = find_most_common(&contents);
    println!("{}", result); // Prints: hello, world
    Ok(())
}
