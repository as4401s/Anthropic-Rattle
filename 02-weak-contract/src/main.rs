// A proof is only as good as the promise it proves.
//
// What it does: compares a weak promise with a full one, on every pair of inputs.
//               The function `always_255` keeps the weak promise and gives useless answers.
// What it needs: Rust and Cargo.
// Run it with:  cargo run --release

/// The function we want.
fn max(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}

/// Weak promise: "the result is at least x".
fn weak(x: u8, _y: u8, result: u8) -> bool {
    result >= x
}

/// A useless function: it ignores its inputs.
fn always_255(_x: u8, _y: u8) -> u8 {
    255
}

/// Full promise: "the result equals the larger of x and y".
fn full(x: u8, y: u8, result: u8) -> bool {
    result == if x < y { y } else { x }
}

/// Counts the pairs, out of all 65,536, for which `f` keeps `promise`.
fn count(f: fn(u8, u8) -> u8, promise: fn(u8, u8, u8) -> bool) -> u32 {
    let mut kept = 0;
    for x in 0..=255u8 {
        for y in 0..=255u8 {
            if promise(x, y, f(x, y)) {
                kept += 1;
            }
        }
    }
    kept
}

fn main() {
    println!("weak promise, max:        {:>5} of 65536 pairs", count(max, weak));
    println!("weak promise, always_255: {:>5} of 65536 pairs", count(always_255, weak));
    println!("full promise, max:        {:>5} of 65536 pairs", count(max, full));
    println!("full promise, always_255: {:>5} of 65536 pairs", count(always_255, full));
}
