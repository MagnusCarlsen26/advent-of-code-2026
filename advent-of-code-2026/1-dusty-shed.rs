mod utils;

use std::collections::HashMap;
use utils::{read_input, to_list};

fn main() {
    
    let input = read_input("input/in-1-dusty-shed.txt");

    let numbers = to_list::<i32>(&input).unwrap();


    let mut obj = HashMap::new();

    for number in &numbers{
        *obj.entry(number).or_insert(0) += 1;
    }

let mut sorted: Vec<_> = obj.iter().collect();

sorted.sort_unstable_by(|a, b| b.1.cmp(a.1));

let top_3: Vec<_> = sorted
    .into_iter()
    .take(3)
    .map(|(key, _)| key)
    .collect();

let answer = **top_3[0] * **top_3[1] * **top_3[2];
    println!("{:?}", answer);

}
