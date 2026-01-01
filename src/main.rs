use clap::Parser;
use quest::{
    cli::Args,
    handle::handle_command,
    memory::{load_memory, save_memory},
    model::QuestHub,
};
use std::io::Result;

fn main() -> Result<()> {
    let mut quest_hub: QuestHub = load_memory("quests.json".to_string())?;

    let args = Args::parse();

    handle_command(&args.command, &mut quest_hub)?;

    // Ready to write the quests into JSON file
    save_memory("quests.json".to_string(), &quest_hub)?;

    Ok(())
}

