use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "Quest Tracker CLI App")]
#[command(version = "1.0.0")]
#[command(author = "Tommy Pratama")]
#[command(about = "As a reminder to keep doing awesome things every day", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add new quest to quest hub
    Add {
        #[arg(value_delimiter = ' ', value_parser, num_args = 1..)] 
        name: Vec<String> 
    },
    /// Remove quest <ID> from quest hub
    Remove { id: usize },
    /// Show all active quests in quest hub
    List,
    /// Mark quest <ID> status as 'done'
    Done { id: usize },
    /// Undo quest <ID> status to 'to do'
    Undo { id: usize },
    /// Flush all done items to archived quests
    Flush,
    /// Set quest item with <ID> to urgent priority
    Urgent {id: usize},
    /// Set quest item with <ID> to normal priority
    Normal {id: usize},
    /// Show all archive quests grouped by completed date
    Archive,
}