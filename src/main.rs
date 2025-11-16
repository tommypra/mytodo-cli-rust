use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "Todo App")]
#[command(version = "1.0.0")]
#[command(about = "As a reminder to keep doing awesome things every day", long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, value_name = "FILE", help = "Index number of todo items")]
    id: Option<u8>,
}

#[derive(Subcommand)]
enum Commands {
    Add { name: Vec<String> },
    Remove { id: u8 },
    List,
    Done { id: u8 },
    Undo { id: u8 },
    Clean,
}

fn main() {
    let args = Args::parse();

    match &args.command {
        Commands::Add { name } => {
            let todo_item = name.join(" ");
            println!("Add todo: {}", todo_item);
        }
        Commands::Remove { id } => {
            println!("Remove todo id: {}", id);
        }
        Commands::List => {
            println!("Show all todo list");
        }
        Commands::Done { id } => {
            println!("Todo item with id: {} completed! Well done. :)", id);
        }
        Commands::Undo { id } => {
            println!("Todo item with id: {} is undone...", id);
        }
        Commands::Clean => {
            println!("Clean all done items. Keep todo items");
        }
    }
}
