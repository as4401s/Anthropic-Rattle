// A u8 holds 0 to 255. What is 200 + 100?
fn add(a: u8, b: u8) -> u8 {
    a + b
}

fn main() {
    let a: u8 = std::env::args().nth(1).unwrap().parse().unwrap();
    let b: u8 = std::env::args().nth(2).unwrap().parse().unwrap();
    println!("{a} + {b} = {}", add(a, b));
}
