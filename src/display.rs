use colored::Colorize;
use crate::model::Priority;

pub fn print_with_style(msg: &str, priority: &Priority, is_done: bool) {
    // let mut s = msg.normal();

    let mut s = match priority {
        Priority::NORMAL => msg.yellow().bold(),
        Priority::URGENT => msg.red().bold(),
    };

    if is_done {
        s = s.strikethrough();
    }

    println!("{}", s);
}

pub fn print_header(current_time: &str) {
    println!("{}", format!("===========================").bold());
    println!("{}", format!("Today's Quests - {}", current_time).bold());
    println!("{}", format!("---------------------------").bold());
}