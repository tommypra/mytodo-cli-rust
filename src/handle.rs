use chrono::prelude::*;
use std::collections::HashMap;
use std::io::Result;

use crate::cli::Commands;
use crate::display::{print_header, print_with_style};
use crate::model::{Priority, Quest, QuestHub};

pub fn handle_command(command: &Commands, quests: &mut QuestHub) -> Result<()> {
    let current_time = Local::now().date_naive().to_string();

    match command {
        Commands::Add { name } => {
            let todo_name: String = name.join(" ").trim().to_string();

            if todo_name.is_empty() {
                eprintln!("Error: quest should not be empty");
                std::process::exit(1);
            }

            let quest_item: Quest = Quest {
                name: todo_name,
                is_done: false,
                created_at: current_time,
                completed_at: None,
                priority: Priority::NORMAL,
            };

            quests.main.push(quest_item);
        }
        Commands::Remove { id } => {
            if let Some(ret_id) = quests
                .main
                .iter()
                .enumerate()
                .position(|(index, _)| id.to_owned() == index + 1)
            {
                quests.main.remove(ret_id);
            } else {
                println!("Quest ID not found!");
            }
        }
        Commands::List => {
            print_header(&current_time);
            for (i, q) in quests.main.iter().enumerate() {
                let quest_w_id = format!("{}. {}", i + 1, q.name);
                print_with_style(&quest_w_id, &q.priority, q.is_done);
            }
        }
        Commands::Done { id } => {
            if let Some(q) = quests.main.get_mut(*id - 1) {
                q.is_done = true;
                q.completed_at = Some(current_time);
            } else {
                println!("Quest ID not found!");
            }
        }

        Commands::Undo { id } => {
            if let Some(q) = quests.main.get_mut(*id - 1) {
                q.is_done = false;
            } else {
                println!("Quest ID not found!");
            }
        }
        Commands::Flush => {
            quests.main.retain(|q| {
                if q.is_done {
                    quests.archived.push(q.clone());
                    false
                } else {
                    true
                }
            });
            println!("Clean all done items. Keep todo items");
        }
        Commands::Urgent { id } => {
            if let Some(q) = quests.main.get_mut(*id - 1) {
                q.priority = Priority::URGENT
            };
        }
        Commands::Normal { id } => {
            if let Some(q) = quests.main.get_mut(*id - 1) {
                q.priority = Priority::NORMAL
            };
        }
        Commands::Archive => {
            let mut quest_map: HashMap<String, Vec<String>> = HashMap::new();

            for q in quests.archived.iter() {
                if let Some(completed) = q.completed_at.as_ref() {
                    quest_map
                        .entry(completed.clone())
                        .or_insert_with(Vec::new)
                        .push(q.name.clone());
                }
            }

            let mut dates: Vec<&String> = quest_map.keys().collect();

            dates.sort();

            for date in dates {
                println!("📅 {}", date);
                if let Some(tasks) = quest_map.get(date) {
                    for task in tasks {
                        println!("  - {}", task);
                    }
                }
            }
        }
    }

    Ok(())
}

