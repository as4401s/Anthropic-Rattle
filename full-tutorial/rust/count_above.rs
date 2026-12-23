// A loop, and its invariant printed at every step.
fn count_above(readings: &[u32], limit: u32) -> usize {
    let mut count = 0;
    for &x in readings {
        if x > limit {
            count += 1;
        }
    }
    count
}

fn main() {
    let readings = [4, 12, 30];
    let limit = 10;
    let mut count = 0;
    for done in 0..=readings.len() {
        let left = &readings[done..];
        let still = count_above(left, limit);
        println!("count {count} + still above {still} = {}   left: {left:?}", count + still);
        if done < readings.len() && readings[done] > limit {
            count += 1;
        }
    }
    println!("count_above returns {}", count_above(&readings, limit));
}
