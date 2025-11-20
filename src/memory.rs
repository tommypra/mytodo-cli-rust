use std::{
    fs::{File, OpenOptions}, 
    io::{BufReader, Result}, 
    path::{Path},
    fs,
};
use serde_json;

use crate::model::QuestHub;

// fn get_working_dir(filename: &str) -> Result<PathBuf> {
//     let mut cwd = env::current_dir().unwrap();
//     cwd.push(filename);
//     Ok(cwd)
// }

fn open_or_create(path: impl AsRef<Path>) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;
    Ok(file)
}

pub fn load_memory(path: impl AsRef<Path>) -> Result<QuestHub> {
    // let json_file_path = get_working_dir("foo.json")?;
    let json_file = open_or_create(&path)?;
    let json_reader = BufReader::new(json_file);

    let quest_hub: QuestHub = serde_json::from_reader(json_reader).unwrap_or_default();

    Ok(quest_hub)
}

pub fn save_memory(path: impl AsRef<Path>, memory: &QuestHub) -> Result<()> {
    let json_output = serde_json::to_string_pretty(memory)?;
    fs::write(path, json_output)?;
    Ok(())
}