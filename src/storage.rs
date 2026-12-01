pub fn file_check(path: &str) -> bool{
    std::fs::metadata(&path).is_ok()
}

pub fn json_create(path: &str, content: String) {
    std::fs::write(path, content).unwrap();
}