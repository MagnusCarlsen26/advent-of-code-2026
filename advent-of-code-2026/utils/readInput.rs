use std::env;
use std::fs;

pub fn readInput(path: &str) -> String {
    let inputContent = fs::read_to_string(path)
        .expect("Should have read file");

    return inputContent;
}
