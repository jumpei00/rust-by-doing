#[derive(Debug)]
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

struct Point(i32, i32);

fn build_user(email: String, username: String) -> User {
    User {
        username,
        email,
        active: true,
        sign_in_count: 1,
    }
}

fn main() {
    let mut user1 = build_user(String::from("a@example.com"), String::from("alice"));
    user1.email = String::from("alice@example.com");
    println!("{:?}", user1);
    println!("{:#?}", user1);

    let user2 = User {
        email: String::from("b@example.com"),
        ..user1
    };
    println!("user2.username = {}", user2.email);
    println!("user1.email = {}", user1.email);

    let origin = Point(0, 0);
    println!("({}, {})", origin.0, origin.1);
}
