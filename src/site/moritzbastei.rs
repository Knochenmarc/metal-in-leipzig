use std::borrow::Borrow;
use std::collections::HashMap;

use crate::date::parse_short_date;
use crate::{Event, Http, Location, Site};
use html_escape::decode_html_entities;
use regex::Regex;
use reqwest::header::HeaderMap;

pub struct Moritzbastei<'l> {
    location: Location<'l, 'l, 'l>,
}

impl Moritzbastei<'_> {
    pub(crate) fn new() -> Self {
        Self {
            location: Location {
                slug: "mb",
                name: "Moritzbastei",
                website: "https://www.moritzbastei.de/",
            },
        }
    }
}

impl Site for Moritzbastei<'_> {
    fn get_location(&self) -> &Location<'_, '_, '_> {
        self.location.borrow()
    }

    fn fetch_events(&self, http: &Http) -> Vec<Event<'_>> {
        let mut result = Vec::new();

        let security_token = {
            let response = http.get("https://www.moritzbastei.de/").unwrap();
            let security_reg = Regex::new("(?i)\"security\":\"([a-z0-9]+?)\"").unwrap();
            let capture = security_reg.captures(response.as_str()).unwrap();
            capture.get(1).unwrap().as_str().to_string()
        };

        let reg = Regex::new(r#"(?is)<img.*?src="(?P<img>.*?)".*?(?P<date>\d\d\.\d\d\.\d\d\d\d).*?<h3.*?<a href="(?P<url>.*?)">(?P<name>.*?)</a>"#).unwrap();

        let mut payload = HashMap::new();
        payload.insert("action", "event_ajax_action_callback");
        payload.insert("security", security_token.as_str());

        let mut offset = 0;
        let mut max_offset = 50;

        while offset < max_offset {
            let json = http.post_json(
                format!(
                    "https://www.moritzbastei.de/wp-admin/admin-ajax.php?limit=50&offset={}",
                    offset
                )
                .as_str(),
                payload.clone(),
                HeaderMap::new(),
            );

            let list = json["content"].as_array().unwrap();

            if list.is_empty() {
                break;
            }

            offset += list.len();
            max_offset = json.get("maxItems").unwrap().as_u64().unwrap() as usize;

            for content in list {
                let html = content.as_str().unwrap();
                if html.contains("#Metal")
                    || html.contains("#Heavy Metal")
                    || html.contains("#Black Metal")
                    || html.contains("#Death Metal")
                    || html.contains("#Thrash Metal")
                    || html.contains("#Doom Metal")
                    || html.contains("#Gothic Metal")
                    || html.contains("#Symphonic Metal")
                    || html.contains("#Viking Metal")
                    || html.contains("#Folk Metal")
                    || html.contains("#Progressive Metal")
                    || html.contains("#Power Metal")
                    || html.contains("#Modern Metal")
                    || html.contains("#Industrial Metal")
                    || html.contains("#Post-Metal")
                {
                    let captures = reg.captures(html).unwrap();
                    let img = captures
                        .name("img")
                        .unwrap()
                        .as_str()
                        .replace("-100x100", "")
                        .to_string();
                    result.push(Event::new(
                        decode_html_entities(captures.name("name").unwrap().as_str()).to_string(),
                        parse_short_date(captures.name("date").unwrap().as_str()),
                        self.location.borrow(),
                        captures.name("url").unwrap().as_str().to_string(),
                        Some(img),
                    ));
                }
            }
        }

        result
    }
}
