use std::fs;

pub fn read_input(path: &str) -> String {
    let inputContent = fs::read_to_string(path)
        .expect("Should have read file");

    return inputContent;
}
