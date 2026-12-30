use crate::event::BandInfo;
use rusqlite::Connection;

pub fn find_band(band: &mut BandInfo) {
    let sqlite = Connection::open("data/metallum.db").unwrap();

    let mut stmt = sqlite
        .prepare("select id, genre from bands where lower(name) = ?1 limit 1;")
        .unwrap();

    let name = &band.name;

    let result = stmt.query_row([name.to_lowercase()], |row| {
        let id: i64 = row.get(0).unwrap();
        let genre: String = row.get(1).unwrap();
        Ok((id, genre))
    });
    if let Ok((id, genre)) = result {
        band.metallum_link = Some(format!("https://www.metal-archives.com/bands//{}", id));
        band.genre = Some(genre);
    }
}
