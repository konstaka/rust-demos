use std::io;

fn read_line_or_error() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Error: could not read line");
    return input;
}
fn main() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");

    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    let spaces = "   ";
    let spaces = spaces.len();
    println!("This many spaces: {spaces}");

    let a = [1, 2, 3, 4, 5];
    let elements = a.len();
    println!("This many array elements: {elements}");
    println!("First element: {}", a[0]);

    // Panics out when array out of bounds
    let n: usize = match read_line_or_error().trim().parse() {
        Ok(n) => n,
        Err(_n) => usize::MAX,
    };

    println!("Nth element: {}", a[n - 1]);
}
