mod utils;

use utils::{read_input, to_list};

fn main() {
    
    let input = read_input("input/in-1-dusty-shed.txt");

    let numbers = to_list::<i32>(&input).unwrap();
    println!("{:?}", numbers);
}
