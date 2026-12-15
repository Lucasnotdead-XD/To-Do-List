use std::fs;
use std::io;

fn main() {
    let mut tasks_list: Vec<String> = Vec::new();
    println!("---To-Do-List---\n");

    loop {
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Enter something valid");
        let trimmed_input = input.trim().to_string();
        if trimmed_input == "q" {
            break;
        }
        if !trimmed_input.is_empty() {
            tasks_list.push(trimmed_input);
        }
    }
    let content = tasks_list.join("\n");
    fs::write("tasks.txt", content).expect("error");
}
