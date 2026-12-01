use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Data {
    // Title of the node
    pub title: String,

    // The notes
    pub body: String
}

impl Data {

    pub fn new(title: String, body: String) -> Self {
        Self { title, body }
    }
}