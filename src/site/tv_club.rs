use crate::date::parse_iso_datetime;
use crate::event::{Event, Location};
use crate::site::{metallum, spirit_of_metal, Filter, HasMetalBands, Site};
use crate::tools::Http;
use regex::Regex;
use std::borrow::Borrow;

pub(crate) struct TVClub<'l> {
    location: Location<'l, 'l, 'l>,
}

impl TVClub<'_> {
    pub fn new() -> Self {
        Self {
            location: Location {
                slug: "tv",
                name: "TV-Club Leipzig",
                website: "https://www.tv-club-leipzig.de/",
            },
        }
    }
}

impl Site for TVClub<'_> {
    fn get_location(&self) -> &Location<'_, '_, '_> {
        self.location.borrow()
    }

    fn fetch_events(&self, http: &Http) -> Vec<Event<'_>> {
        let json = http
            .get_json(
                "https://www.tv-club-leipzig.de/wp-json/wp/v2/posts?categories=25&per_page=50",
            )
            .unwrap();

        let title_reg = Regex::new(r"(?i)\s+am\s+\d\d\.\d\d\.?\d?\d?\d?\d?").unwrap();
        let today = chrono::Utc::now().date_naive();

        let mut result: Vec<Event> = vec![];
        let has_metal_band = HasMetalBands {};

        for v in json.as_array().unwrap().iter() {
            let v = v.as_object().unwrap();

            let mut title = v
                .get("title")
                .unwrap()
                .as_object()
                .unwrap()
                .get("rendered")
                .unwrap()
                .as_str()
                .unwrap()
                .to_string();
            let lowered_title = title.to_lowercase();
            if lowered_title.contains("party")
                || lowered_title.contains("semester")
                || lowered_title.contains("fasching")
                || lowered_title.contains("markt")
                || title.contains("Stand-Up Comedy")
            {
                continue;
            }
            title = title.replace(" Live ", " ");
            title = title.replace(" im TV-Club Leipzig", "");
            let title = title_reg.replace_all(&title, "").to_string();

            let date = v.get("date_gmt").unwrap().as_str().unwrap().to_string();
            if date == "0000-00-00 00:00:00" {
                continue;
            }
            let date = parse_iso_datetime(date.as_str()).unwrap();
            //     // all dates are somehow of the previous year
            //     let date = date.checked_add_months(Months::new(12)).unwrap();
            if today.gt(date.date().borrow()) {
                continue;
            }
            //
            //     let img = v
            //         .get("thumbnail")
            //         .unwrap()
            //         .as_object()
            //         .unwrap()
            //         .get("url")
            //         .unwrap();
            //     let img = (img.as_str()).map(|str| str.to_string());
            //
            let content = v
                .get("content")
                .unwrap()
                .as_object()
                .unwrap()
                .get("rendered")
                .unwrap()
                .as_str()
                .unwrap()
                .to_string();
            let lowered_content = content.to_lowercase();

            let mut event = Event::new(
                title.clone(),
                date,
                self.location.borrow(),
                v.get("link").unwrap().as_str().unwrap().to_string(),
                None,
            );

            if event.name.contains("Heavy Crisis Festival") || lowered_content.contains("metal") {
                result.push(event);
            } else {
                event.add_band(title);
                for band in event.bands.iter_mut() {
                    metallum::find_band(band);
                    if band.metallum_link.is_none() {
                        spirit_of_metal::find_band(band, http);
                    }
                }
                if has_metal_band.is_it_metal(event.borrow()) {
                    result.push(event);
                }
            }
        }

        result
    }
}
