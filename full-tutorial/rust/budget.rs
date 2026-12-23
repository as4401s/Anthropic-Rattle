// How many new tokens may a model write, when its window has a limit?
fn new_tokens(prompt: u32, wanted: u32, limit: u32) -> u32 {
    let room = limit - prompt;
    if wanted < room { wanted } else { room }
}

fn main() {
    println!("{}", new_tokens(1000, 500, 4096));
    println!("{}", new_tokens(4000, 500, 4096));
    println!("{}", new_tokens(5000, 500, 4096));
}
