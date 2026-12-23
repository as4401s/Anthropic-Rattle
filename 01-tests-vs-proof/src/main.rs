// Tests check a few inputs. This program shows how few that is.
//
// What it does: counts how many pairs of inputs the function `max` has,
//               how many of them three tests look at, and then checks every pair.
// What it needs: Rust and Cargo.
// Run it with:  cargo run --release

/// Returns the larger of two small numbers. A `u8` holds 0 to 255.
fn max(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}

/// The promise we want: the result is one of the inputs, and at least as large as both.
fn keeps_promise(x: u8, y: u8, result: u8) -> bool {
    (result == x || result == y) && result >= x && result >= y
}

fn main() {
    // Three ordinary tests: each one looks at a single pair.
    let tests = [(20, 180), (200, 60), (128, 128)];
    let passed = tests.iter().filter(|&&(x, y)| keeps_promise(x, y, max(x, y))).count();

    // All the pairs: 256 choices for x, and 256 choices for y.
    let mut pairs = 0u32;
    let mut kept = 0u32;
    for x in 0..=255u8 {
        for y in 0..=255u8 {
            pairs += 1;
            if keeps_promise(x, y, max(x, y)) {
                kept += 1;
            }
        }
    }

    println!("tests passed: {passed} of {}", tests.len());
    println!("pairs in total: {pairs}");
    println!("share the tests cover: {:.3} %", 100.0 * tests.len() as f64 / pairs as f64);
    println!("pairs that keep the promise: {kept} of {pairs}");
}
