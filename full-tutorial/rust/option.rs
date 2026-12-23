// An enum with data, and `match`.
fn first_above(readings: &[u32], limit: u32) -> Option<u32> {
    for &x in readings {
        if x > limit {
            return Some(x);
        }
    }
    None
}

fn main() {
    match first_above(&[4, 12, 30], 10) {
        Some(x) => println!("found {x}"),
        None => println!("nothing above the limit"),
    }
}
