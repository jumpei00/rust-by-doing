#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

fn main() {
    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 0, 0),
    ];

    for message in &messages {
        println!("{message:?}");
    }

    let ok = divide(10.0, 4.0);
    let ng = divide(1.0, 0.0);

    println!("{ok:?} {ng:?}");
    println!("is_some: {} {}", ok.is_some(), ng.is_some());
    println!("unwrap_or: {} {}", ok.unwrap_or(0.0), ng.unwrap_or(0.0));
}
