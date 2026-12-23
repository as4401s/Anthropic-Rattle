// One owner at a time, and borrowing.
fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn main() {
    let prompt = String::from("explain proofs simply");
    let words = count_words(&prompt); // lend it, keep it
    let moved = prompt;               // now `moved` owns the text
    println!("{words} words: {moved}");
}
