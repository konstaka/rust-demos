use utils::read_line_or_error;

fn main() {
    println!("Welcome to fizzbuzz. Enter a number:");

    let number: u32 = read_line_or_error()
        .trim()
        .parse()
        .expect("That's not a number...");

    if number % 3 == 0 {
        print!("fizz")
    }
    if number % 5 == 0 {
        print!("buzz")
    }
    println!();
}
