use chrono::Local;
use colored::Colorize;

fn main() {
    let now = Local::now();
    let timestamp = now.format("%Y-%m-%d %H:%M:%S");
    
    println!("{} - {}", 
        "Hello World".bright_green().bold(),
        timestamp.to_string().cyan()
    );
}
