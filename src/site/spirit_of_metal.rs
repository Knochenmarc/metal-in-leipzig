use crate::event::BandInfo;
use crate::Http;
use lazy_static::lazy_static;
use regex::{Captures, Regex};
use urlencoding::encode;

pub fn find_band(band: &mut BandInfo, http: &Http) {
    lazy_static! {
        static ref REG: Regex =
            Regex::new("(?is)<div class=BandResult><a href=\"(?P<url>.*?)\".*?<h3>(?P<name>.*?)(?: \\(.*?\\))?</h3>(?P<genre>.*?) -").unwrap();
    }

    let name = &band.name;

    if name == "J.B.O." || name == "JBO" {
        band.spirit_link = Some("https://www.spirit-of-metal.com/en/band/JBO".to_string());
        band.genre = Some("Heavy Metal".to_string());
        return;
    }

    if name.len() < 6 {
        // name is too short to get a valid hit anyway
        return;
    }

    let url = format!(
        "{}{}{}{}",
        r"https://www.spirit-of-metal.com/liste_groupe.php?recherche_groupe=",
        encode(name),
        r"&lettre=",
        encode(name)
    );
    let response = http.get(url.as_str());

    if response.is_err() {
        return;
    }

    let html = response.unwrap();

    let res: Vec<Captures> = REG.captures_iter(html.as_str()).collect();
    // Later: ungenau für links, aber genau genug für is-metal-check
    if !res.is_empty() {
        let first = res.first().unwrap();
        band.genre = Some(first.name("genre").unwrap().as_str().to_string());
        band.spirit_link = Some(first.name("url").unwrap().as_str().to_string());
    }
}
