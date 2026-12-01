//use std::{fs, io::Read}
use clap::Parser;
mod note;
use note::Data;
mod storage;
use storage::{file_check, json_create, search};


#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    add: Option<String>,

    #[arg(short, long)]
    notes: Option<String>,

    #[arg(short, long)]
    search: Option<String>
}

fn main() {
    let args = Args::parse();
    
    let path: &str  = "data/saved_notes.json";
    let file_exists = file_check(&path);
    
    if let (Some(title), Some(body)) = (args.add, args.notes){
        let my_notes = Data::new(title, body);
        let serialized = serde_json::to_string_pretty(&my_notes).unwrap();
        if file_exists {
            println!("The file already exists!");
        }
        else {
            json_create(&path, serialized);
        }
    }
    if let Some(name) = args.search {
        search(&path, name);
    }
}