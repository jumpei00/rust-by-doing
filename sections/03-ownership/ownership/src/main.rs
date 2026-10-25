fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("{s1} length is {len}");

    let mut s2 = String::from("hello");
    change(&mut s2);
    println!("s2 = {s2}");
}

fn calculate_length(s: &str) -> usize {
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
