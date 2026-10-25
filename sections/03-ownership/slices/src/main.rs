fn main() {
    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..];
    println!("{hello} / {world}");

    println!("{}", first_word(&s));
    println!("{}", first_word("rust language"));

    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    println!("{:?}", slice);
}

fn first_word(s: &str) -> &str {
    for (i, c) in s.char_indices() {
        if c == ' ' {
            return &s[..i];
        }
    }
    s
}
