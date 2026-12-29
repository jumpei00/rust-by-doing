#[derive(Clone, Copy)]
enum Status {
    Todo,
    Done,
}

struct Task {
    id: u32,
    title: String,
    status: Status,
}

struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskList {
    fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, title: &str) {
        self.tasks.push(Task {
            id: self.next_id,
            title: String::from(title),
            status: Status::Todo,
        });
        self.next_id += 1
    }

    fn find(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|&task| task.id == id)
    }

    fn complete(&mut self, id: u32) -> bool {
        for task in &mut self.tasks {
            if task.id == id {
                task.status = Status::Done;
                return true;
            }
        }
        false
    }
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Todo => "[ ]",
        Status::Done => "[x]",
    }
}

fn main() {
    let mut list = TaskList::new();
    list.add("所有権を復習");
    list.add("enumを写経する");

    println!("complete(1) = {}", list.complete(1));
    println!("complete(99) = {}", list.complete(99));

    for task in &list.tasks {
        println!("{} {} {}", label(task.status), task.id, task.title);
    }

    match list.find(2) {
        Some(task) => println!("見つかった: {}", task.title),
        None => println!("見つからない"),
    }
}
