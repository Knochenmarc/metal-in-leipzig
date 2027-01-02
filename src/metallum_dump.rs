use crate::tools::Http;
use regex::Regex;
use rusqlite::Connection;
use std::thread;
use std::time::Duration;

mod tools;

fn main() {
    let mut start_index = 0;
    let mut total_count = 300;

    let http = Http::new(false, false);

    let sqlite = Connection::open("data/metallum.db").unwrap();
    sqlite.execute("DROP TABLE IF EXISTS bands;", ()).unwrap();
    sqlite
        .execute(
            "CREATE TABLE bands (id INTEGER PRIMARY KEY, name TEXT, genre TEXT, country TEXT);",
            (),
        )
        .unwrap();

    let link_regex =
        Regex::new("(?i)<a href=\"https://www.metal-archives.com/bands/.*/(\\d+)\">(.*?)</a>")
            .unwrap();

    while start_index < total_count {
        let url = format!(
            r"https://www.metal-archives.com/search/ajax-advanced/searching/bands/?bandName=&genre=&country=&yearCreationFrom=&yearCreationTo=&bandNotes=&status=1&themes=&location=&bandLabelName=&sEcho=1&iColumns=3&sColumns=&iDisplayStart={}&iDisplayLength=200&mDataProp_0=0&mDataProp_1=1&mDataProp_2=2",
            start_index
        );

        let response = http.get_json(url.as_str());
        if response.is_err() {
            return;
        }
        let json = response.unwrap();
        let json = json.as_object().unwrap();
        total_count = json.get("iTotalRecords").unwrap().as_i64().unwrap();
        let list = json.get("aaData").unwrap().as_array().unwrap();
        for row in list {
            let row = row.as_array().unwrap();
            let html_link = row[0].as_str().unwrap();
            let genre = row[1].as_str().unwrap();
            let country = row[2].as_str().unwrap();

            let cap = link_regex.captures(html_link).unwrap();
            let band_id = cap[1].to_string();
            let band_name = cap[2].to_string();

            sqlite
                .execute(
                    "INSERT INTO bands VALUES (?1, ?2, ?3, ?4);",
                    [band_id, band_name, genre.to_string(), country.to_string()],
                )
                .unwrap();
        }
        start_index += 200;

        // https://www.metal-archives.com/robots.txt dictates a crawl delay of 3 seconds. Let's respect that. :)
        thread::sleep(Duration::from_secs(3));
    }
}
