//use std::{fs, io::Read}
use clap::Parser;
mod note;
use note::Data;
mod storage;
use storage::{file_check, json_create};


#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    add: String,

    #[arg(short, long)]
    notes:String
}

fn main() {
    let args = Args::parse();
    let my_notes = Data::new(args.add, args.notes);
    
    println!("Title: {}", my_notes.title);
    println!("Note: {}", my_notes.body);

    let serialized = serde_json::to_string_pretty(&my_notes).unwrap();
    println!("Serialized: {}",serialized);

    let path: &str  = "data/saved_notes.json";
    let file_exists = file_check(&path);
    if file_exists {
        println!("The file already exists!");
    }
    else {
        json_create(path, serialized);
    }
}