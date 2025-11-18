use chrono::prelude::*;

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

use std::{
    env,
    fs::{self, File},
    io::{BufWriter, Error, Write},
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(name = "Quest Tracker CLI App")]
#[command(version = "1.0.0")]
#[command(author = "Tommy Pratama")]
#[command(about = "As a reminder to keep doing awesome things every day", long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, value_name = "URGENT", help = "Urgent task flag")]
    urgent: Option<u8>,
}

#[derive(Subcommand)]
enum Commands {
    Add { name: Vec<String> },
    Remove { id: usize },
    List,
    Done { id: usize },
    Undo { id: usize },
    Flush,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Quest {
    created_at: String,
    name: String,
    is_done: bool,
    completed_at: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct QuestHub {
    category: Categories,
    quest: Quest,
}

#[derive(Debug, Deserialize, Serialize)]
enum Categories {
    MAIN,
    COMPLETED,
}

#[derive(Debug, Deserialize, Serialize)]
enum Status {
    OnGoing,
    Completed,
    Archived,
}

enum Priority {
    URGENT,
    NORMAL,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();

    let current_time = Local::now().date_naive().to_string();
    // Check if the file exists
    let mut cwd = env::current_dir().unwrap();
    let filename = "quest.json".to_string();
    cwd.push(filename);
    let file = File::create(&cwd)?;
    let mut writer = BufWriter::new(file);

    let mut main_quests: Vec<Quest> = vec![
        Quest {
            name: "Makan nasi".to_string(),
            is_done: false,
            created_at: "2025-11-18".to_string(),
            completed_at: None,
        },
        Quest {
            name: "Mandi pagi".to_string(),
            is_done: false,
            created_at: "2025-11-12".to_string(),
            completed_at: None,
        },
        Quest {
            name: "Gym".to_string(),
            is_done: false,
            created_at: "2025-11-19".to_string(),
            completed_at: None,
        },
        Quest {
            name: "Tidur siang".to_string(),
            is_done: false,
            created_at: String::from("2025-11-17"),
            completed_at: None,
        },
    ];

    let mut completed_quests = vec![
        Quest {
            name: "Beli baju baru".to_string(),
            is_done: true,
            created_at: String::from("2025-11-15"),
            completed_at: None,
        },
        Quest {
            name: "Antar encui".to_string(),
            is_done: true,
            created_at: String::from("2025-11-16"),
            completed_at: None,
        },
    ];

    match &args.command {
        Commands::Add { name } => {
            let todo_name: String = name.join(" ");

            let quest_item: Quest = Quest {
                name: todo_name,
                is_done: false,
                created_at: current_time,
                completed_at: None,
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
            println!("Today's Task - {}", current_time);

            for (i, task) in main_quests.iter().enumerate() {
                println!("{}. {}", i + 1, task.name);
            }
        }
        Commands::Done { id } => {
            println!("Todo item with id: {} completed! Well done. :)", id);
            if let Some(task) = main_quests.get_mut(*id) {
                task.is_done = true;
            }
        }
        Commands::Undo { id } => {
            println!("Todo item with id: {} is undone...", id);
            if let Some(task) = main_quests.get_mut(*id) {
                task.is_done = false;
            }
        }
        Commands::Flush => {
            main_quests.retain(|q| {
                if q.is_done {
                    completed_quests.push(q.clone());
                    false
                } else {
                    true
                }
            });
            println!("Clean all done items. Keep todo items");
        }
    }

    // Ready to write the quests into JSON file
    let mut quest_hubs: Vec<QuestHub> = Vec::new();

    for q in main_quests.into_iter() {
        quest_hubs.push(QuestHub {
            category: Categories::MAIN,
            quest: q,
        });
    }

    for q in completed_quests.into_iter() {
        quest_hubs.push(QuestHub {
            category: Categories::COMPLETED,
            quest: q,
        });
    }
    let quest_json = serde_json::to_string(&quest_hubs)?;

    serde_json::to_writer_pretty(writer, &quest_json)?;
    Ok(())
}
