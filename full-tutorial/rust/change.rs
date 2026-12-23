// `&mut` lends a value for changing.
fn add_token(tokens: &mut Vec<u32>, token: u32) {
    tokens.push(token);
}

fn main() {
    let mut tokens = vec![4, 12];
    add_token(&mut tokens, 30);
    println!("{tokens:?}");
}
