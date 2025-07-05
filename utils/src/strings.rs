use std::io;

pub fn read_line_or_error() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Error: could not read line");
    return input;
}
