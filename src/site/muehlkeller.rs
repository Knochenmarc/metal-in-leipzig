use crate::date::parse_iso_datetime;
use crate::event::{Event, Location};
use crate::site::Site;
use crate::tools::Http;
use html_escape::decode_html_entities;
use regex::Regex;

pub struct Muehlkeller<'l> {
    location: Location<'l, 'l, 'l>,
}

impl Muehlkeller<'_> {
    pub(crate) fn new() -> Self {
        Self {
            location: Location {
                slug: "mk",
                name: "Mühlkeller",
                website: "https://www.muehlstrasse.de/",
            },
        }
    }
}

impl Site for Muehlkeller<'_> {
    fn get_location(&self) -> &Location<'_, '_, '_> {
        &self.location
    }

    fn fetch_events(&self, http: &Http) -> Vec<Event<'_>> {
        let mut result = Vec::new();

        let band_name_reg = Regex::new(r"(?is)<strong>\s*(.*?)\s*</strong>").unwrap();

        let json = http.get_json("https://muehlitools.prod.projektmotor.de/api/events?page=1&itemsPerPage=30&hasSerie=false&isAfterYesterday=true&order%5Bdate%5D=asc&category=43").unwrap();

        for ld_json in json
            .as_object()
            .unwrap()
            .get("hydra:member")
            .unwrap()
            .as_array()
            .unwrap()
        {
            let data = ld_json.as_object().unwrap();

            let short_desc = data.get("shortDescription").unwrap().as_str().unwrap();
            let content = data.get("content1").unwrap().as_str().unwrap();

            if short_desc == "Hard & Heavy" && !content.is_empty() {
                let name = data.get("name").unwrap().as_str().unwrap();
                let date = data.get("date").unwrap().as_str().unwrap();
                let alias = data.get("alias").unwrap().as_str().unwrap();
                // let pic = data.get("picture0").unwrap().as_str().unwrap();

                let mut event = Event::new(
                    name.to_string(),
                    parse_iso_datetime(date).unwrap(),
                    &self.location,
                    format!("https://www.muehlstrasse.de/veranstaltung/am/{}", alias),
                    None,
                );

                for capture in band_name_reg.captures_iter(content) {
                    let band_name = capture.get(1).unwrap().as_str();
                    event.add_band(String::from(band_name));
                }

                if name == "Mühlkeller-Konzert" {
                    let names: Vec<String> = event.bands.iter().map(|b| b.name.clone()).collect();
                    event.name = decode_html_entities(names.join(" & ").as_str()).to_string();
                }

                result.push(event);
            }
        }

        result
    }
}
