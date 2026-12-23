// The middle of two positions, two ways, as 32-bit numbers.
fn middle_wraps(low: u32, high: u32) -> u32 {
    low.wrapping_add(high) / 2
}

fn middle_safe(low: u32, high: u32) -> u32 {
    low + (high - low) / 2
}

fn main() {
    let (low, high) = (2_147_483_648, 2_147_483_648);
    println!("low and high:  {low}");
    println!("(low + high) / 2 gives       {}", middle_wraps(low, high));
    println!("low + (high - low) / 2 gives {}", middle_safe(low, high));
}
