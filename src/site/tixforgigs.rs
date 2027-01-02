use lazy_static::lazy_static;
use regex::Regex;
use serde_json::{Map, Value};

use crate::site::parse_linked_data_events;
use crate::tools::Http;

pub fn fetch_tixforgigs_event(http: &Http, event_id: &str) -> Option<Map<String, Value>> {
    lazy_static! {
        static ref REG: Regex =
            Regex::new("<link rel=\"preload\" as=\"image\" href=\"(.*?)\" />").unwrap();
    }

    let response = http
        .get(format!("https://www.tixforgigs.com/de-de/Event/{event_id}").as_str())
        .unwrap();

    let events = parse_linked_data_events(&response);
    if events.is_empty() {
        return None;
    }

    let mut value = events.first().unwrap().clone();

    let image = REG
        .captures_iter(&response)
        .last()
        .map(|s| s.get(1).unwrap().as_str().to_string());

    if let Some(image) = image {
        if !image.is_empty() && !image.contains("notAvailable") {
            let vec = vec![Value::String(image)];
            value["image"] = Value::Array(vec);
        }
    }

    Some(value.as_object().unwrap().to_owned())
}
