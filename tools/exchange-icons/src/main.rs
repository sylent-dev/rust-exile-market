//! Takes the icons and the names of the items of the currency exchange of the trade site,
//! embedded in the application, into `assets/exchange/`: the currencies an offer may be
//! priced in. Run it again at a new league or after a patch of the game that adds items:
//!
//! - `cargo run -p exchange-icons`.
//!
//! It reads `/api/trade2/data/static` in English and in French, downloads the image of each item
//! without an icon yet from the CDN of Grinding Gear Games, shrinks it to [`ICON_PIXELS`] pixels
//! and writes it as `<id>.png`, then writes their names and groups to `currencies.ndjson`, one
//! item per line, so that the changes of a league read well in a diff. To take the icon of a
//! listed item again, remove it first.
//!
//! An item the trade site no longer lists keeps its icon and its line, marked `gone`: the game
//! may still have it. The 76 lineage gems left the list with Path of Exile 2 1.0, and
//! poe2scout priced 73 of them on 2026-12-29.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::thread;
use std::time::Duration;

use image::RgbaImage;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::imageops::{self, FilterType as Resize};
use serde::{Deserialize, Serialize};

/// The result of a step of the tool, its error a message that stops it.
type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The static data of the trade site, in English.
const ENGLISH_STATIC_DATA_URL: &str = "https://www.pathofexile.com/api/trade2/data/static";
/// The static data of the trade site, in French.
const FRENCH_STATIC_DATA_URL: &str = "https://fr.pathofexile.com/api/trade2/data/static";
/// The CDN of the images, before their path in the static data.
const CDN: &str = "https://web.poecdn.com";
/// How the tool names itself to the servers it reads.
const USER_AGENT: &str =
    "rust-exile-market exchange icons tool (+https://github.com/sylent-dev/rust-exile-market)";
/// The size of the icons written, in pixels: twice the 18 points of an offer row, so that
/// they stay sharp on a screen at twice the scale.
const ICON_PIXELS: u32 = 36;
/// The time between two requests to the trade site, as the application waits.
const TRADE_SITE_PAUSE: Duration = Duration::from_secs(1);
/// The time between two images of the CDN, built to serve many.
const CDN_PAUSE: Duration = Duration::from_millis(200);
/// Where the icons and their index are written, from the root of the repository.
const OUTPUT: &str = "assets/exchange";
/// The index of the icons in [`OUTPUT`]: the names and the group of each item.
const INDEX: &str = "currencies.ndjson";
/// The most an answer read may hold, a bound against one that doesn't end.
const MAX_BODY_BYTES: u64 = 16 * 1024 * 1024;

/// The answer of `/data/static`: the items of the currency exchange, by group.
#[derive(Deserialize)]
struct StaticData {
    result: Vec<Group>,
}

impl StaticData {
    /// The name of each item, by its id.
    fn names(&self) -> BTreeMap<&str, &str> {
        self.result
            .iter()
            .flat_map(|group| &group.entries)
            .map(|entry| (entry.id.as_str(), entry.text.trim()))
            .collect()
    }
}

/// A group of the currency exchange, e.g. `Currency`, and its items.
#[derive(Deserialize)]
struct Group {
    id: String,
    entries: Vec<Entry>,
}

/// An item of a group, by its id and its name.
#[derive(Deserialize)]
struct Entry {
    id: String,
    text: String,
    /// Its path on the CDN; `None` for the items without image.
    image: Option<String>,
}

/// An item of `currencies.ndjson`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Currency {
    id: String,
    /// Its group on the trade site, e.g. `Currency`, `Waystones`.
    group: String,
    english: String,
    french: String,
    /// The trade site no longer lists it; written for these alone.
    #[serde(default, rename = "gone", skip_serializing_if = "std::ops::Not::not")]
    is_gone: bool,
}

fn main() -> Result<()> {
    let agent = ureq::Agent::new_with_defaults();
    let known = known_currencies()?;
    let icons = icons_on_disk()?;
    let [english, french] = static_data(&agent)?;
    let update = Update::new(known, &icons, &english, &french)?;
    let gone = update.currencies.iter().filter(|currency| currency.is_gone);
    println!(
        "{} items, {} of them gone from the trade site; {} icons to download",
        update.currencies.len(),
        gone.count(),
        update.missing.len()
    );
    // Every icon is taken before any file is written, so that a failure halfway leaves the
    // icons of the last run as they were.
    let icons = download_icons(&agent, &update.missing)?;
    write(&icons, &update.currencies)?;
    println!("{} icons written to {OUTPUT}/", icons.len());
    Ok(())
}

/// The items of `currencies.ndjson` written by the last run; none before the first one.
fn known_currencies() -> Result<Vec<Currency>> {
    let index = Path::new(OUTPUT).join(INDEX);
    if !index.exists() {
        return Ok(Vec::new());
    }
    let currencies: std::result::Result<_, _> = fs::read_to_string(index)?
        .lines()
        .map(serde_json::from_str)
        .collect();
    Ok(currencies?)
}

/// The ids of the items whose icon is in [`OUTPUT`].
fn icons_on_disk() -> Result<BTreeSet<String>> {
    let output = Path::new(OUTPUT);
    if !output.exists() {
        return Ok(BTreeSet::new());
    }
    let mut icons = BTreeSet::new();
    for file in fs::read_dir(output)? {
        if let Some(id) = file?.file_name().to_string_lossy().strip_suffix(".png") {
            icons.insert(id.to_owned());
        }
    }
    Ok(icons)
}

/// The static data of the trade site in English and in French, a pause between the two.
fn static_data(agent: &ureq::Agent) -> Result<[StaticData; 2]> {
    let english = read_static_data(agent, "en", ENGLISH_STATIC_DATA_URL)?;
    thread::sleep(TRADE_SITE_PAUSE);
    let french = read_static_data(agent, "fr", FRENCH_STATIC_DATA_URL)?;
    Ok([english, french])
}

/// The static data at `url`, in `language`, the items of each group counted in what it prints.
fn read_static_data(agent: &ureq::Agent, language: &str, url: &str) -> Result<StaticData> {
    let data: StaticData = serde_json::from_slice(&get(agent, url)?)?;
    let groups: Vec<String> = data
        .result
        .iter()
        .map(|group| format!("{} {}", group.id, group.entries.len()))
        .collect();
    println!("{language}: {}", groups.join(", "));
    Ok(data)
}

/// What a run changes: the items of the index, and the icons they miss.
#[derive(Debug, PartialEq)]
struct Update<'a> {
    /// Those the trade site lists, in its order, then those it no longer lists.
    currencies: Vec<Currency>,
    missing: Vec<MissingIcon<'a>>,
}

/// An icon to download: the id of its item, and its path on the CDN.
#[derive(Debug, PartialEq)]
struct MissingIcon<'a> {
    id: &'a str,
    image: &'a str,
}

impl<'a> Update<'a> {
    /// The items listed in `english`, named in `french` too, and those of `known`, the last run,
    /// that are listed no more; `icons`, the ids of those on the disk. A new item without image is
    /// left out. An error for an icon to download whose id can't name a file, an item without a
    /// French name, or one gone without its icon.
    fn new(
        known: Vec<Currency>,
        icons: &BTreeSet<String>,
        english: &'a StaticData,
        french: &'a StaticData,
    ) -> Result<Self> {
        let french_names = french.names();
        let with_icon: BTreeSet<&str> = known
            .iter()
            .map(|currency| currency.id.as_str())
            .filter(|&id| icons.contains(id))
            .collect();
        let mut listed = Vec::new();
        let mut missing = Vec::new();
        for group in &english.result {
            for entry in &group.entries {
                let id = entry.id.as_str();
                if !with_icon.contains(id) {
                    let Some(image) = &entry.image else {
                        continue;
                    };
                    if !is_file_name(id) {
                        return Err(format!("{id:?}: not a file name").into());
                    }
                    missing.push(MissingIcon { id, image });
                }
                let french = french_names
                    .get(id)
                    .ok_or_else(|| format!("{id}: no French name"))?;
                listed.push(Currency {
                    id: id.to_owned(),
                    group: group.id.clone(),
                    english: entry.text.trim().to_owned(),
                    french: (*french).to_owned(),
                    is_gone: false,
                });
            }
        }
        let gone = gone(known, icons, &listed)?;
        listed.extend(gone);
        Ok(Self {
            currencies: listed,
            missing,
        })
    }
}

/// The items of `known` missing from `listed`, marked so; an error for one without its icon
/// among `icons`, which nothing can download again.
fn gone(
    known: Vec<Currency>,
    icons: &BTreeSet<String>,
    listed: &[Currency],
) -> Result<Vec<Currency>> {
    let listed: BTreeSet<&str> = listed.iter().map(|currency| currency.id.as_str()).collect();
    known
        .into_iter()
        .filter(|currency| !listed.contains(currency.id.as_str()))
        .map(|currency| {
            if !icons.contains(&currency.id) {
                let id = currency.id;
                return Err(
                    format!("{id}: gone from the trade site, take its icon back from Git").into(),
                );
            }
            Ok(Currency {
                is_gone: true,
                ..currency
            })
        })
        .collect()
}

/// The `missing` icons by id, downloaded from the CDN, a pause between two.
fn download_icons<'a>(
    agent: &ureq::Agent,
    missing: &[MissingIcon<'a>],
) -> Result<Vec<(&'a str, Vec<u8>)>> {
    let mut icons = Vec::new();
    for MissingIcon { id, image } in missing {
        if !icons.is_empty() {
            thread::sleep(CDN_PAUSE);
        }
        let png = shrunk(&get(agent, &format!("{CDN}{image}"))?)
            .map_err(|error| format!("{id}: {error}"))?;
        icons.push((*id, png));
    }
    Ok(icons)
}

/// Writes the new `icons` in [`OUTPUT`], then the index of `currencies` in place of the last one.
fn write(icons: &[(&str, Vec<u8>)], currencies: &[Currency]) -> Result<()> {
    let output = Path::new(OUTPUT);
    fs::create_dir_all(output)?;
    for (id, png) in icons {
        fs::write(output.join(format!("{id}.png")), png)?;
    }
    let mut index = String::new();
    for currency in currencies {
        index.push_str(&serde_json::to_string(currency)?);
        index.push('\n');
    }
    fs::write(output.join(INDEX), index)?;
    Ok(())
}

/// Whether the id of an item can name its file on every system: no separator of a path, no
/// character Windows refuses.
fn is_file_name(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && !id.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !id.chars().any(char::is_control)
}

/// The image `png`, fit into [`ICON_PIXELS`] pixels, centered on a transparent square of that size
/// (a few items, the Starlit Ores, are taller than wide), and encoded again, compressed.
fn shrunk(png: &[u8]) -> Result<Vec<u8>> {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)?;
    let small = image
        .resize(ICON_PIXELS, ICON_PIXELS, Resize::Lanczos3)
        .into_rgba8();
    let mut square = RgbaImage::new(ICON_PIXELS, ICON_PIXELS);
    imageops::replace(
        &mut square,
        &small,
        i64::from((ICON_PIXELS - small.width()) / 2),
        i64::from((ICON_PIXELS - small.height()) / 2),
    );
    let mut bytes = Vec::new();
    square.write_with_encoder(PngEncoder::new_with_quality(
        &mut bytes,
        CompressionType::Best,
        FilterType::Adaptive,
    ))?;
    Ok(bytes)
}

/// The body of `url`, its errors naming it.
fn get(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let read = || -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        agent
            .get(url)
            .header("User-Agent", USER_AGENT)
            .call()?
            .into_body()
            .into_reader()
            .take(MAX_BODY_BYTES)
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    };
    read().map_err(|error| format!("{url}: {error}").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    use image::Rgba;

    /// `image` encoded as a PNG.
    fn png(image: &RgbaImage) -> Vec<u8> {
        let mut bytes = Vec::new();
        image
            .write_with_encoder(PngEncoder::new(&mut bytes))
            .expect("encoded");
        bytes
    }

    #[test]
    fn an_image_wider_than_high_is_centered_on_a_transparent_square() {
        let wide = RgbaImage::from_pixel(64, 32, Rgba([200, 100, 50, 255]));

        let square = image::load_from_memory(&shrunk(&png(&wide)).expect("shrunk"))
            .expect("read")
            .into_rgba8();

        assert_eq!(square.dimensions(), (ICON_PIXELS, ICON_PIXELS));
        assert_eq!(square.get_pixel(0, 0)[3], 0, "transparent above");
        assert_eq!(
            square.get_pixel(0, ICON_PIXELS - 1)[3],
            0,
            "transparent below"
        );
        assert_eq!(
            *square.get_pixel(ICON_PIXELS / 2, ICON_PIXELS / 2),
            Rgba([200, 100, 50, 255])
        );
    }

    /// Static data of one group, `Currency`, with `entries`, written as the trade site writes them.
    fn static_data_of(entries: &str) -> StaticData {
        serde_json::from_str(&format!(
            r#"{{"result": [{{"id": "Currency", "entries": [{entries}]}}]}}"#
        ))
        .expect("static data")
    }

    /// The French names of three items, one of an id that can't name a file.
    fn french() -> StaticData {
        static_data_of(
            r#"{"id": "exalted", "text": "Orbe exalté"}, {"id": "vaal", "text": "Orbe vaal"},
               {"id": "a/b", "text": "Une barre"}"#,
        )
    }

    /// An item of the group `Currency` the trade site lists.
    fn currency(id: &str, english: &str, french: &str) -> Currency {
        Currency {
            id: id.to_owned(),
            group: "Currency".to_owned(),
            english: english.to_owned(),
            french: french.to_owned(),
            is_gone: false,
        }
    }

    /// The `ids` of the items that have their icon.
    fn icons(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|&id| id.to_owned()).collect()
    }

    #[test]
    fn a_known_item_whose_icon_is_missing_asks_for_it_again() {
        let known = vec![currency("vaal", "Vaal Orb", "Orbe vaal")];
        let english = static_data_of(r#"{"id": "vaal", "text": "Vaal Orb", "image": "/vaal.png"}"#);
        let french = french();

        let update = Update::new(known, &icons(&[]), &english, &french).expect("an update");

        assert_eq!(
            update.missing,
            [MissingIcon {
                id: "vaal",
                image: "/vaal.png"
            }]
        );
    }

    /// Nothing can give its icon again: leaving it out would lose its line too.
    #[test]
    fn an_item_gone_from_the_trade_site_without_its_icon_stops_the_tool() {
        let known = vec![currency(
            "diallas-desire",
            "Dialla's Desire",
            "Désir de Dialla",
        )];

        let error =
            Update::new(known, &icons(&[]), &static_data_of(""), &french()).expect_err("an error");

        assert_eq!(
            error.to_string(),
            "diallas-desire: gone from the trade site, take its icon back from Git"
        );
    }

    #[test]
    fn a_new_item_asks_for_its_icon_and_a_known_one_keeps_its_own() {
        let known = vec![currency("exalted", "Exalted Orb (old name)", "Orbe exalté")];
        let english = static_data_of(
            r#"{"id": "vaal", "text": " Vaal Orb ", "image": "/gen/image/vaal.png"},
               {"id": "exalted", "text": "Exalted Orb", "image": "/gen/image/exalted.png"}"#,
        );

        let french = french();
        let update =
            Update::new(known, &icons(&["exalted"]), &english, &french).expect("an update");

        assert_eq!(
            update,
            Update {
                currencies: vec![
                    currency("vaal", "Vaal Orb", "Orbe vaal"),
                    currency("exalted", "Exalted Orb", "Orbe exalté"),
                ],
                missing: vec![MissingIcon {
                    id: "vaal",
                    image: "/gen/image/vaal.png"
                }],
            }
        );
    }

    #[test]
    fn an_item_the_trade_site_no_longer_lists_is_kept_as_gone_until_it_is_back() {
        let gem = currency("diallas-desire", "Dialla's Desire", "Désir de Dialla");
        let known = vec![
            gem.clone(),
            currency("exalted", "Exalted Orb", "Orbe exalté"),
        ];
        // Without its image: it has its icon already.
        let english = static_data_of(r#"{"id": "exalted", "text": "Exalted Orb"}"#);
        let french = french();

        let icons = icons(&["diallas-desire", "exalted"]);
        let update = Update::new(known, &icons, &english, &french).expect("an update");

        let gone = Currency {
            is_gone: true,
            ..gem.clone()
        };
        assert_eq!(
            update.currencies,
            [currency("exalted", "Exalted Orb", "Orbe exalté"), gone]
        );
        assert_eq!(update.missing, []);

        let back = static_data_of(r#"{"id": "diallas-desire", "text": "Dialla's Desire"}"#);
        let french = static_data_of(r#"{"id": "diallas-desire", "text": "Désir de Dialla"}"#);
        let update = Update::new(update.currencies, &icons, &back, &french).expect("an update");
        assert_eq!(update.currencies[0], gem);
    }

    #[test]
    fn a_line_of_the_index_tells_an_item_that_is_gone_alone() {
        let listed = currency("exalted", "Exalted Orb", "Orbe exalté");
        let gone = Currency {
            is_gone: true,
            ..listed.clone()
        };
        let line = |currency: &Currency| serde_json::to_string(currency).expect("a line");

        let start =
            r#"{"id":"exalted","group":"Currency","english":"Exalted Orb","french":"Orbe exalté""#;
        assert_eq!(line(&listed), format!("{start}}}"));
        assert_eq!(line(&gone), format!(r#"{start},"gone":true}}"#));
        for currency in [listed, gone] {
            let read: Currency = serde_json::from_str(&line(&currency)).expect("an item");
            assert_eq!(read, currency);
        }
    }

    #[test]
    fn a_new_item_without_image_is_left_out() {
        // Neither its id nor its French name is checked.
        let english = static_data_of(r#"{"id": "a|b", "text": "Gold"}"#);
        let french = french();

        let update = Update::new(Vec::new(), &icons(&[]), &english, &french).expect("an update");

        assert_eq!(update.currencies, []);
        assert_eq!(update.missing, []);
    }

    /// The error of a first run on the item `entry`.
    fn error_of(entry: &str) -> String {
        Update::new(Vec::new(), &icons(&[]), &static_data_of(entry), &french())
            .expect_err("an error")
            .to_string()
    }

    #[test]
    fn an_id_that_cant_name_a_file_or_an_item_without_french_name_stops_the_tool() {
        assert_eq!(
            error_of(r#"{"id": "a/b", "text": "A bar", "image": "/bar.png"}"#),
            r#""a/b": not a file name"#
        );
        assert_eq!(
            error_of(r#"{"id": "divine", "text": "Divine Orb", "image": "/divine.png"}"#),
            "divine: no French name"
        );
    }

    #[test]
    fn an_id_names_a_file_only_without_a_path_or_a_forbidden_character() {
        assert!(is_file_name("vaal"));
        assert!(is_file_name("legacy-of-mjölner"));
        for id in ["", "a/b", "a\\b", "c:", "..", "what?"] {
            assert!(!is_file_name(id), "{id:?}");
        }
    }
}
