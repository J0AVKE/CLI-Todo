//use std::{fs, io::Read}
use clap::{Parser};
mod note;
use note::Data;
mod storage;
use storage::{json_create, search, listing_all_notes};

use crate::storage::delete;


#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    add: Option<String>,

    #[arg(short, long)]
    notes: Option<String>,

    #[arg(short, long)]
    search: Option<String>,

    #[arg(short, long)]
    list: bool,

    #[arg(short, long)]
    delete: Option<String>
}

fn main() {
    let args = Args::parse();
    
    let path: &str  = "data/saved_notes.json";
    // let file_exists = file_check(&path);
    
    if let (Some(title), Some(body)) = (args.add, args.notes){
        let my_notes = Data::new(title, body);
        let content = json_create(&path, my_notes);

        std::fs::write(&path, content).unwrap();
    }
    if args.list {
        listing_all_notes(&path);
    }
    if let Some(name) = args.search {
        search(&path, name);
    }

    if let Some(title) = args.delete{
        delete(&path, &title);
    }
}