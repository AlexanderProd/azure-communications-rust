use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Recipient {
    pub address: String,
    pub display_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Attachment {
    pub name: String,
    pub content_type: String,
    pub content: Vec<u8>,
}

impl Attachment {
    pub fn new(name: &str, content_type: &str, content: Vec<u8>) -> Self {
        Attachment {
            name: name.to_string(),
            content_type: content_type.to_string(),
            content,
        }
    }
}

impl Recipient {
    pub fn new(address: &str, display_name: Option<&str>) -> Self {
        Recipient {
            address: address.to_string(),
            display_name: display_name.unwrap_or(address).to_string(),
        }
    }
}
