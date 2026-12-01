use serde_json::{Value, json};
use crate::note::Data;

pub fn _file_check(path: &str) -> bool{
    std::fs::metadata(&path).is_ok()
}

pub fn json_create(path: &str, new_notes: Data) -> String{

    let mut notes: Vec<Data> = match std::fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| Vec::new()),
        Err(_) => Vec::new(),
    };

    notes.push(new_notes);

    let serialize = serde_json::to_string_pretty(&notes).unwrap();

    serialize
    // std::fs::write(path, content).unwrap();
}

pub fn search(path: &str, input: String) {
    let text = std::fs::read_to_string(path).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();

    // match json.get(input) {
    //     Some(v) => println!("{}", v),
    //     None => println!("No key like that is available")
    // }
    if let Some(items) = json.as_array(){
        for item in items {
            if item.get("title") == Some(&json!(input)) {
                println!("Found");

                match item.get("body") {
                    Some(v) => println!("Body:\n{}", v),
                    None => println!("Nothing noted")
                }
            }
        }
    }
}

pub fn listing_all_notes(path: &str) {
    let text = std::fs::read_to_string(&path).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();

    if let Some(items) = json.as_array() {
        println!("Title of the Notes:");
        for item in items {
            match item.get("title") {
                Some(v) => println!("{}", v),
                None => println!("No title")
            }
        }
    }
}

pub fn delete(path: &str, title: &str) {
    let text = std::fs::read_to_string(&path).unwrap();
    let mut json: Value = serde_json::from_str(&text).unwrap();

    if let Some(items) = json.as_array_mut() {
        for i in (0..items.len()).rev() {
            if items[i]["title"]
                .as_str()
                .is_some_and(|t| t.eq_ignore_ascii_case(title)) {
                items.remove(i);
            }
        }
    }

    std::fs::write(&path, serde_json::to_string_pretty(&json).unwrap()).unwrap();
}