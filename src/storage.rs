use serde_json::Value;

pub fn file_check(path: &str) -> bool{
    std::fs::metadata(&path).is_ok()
}

pub fn json_create(path: &str, content: String) {
    std::fs::write(path, content).unwrap();
}

pub fn search(path: &str, input: String) {
    let text = std::fs::read_to_string(path).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();

    match json.get(input) {
        Some(v) => println!("{}", v),
        None => println!("No key like that is available")
    }
}