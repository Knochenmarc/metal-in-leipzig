use crate::date::parse_german_date;
use crate::event::{Event, Location};
use crate::site::Site;
use crate::tools::Http;
use serde_json::{Map, Value};
use std::borrow::Borrow;

pub struct MVB<'l> {
    location: Location<'l, 'l, 'l>,
}

impl MVB<'_> {
    pub(crate) fn new() -> Self {
        Self {
            location: Location {
                slug: "mvb",
                name: "M.V.B.",
                website: "https://mvb-leipzig.de/",
            },
        }
    }

    fn get_value(&self, fields: &Map<String, Value>, key: &str) -> String {
        fields
            .get(key)
            .unwrap()
            .as_object()
            .unwrap()
            .get("stringValue")
            .unwrap()
            .as_str()
            .unwrap()
            .to_string()
    }
}
impl Site for MVB<'_> {
    fn get_location(&self) -> &Location<'_, '_, '_> {
        self.location.borrow()
    }

    fn fetch_events(&self, http: &Http) -> Vec<Event<'_>> {
        let mut result = Vec::new();

        let url = "https://firestore.googleapis.com/v1/projects/mvb-leipzig-303a7/databases/(default)/documents/events";
        let data = http.get_json(url).unwrap();
        let data = data.as_object().unwrap();
        if !data.is_empty() {
            data.get("documents")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .for_each(|e| {
                    let fields = e
                        .as_object()
                        .unwrap()
                        .get("fields")
                        .unwrap()
                        .as_object()
                        .unwrap();
                    let info = self.get_value(fields, "info");
                    if info.to_lowercase().contains("metal") || info.to_lowercase().contains("rock")
                    {
                        let img = self.get_value(fields, "img");
                        let img = if img.is_empty() { None } else { Some(img) };
                        result.push(Event::new(
                            self.get_value(fields, "title"),
                            parse_german_date(self.get_value(fields, "date").as_str()),
                            self.location.borrow(),
                            "https://mvb-leipzig.de/".to_string(),
                            img,
                        ));
                    }
                });
        }

        result
    }
}
