use chrono::{DateTime, Local};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let task = Task::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Task name: {}", task.name);
    println!("Task created: {}", task.created.format("%Y-%m-%d %H:%M"));
}

struct Task {
    name: String,
    created: DateTime<Local>,
}

impl Task {
    fn build(args: &[String]) -> Result<Task, &'static str> {
        if args.len() < 2 {
            return Err("not enough arguments");
        }
        let name = args[1].clone();
        let created = Local::now();

        Ok(Task { name, created })
    }
}
