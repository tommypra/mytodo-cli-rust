use clap::{Parser};
use chrono::{prelude::*};
use std::{
    io::{Result},
};
use quest::{
    cli::{Args, Commands}, 
    display::{print_header, print_with_style}, 
    memory::{load_memory, save_memory}, 
    model::{Priority, Quest, QuestHub}
    };

fn main() -> Result<()> {
    let quest_hub = load_memory("foo.json".to_string())?;

    let args = Args::parse();
    let current_time = Local::now().date_naive().to_string();

    let mut main_quests: Vec<Quest> = quest_hub.main;
    let mut archived_quests: Vec<Quest> = quest_hub.archived;

    match &args.command {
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

            main_quests.push(quest_item);
        }
        Commands::Remove { id } => {
            if let Some(ret_id) = main_quests
                .iter()
                .enumerate()
                .position(|(index, _)| id.to_owned() == index + 1)
            {
                main_quests.remove(ret_id);
            } else {
                println!("Quest ID not found!");
            }
        }
        Commands::List => {
            print_header(&current_time);            
            for (i, task) in main_quests.iter().enumerate() {
                let quest_w_id = format!("{}. {}", i + 1, task.name);
                print_with_style(&quest_w_id, &task.priority, task.is_done);
            }
        }
        Commands::Done { id } => {
            println!("Todo item with id: {} completed! Well done. :)", id);
            if let Some(task) = main_quests.get_mut(*id - 1) {
                task.is_done = true;
            }
        }

        Commands::Undo { id } => {
            println!("Todo item with id: {} is undone...", id);
            if let Some(task) = main_quests.get_mut(*id - 1) {
                task.is_done = false;
            }
        }
        Commands::Flush => {
            main_quests.retain(|q| {
                if q.is_done {
                    archived_quests.push(q.clone());
                    false
                } else {
                    true
                }
            });
            println!("Clean all done items. Keep todo items");
        }
        Commands::Urgent{id} => {
            if let Some(q) = main_quests.get_mut(*id - 1) {
                q.priority = Priority::URGENT
            };
        }
        Commands::Normal { id } => {
            if let Some(q) = main_quests.get_mut(*id -1) {
                q.priority = Priority::NORMAL
            };
        }
        Commands::Archive => {
            todo!("To show all archived quests");
        }
    }

    let quest_storage: QuestHub = QuestHub {
        main: main_quests,
        archived: archived_quests,
    };

    // Ready to write the quests into JSON file
    save_memory("foo.json".to_string(), &quest_storage)?;

    Ok(())
}