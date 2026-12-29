enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChageColor(u8, u8, u8),
}

fn describe(message: &Message) -> String {
    match message {
        Message::Quit => String::from("end"),
        Message::Move { x, y } => format!("meve: ({x}, {y})"),
        Message::Write(text) => format!("write: {text}"),
        Message::ChageColor(r, g, b) => format!("color: {r} {g} {b}"),
    }
}

fn greet(name: Option<&str>) {
    let Some(name) = name else {
        println!("no name");
        return;
    };
    println!("hello, {name}!!");
}

fn classify(n: u32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 => "1 or 2",
        3..=9 => "3 to 9",
        n if n % 2 == 0 => "more 10 and divided",
        _ => "other",
    }
}

fn main() {
    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChageColor(255, 0, 0),
    ];

    for message in &messages {
        println!("{}", describe(message));
    }

    if let Message::Write(text) = &messages[2] {
        println!("length: {}", text.len());
    }

    greet(Some("Jumpei"));
    greet(None);

    for n in [0, 2, 5, 12, 13] {
        println!("{n}: {}", classify(n));
    }
}
