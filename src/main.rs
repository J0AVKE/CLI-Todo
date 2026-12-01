use clap::Parser;
mod note;
use note::Data;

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
}