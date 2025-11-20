use chrono::{format, prelude::*};

use clap::{Parser, Subcommand};
use colored::Colorize;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Error, Result, Write},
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
    Urgent {id: usize},
    Normal {id: usize},
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Quest {
    created_at: String,
    name: String,
    is_done: bool,
    completed_at: Option<String>,
    priority: Priority,
}

#[derive(Debug, Deserialize, Serialize, Default)]
struct QuestStorage {
    main: Vec<Quest>,
    archived: Vec<Quest>,
}

#[derive(Debug, Deserialize, Serialize)]
enum Status {
    OnGoing,
    Completed,
    Archived,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
enum Priority {
    URGENT,
    NORMAL,
}

fn print_with_style(msg: &str, priority: &Priority, is_done: bool) {
    // let mut s = msg.normal();

    let mut s = match priority {
        Priority::NORMAL => msg.green(),
        Priority::URGENT => msg.red(),
    };

    if is_done {
        s = s.strikethrough();
    }

    println!("{}", s);
}

fn open_or_create(path: &Path) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;
    Ok(file)
}

fn open_and_parse(path: &Path) -> Result<String> {
    let file = fs::read_to_string(path)?;
    Ok(file)
}

fn get_working_dir(filename: &str) -> Result<PathBuf> {
    let mut cwd = env::current_dir().unwrap();
    cwd.push(filename);
    Ok(cwd)
}

fn write_json(json_path: PathBuf, all_quest: &QuestStorage) -> Result<()> {
    let pretty_json = serde_json::to_string_pretty(all_quest)?;
    fs::write(json_path, &pretty_json)?;
    Ok(())
}

fn create_dummy_json(filepath: &PathBuf) -> Result<()> {
    let mut main_quests: Vec<Quest> = vec![
        Quest {
            name: "Makan nasi".to_string(),
            is_done: false,
            created_at: "2025-11-18".to_string(),
            completed_at: None,
            priority: Priority::NORMAL,
        },
        Quest {
            name: "Mandi pagi".to_string(),
            is_done: false,
            created_at: "2025-11-12".to_string(),
            completed_at: None,
            priority: Priority::NORMAL,
        },
        Quest {
            name: "Gym".to_string(),
            is_done: false,
            created_at: "2025-11-19".to_string(),
            completed_at: None,
            priority: Priority::NORMAL,
        },
        Quest {
            name: "Tidur siang".to_string(),
            is_done: false,
            created_at: String::from("2025-11-17"),
            completed_at: None,
            priority: Priority::NORMAL,
        },
    ];

    let mut completed_quests = vec![
        Quest {
            name: "Beli baju baru".to_string(),
            is_done: true,
            created_at: String::from("2025-11-15"),
            completed_at: None,
            priority: Priority::NORMAL,
        },
        Quest {
            name: "Antar encui".to_string(),
            is_done: true,
            created_at: String::from("2025-11-16"),
            completed_at: None,
            priority: Priority::NORMAL,
        },
    ];

    let quest_storage = QuestStorage {
        main: main_quests,
        archived: completed_quests,
    };

    let json_output = serde_json::to_string(&quest_storage)?;
    fs::write(&filepath, &json_output)?;

    Ok(())
}

fn main() -> Result<()> {
    // Initialize directory for JSON file
    let json_path = get_working_dir("foo.json")?;

    // create_dummy_json(&json_path)?;

    // Create or open JSON file
    let file = open_or_create(&json_path)?;

    // Deserialize JSON to struct
    let read_json: QuestStorage = serde_json::from_reader(&file)?;

    
    // Parse arguments
    let args = Args::parse();
    let current_time = Local::now().date_naive().to_string();

    let mut main_quests: Vec<Quest> = read_json.main;
    let mut archieved_quests: Vec<Quest> = read_json.archived;

    match &args.command {
        Commands::Add { name } => {
            let todo_name: String = name.join(" ");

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
            println!("==========================");
            println!("Today's Task - {}", current_time);
            println!("--------------------------");
            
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
                    archieved_quests.push(q.clone());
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
    }

    let quest_storage: QuestStorage = QuestStorage {
        main: main_quests,
        archived: archieved_quests,
    };

    // Ready to write the quests into JSON file
    write_json(json_path, &quest_storage)?;

    Ok(())
}