//! The items kept, read again by a session that knows nothing yet, as at a launch, and their file.

use std::time::{Duration, Instant};

use serde_json::json;

use super::*;
use crate::files::TestDirectory;
use crate::filters::{Filter, FilterKey, Half, Property, StatKey, Window};
use crate::item::{Affix, Catalyst, Defence, ItemState, Range, WaystoneProperty, test_items};
use crate::item_names::fixtures::item_names;
use crate::price::currency_snapshot::CurrencySnapshot;
use crate::price::estimate::Estimate;
use crate::price::fixtures::price_list_with_days;
use crate::price::item_price::UniqueSnapshot;
use crate::price::{Orb, Rates, Trend};
use crate::trade::pseudo::Pseudo;

const RATES: Rates = Rates {
    chaos: 20.0,
    divine: 400.0,
};
const ITEM_LEVEL: FilterKey = FilterKey::Property(Property::ItemLevel);
const FIRST_LINE: FilterKey = FilterKey::Stat(StatKey {
    modifier: 0,
    line: 0,
});

/// The time `seconds` after a copy of 2025-10-25.
fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_761_400_000 + seconds)
}

/// The text of a ring named `name`, of one modifier.
fn ring(name: &str) -> String {
    format!(
        "Item Class: Rings\nRarity: Rare\n{name}\nRuby Ring\n--------\nItem Level: 80\n--------\n\
         {{ Prefix Modifier \"Hale\" (Tier: 1) }}\n+12(10-19) to maximum Life"
    )
}

/// The history of the items copied as `texts`, one second after the other.
fn history(texts: &[String]) -> ItemHistory {
    let session = Session::new(None);
    let mut history = ItemHistory::default();
    for (text, seconds) in texts.iter().zip(0..) {
        let copied = CopiedItem::from_text(text).expect("an item");
        let read = history.show(&copied, at(seconds), &session);
        assert_eq!(read, Ok(()));
    }
    history
}

/// The history of a launch that finds `kept`, before anything is known of the services.
fn restored(kept: KeptHistory) -> ItemHistory {
    ItemHistory::restore(kept, &Session::new(None), at(1_000_000))
}

/// The history of the next launch.
fn relaunched(history: &ItemHistory) -> ItemHistory {
    restored(history.to_keep())
}

/// The last item copied.
fn last(history: &mut ItemHistory) -> &mut HistoryItem {
    history.items.front_mut().expect("an item")
}

/// The names of the items listed, the last one copied first.
fn names(history: &ItemHistory) -> Vec<&str> {
    let places = 0..history.len();
    let items = places.filter_map(|place| history.item_at(place));
    items.map(|item| item.item().title()).collect()
}

fn filter(minimum: &str, maximum: &str) -> Filter {
    Filter {
        checked: true,
        minimum: minimum.to_owned(),
        maximum: maximum.to_owned(),
        bounds: None,
    }
}

fn estimate(exalted: f64) -> ItemPrice {
    ItemPrice::Estimated(Estimate {
        exalted,
        counted: 5,
        cheapest: 20.0,
        dearest: 45.5,
        total: 120,
        rates: RATES,
        page_median: 60.0,
        searched_catalyst: Some(Catalyst::Mana),
    })
}

fn unique() -> ItemPrice {
    ItemPrice::Unique(UniqueSnapshot {
        exalted: 12.5,
        offers: 40,
        trend: Some(Trend {
            change: -0.25,
            days: 7,
        }),
        rates: RATES,
    })
}

fn currency() -> ItemPrice {
    let prices = price_list_with_days(&[("vaal", 8.0, &[Some(8.5), None, Some(4.0)])]);
    ItemPrice::Currency {
        id: "vaal".to_owned(),
        snapshot: Box::new(CurrencySnapshot::of(&prices.currencies[0], &prices)),
    }
}

#[test]
fn an_item_comes_back_folded_with_its_filters_its_price_and_the_age_of_its_search() {
    let mut history = history(&[ring("Doom Loop"), ring("Woe Loop")]);
    let woe = last(&mut history);
    woe.filters.set(ITEM_LEVEL, filter("75", ""));
    woe.filters.set(FIRST_LINE, filter("11", ""));
    woe.filters.toggle_state(ItemState::Corrupted);
    woe.price = CopyPrice::Kept(estimate(30.0));
    woe.offers = OffersState::Forgotten(at(60));

    let mut back = relaunched(&history);

    assert_eq!(names(&back), ["Woe Loop", "Doom Loop"]);
    assert_eq!(back.place_in(Window::Main), None);
    let woe = last(&mut back);
    assert_eq!(woe.copied.text(), ring("Woe Loop"));
    assert_eq!(woe.copied_at, at(1));
    assert_eq!(woe.price, CopyPrice::Kept(estimate(30.0)));
    assert_eq!(woe.offers, OffersState::Forgotten(at(60)));
    let level = woe.filters.get(ITEM_LEVEL, || filter("80", ""));
    assert_eq!(level, filter("75", ""));
    let line = woe.filters.get(FIRST_LINE, || filter("12", ""));
    assert_eq!(line, filter("11", ""));
    assert!(woe.filters.is_lit(ItemState::Corrupted));
}

/// The next prices may come days later.
#[test]
fn a_price_not_settled_is_kept_as_it_is_and_an_item_without_any_waits_for_one() {
    let mut history = history(&[ring("Doom Loop"), ring("Woe Loop")]);
    last(&mut history).price = CopyPrice::Provisional(unique());

    let back = relaunched(&history);

    let prices: Vec<_> = back.items.iter().map(|item| &item.price).collect();
    assert_eq!(prices, [&CopyPrice::Kept(unique()), &CopyPrice::Unknown]);
}

/// Only an estimate comes from the offers.
#[test]
fn the_age_of_a_search_comes_back_with_an_estimate_alone() {
    let mut history = history(&[ring("Woe Loop")]);
    last(&mut history).offers = OffersState::Forgotten(at(60));

    for price in [
        CopyPrice::Unknown,
        CopyPrice::Kept(unique()),
        CopyPrice::Kept(currency()),
    ] {
        last(&mut history).price = price;
        let mut back = relaunched(&history);
        assert_eq!(last(&mut back).offers, OffersState::Idle);
    }
}

#[test]
fn a_list_cleared_isnt_kept_unless_an_undo_brought_it_back() {
    let mut history = history(&[ring("Doom Loop"), ring("Woe Loop")]);

    history.clear();
    let kept = history.to_keep();
    assert_eq!(kept.items, []);
    // In the clipboard of the next launch, it would come back.
    assert_eq!(kept.last_copy(), Some(ring("Woe Loop").as_str()));

    history.undo_clear();
    assert_eq!(names(&relaunched(&history)), ["Woe Loop", "Doom Loop"]);
}

/// A new version reads the lines of a hybrid joined, or the names of the trade site did.
#[test]
fn an_item_cut_otherwise_loses_the_filters_of_its_lines_and_its_estimate() {
    let mut history = history(&[ring("Woe Loop")]);
    let woe = last(&mut history);
    woe.filters.set(ITEM_LEVEL, filter("75", ""));
    woe.filters.set(FIRST_LINE, filter("11", ""));
    woe.offers = OffersState::Forgotten(at(60));
    let relaunched_with = |history: &mut ItemHistory, price: ItemPrice| {
        last(history).price = CopyPrice::Kept(price);
        let mut kept = history.to_keep();
        assert_eq!(kept.items[0].shape, [1]);
        kept.items[0].shape = vec![2];
        restored(kept)
    };

    let mut back = relaunched_with(&mut history, estimate(30.0));
    let woe = last(&mut back);
    assert_eq!(woe.price, CopyPrice::Unknown);
    assert_eq!(woe.offers, OffersState::Idle);
    let line = woe.filters.get(FIRST_LINE, || filter("12", ""));
    assert_eq!(line, filter("12", ""));
    let level = woe.filters.get(ITEM_LEVEL, || filter("80", ""));
    assert_eq!(level, filter("75", ""));

    // A price that doesn't come from its lines stays.
    let mut back = relaunched_with(&mut history, unique());
    assert_eq!(last(&mut back).price, CopyPrice::Kept(unique()));
}

/// The names of the trade site join the lines of the hybrid of the mace, and leave those of the ring.
#[test]
fn an_item_read_again_otherwise_loses_its_estimate_with_the_filters_of_its_lines() {
    let mace = "Item Class: Two Hand Maces\nRarity: Magic\nCrackling Temple Maul of the Brute\n\
        --------\nItem Level: 32\n--------\n30% increased Physical Damage\n\
        +60 to Accuracy Rating\n+8 to Strength";
    let mut history = history(&[mace.to_owned(), ring("Woe Loop")]);
    let mut session = Session::new(None);
    session.apply_item_names(item_names());

    for item in history.items_mut() {
        item.price = CopyPrice::Kept(estimate(30.0));
        item.offers = OffersState::Forgotten(at(60));
        item.read_again(&session);
    }

    let items = history.items.iter();
    let left: Vec<_> = items.map(|item| (&item.price, &item.offers)).collect();
    assert_eq!(
        left,
        [
            (
                &CopyPrice::Kept(estimate(30.0)),
                &OffersState::Forgotten(at(60))
            ),
            (&CopyPrice::Unknown, &OffersState::Idle),
        ]
    );
}

/// The clock was ahead that day, and set right since: they would read as just copied until then.
#[test]
fn a_copy_and_a_search_of_later_than_the_launch_are_of_the_launch() {
    let mut history = history(&[ring("Doom Loop"), ring("Woe Loop")]);
    let woe = last(&mut history);
    woe.copied_at = at(500);
    woe.price = CopyPrice::Kept(estimate(30.0));
    woe.offers = OffersState::Forgotten(at(600));

    let back = ItemHistory::restore(history.to_keep(), &Session::new(None), at(100));

    let items = back.items.iter();
    let times: Vec<_> = items
        .map(|item| (item.copied_at, item.offers.searched()))
        .collect();
    assert_eq!(times, [(at(100), Some(at(100))), (at(0), None)]);
}

/// The application quits, or the file is written, while the player types.
#[test]
fn a_number_half_typed_is_settled() {
    let bounds = Some(Range {
        min: 1.0,
        max: 100.0,
    });
    let within = |minimum, maximum| Filter {
        bounds,
        ..filter(minimum, maximum)
    };
    let mut history = history(&[ring("Woe Loop")]);
    let woe = last(&mut history);
    woe.filters.set(ITEM_LEVEL, within("-", "999"));
    woe.filters.edit(Window::Main, ITEM_LEVEL, Half::Maximum);

    let mut back = relaunched(&history);

    let level = last(&mut back).filters.get(ITEM_LEVEL, || within("80", ""));
    assert_eq!(level, within("", "100"));
}

/// A file changed by hand or damaged: the prices are divided by one another.
#[test]
fn a_price_that_isnt_one_is_forgotten() {
    let mut history = history(&[ring("Woe Loop")]);
    let mut comes_back = |price: ItemPrice| {
        last(&mut history).price = CopyPrice::Kept(price);
        relaunched(&history).items[0].price != CopyPrice::Unknown
    };
    let unique_with = |exalted, chaos| {
        ItemPrice::Unique(UniqueSnapshot {
            exalted,
            offers: 40,
            trend: None,
            rates: Rates { chaos, ..RATES },
        })
    };

    assert!(comes_back(currency()));
    assert!(comes_back(unique_with(12.5, 20.0)));
    assert!(!comes_back(unique_with(0.0, 20.0)));
    assert!(!comes_back(unique_with(12.5, 0.0)));
    assert!(comes_back(estimate(30.0)));
    assert!(!comes_back(estimate(-1.0)));
    let json = serde_json::to_string(&currency()).expect("a price written");
    for (sound, broken) in [
        (r#""each":8.0"#, r#""each":0.0"#),
        (r#""orbs":4.0"#, r#""orbs":0.0"#),
    ] {
        assert_eq!(json.matches(sound).count(), 1, "{json}");
        let price = serde_json::from_str(&json.replace(sound, broken)).expect("a price read");
        assert!(!comes_back(price), "{broken}");
    }
}

#[test]
fn the_items_that_cant_be_read_any_more_are_left_out_and_fifty_kept() {
    let texts: Vec<_> = (0..REMEMBERED)
        .map(|n| ring(&format!("Loop {n}")))
        .collect();
    let mut kept = history(&texts).to_keep();
    let broken = |text: &str| KeptItem {
        text: text.to_owned(),
        ..kept.items[0].clone()
    };
    let not_an_item = broken("a text");
    let unreadable = broken("Item Class: Rings\nWoe Loop");
    kept.items.insert(0, not_an_item);
    kept.items.insert(1, unreadable);
    kept.items.push(kept.items[2].clone());

    let back = restored(kept);

    let newest_first: Vec<_> = (0..REMEMBERED).rev().map(|n| format!("Loop {n}")).collect();
    assert_eq!(names(&back), newest_first);
}

/// Two launches later, the clipboard may still hold it.
#[test]
fn the_last_copy_cleared_is_known_until_another_one() {
    let directory = TestDirectory::new("item-history-cleared");
    let woe = Some(ring("Woe Loop"));
    let mut cleared = history(&[ring("Doom Loop"), ring("Woe Loop")]);
    cleared.clear();
    HistoryFile::in_directory(Some(directory.0.clone())).save(cleared.to_keep());

    for _ in 0..2 {
        let mut file = HistoryFile::in_directory(Some(directory.0.clone()));
        let kept = file.load();
        assert_eq!(kept.last_copy, woe);
        let back = restored(kept);
        assert_eq!(back.len(), 0);
        file.save(back.to_keep());
    }

    let mut file = HistoryFile::in_directory(Some(directory.0.clone()));
    let _ = file.load();
    file.save(history(&[ring("Doom Loop")]).to_keep());
    assert_eq!(loaded(&directory).last_copy, Some(ring("Doom Loop")));
}

/// The file of a launch, in `directory`.
fn launch(directory: &TestDirectory) -> HistoryFile {
    HistoryFile::in_directory(Some(directory.0.clone()))
}

/// The history of a launch, read from the file of `directory`.
fn loaded(directory: &TestDirectory) -> KeptHistory {
    launch(directory).load()
}

/// The names of the files of `directory`, in order.
fn files_of(directory: &TestDirectory) -> Vec<String> {
    let files = fs::read_dir(&directory.0).expect("a folder");
    let names = files.map(|file| file.expect("a file").file_name().into_string());
    let mut names: Vec<_> = names.collect::<Result<_, _>>().expect("names");
    names.sort();
    names
}

#[test]
fn the_history_is_saved_a_few_seconds_after_the_launch_then_every_half_minute() {
    let directory = TestDirectory::new("item-history-schedule");
    let first = history(&[ring("Woe Loop")]).to_keep();
    let second = history(&[ring("Doom Loop"), ring("Woe Loop")]).to_keep();
    launch(&directory).save(first.clone());
    let mut file = launch(&directory);
    let _ = file.load();
    let start = Instant::now();
    let mut save_after = |seconds, history: &KeptHistory| {
        let now = start + Duration::from_secs(seconds);
        file.save_when_due(now, || history.clone()).as_secs()
    };

    assert_eq!(save_after(0, &first), 5);
    assert_eq!(save_after(4, &first), 1);
    assert_eq!(files_of(&directory), [LOADING_FILE], "it may still fail");
    assert_eq!(save_after(5, &first), 30);
    assert_eq!(files_of(&directory), [KEPT_FILE]);

    assert_eq!(save_after(34, &second), 1);
    assert_eq!(loaded_copy(&directory), first);
    // A frame late: the next one is counted from it.
    assert_eq!(save_after(37, &second), 30);
    assert_eq!(loaded_copy(&directory), second);
}

/// What the file of `directory` holds now, read without a launch.
fn loaded_copy(directory: &TestDirectory) -> KeptHistory {
    files::read_versioned_json(&directory.0.join(KEPT_FILE), VERSION, MAX_BYTES)
        .expect("a file read")
        .expect("a file of this version")
}

/// An antivirus may hold the file: the next launch would take this one for a failed one.
#[test]
fn a_history_whose_file_doesnt_take_its_name_back_is_written_again() {
    let directory = TestDirectory::new("item-history-name-lost");
    let kept = history(&[ring("Woe Loop")]).to_keep();
    launch(&directory).save(kept.clone());
    let mut file = launch(&directory);
    let _ = file.load();
    fs::remove_file(directory.0.join(LOADING_FILE)).expect("a file being read");

    file.save(kept.clone());

    assert_eq!(loaded(&directory), kept);
}

/// A full disk, then room again, and nothing copied in between.
#[test]
fn a_history_that_couldnt_be_written_is_written_by_the_next_save() {
    let directory = TestDirectory::new("item-history-full-disk");
    let in_the_way = directory.0.join(KEPT_FILE);
    fs::create_dir_all(&in_the_way).expect("a folder in the way");
    let kept = history(&[ring("Woe Loop")]).to_keep();
    let mut file = launch(&directory);

    file.save(kept.clone());
    fs::remove_dir(&in_the_way).expect("the way free");
    file.save(kept.clone());

    assert_eq!(loaded(&directory), kept);
}

#[test]
fn the_items_saved_are_those_of_the_next_launch() {
    let directory = TestDirectory::new("item-history");
    let mut history = history(&[ring("Doom Loop"), ring("Woe Loop")]);
    last(&mut history).filters.set(ITEM_LEVEL, filter("75", ""));
    last(&mut history).price = CopyPrice::Kept(currency());
    let mut file = HistoryFile::in_directory(Some(directory.0.clone()));
    assert_eq!(file.load(), KeptHistory::default(), "the first launch");

    file.save(history.to_keep());

    assert_eq!(loaded(&directory), history.to_keep());
}

#[test]
fn the_file_is_written_only_when_the_history_changed() {
    let directory = TestDirectory::new("item-history-unchanged");
    let path = directory.0.join(KEPT_FILE);
    let mut history = history(&[ring("Woe Loop")]);
    let mut file = HistoryFile::in_directory(Some(directory.0.clone()));

    file.save(KeptHistory::default());
    assert!(!path.exists(), "nothing copied yet");
    file.save(history.to_keep());
    fs::remove_file(&path).expect("a file written");
    file.save(history.to_keep());
    assert!(!path.exists(), "nothing changed");
    last(&mut history).filters.set(ITEM_LEVEL, filter("75", ""));
    file.save(history.to_keep());
    assert!(path.exists(), "a filter changed");

    let mut file = HistoryFile::in_directory(Some(directory.0.clone()));
    let kept = file.load();
    file.save(kept.clone());
    fs::remove_file(&path).expect("a file with its name back");
    file.save(kept);
    assert!(!path.exists(), "nothing changed since the launch");
}

/// An item that a new version can't read without a crash would crash every launch: from the file, or
/// from the clipboard, which may still hold the last one copied.
#[test]
fn a_launch_that_fails_leaves_the_next_ones_without_the_history_but_for_its_last_copy() {
    let directory = TestDirectory::new("item-history-failed");
    let kept = history(&[ring("Doom Loop"), ring("Woe Loop")]).to_keep();
    launch(&directory).save(kept.clone());

    let mut failed = launch(&directory);
    assert_eq!(failed.load(), kept);
    assert_eq!(files_of(&directory), [LOADING_FILE]);
    drop(failed);

    let last_copy_alone = KeptHistory {
        last_copy: Some(ring("Woe Loop")),
        items: Vec::new(),
    };
    for _ in 0..2 {
        let mut next = launch(&directory);
        assert_eq!(next.load(), last_copy_alone);
        next.save(KeptHistory::default());
        assert_eq!(files_of(&directory), [INVALID_FILE, KEPT_FILE]);
    }

    // Those after the next copy keep the history as usual.
    launch(&directory).save(kept.clone());
    for _ in 0..2 {
        let mut file = launch(&directory);
        assert_eq!(file.load(), kept);
        file.save(kept.clone());
        assert_eq!(files_of(&directory), [INVALID_FILE, KEPT_FILE]);
    }
}

#[test]
fn a_file_of_another_version_starts_the_history_again() {
    let directory = TestDirectory::new("item-history-version");
    fs::create_dir_all(&directory.0).expect("a folder");
    let json = r#"{"version": 0, "value": []}"#;
    fs::write(directory.0.join(KEPT_FILE), json).expect("a file");

    assert_eq!(loaded(&directory), KeptHistory::default());
}

/// The next copy would write over the items it may still hold.
#[test]
fn a_file_that_cant_be_read_is_set_aside() {
    for json in ["{", r#"{"version": 1, "value": [{}]}"#] {
        let directory = TestDirectory::new("item-history-unreadable");
        fs::create_dir_all(&directory.0).expect("a folder");
        fs::write(directory.0.join(KEPT_FILE), json).expect("a file");

        let mut file = launch(&directory);
        assert_eq!(file.load(), KeptHistory::default(), "{json}");
        file.save(KeptHistory::default());

        assert_eq!(files_of(&directory), [INVALID_FILE], "{json}");
        let aside = fs::read_to_string(directory.0.join(INVALID_FILE)).expect("a file");
        assert_eq!(aside, json);
    }
}

/// Another shape written is another [`VERSION`].
#[test]
fn the_file_of_this_version_has_this_shape() {
    let kept = |text: &str, price, (key, minimum)| {
        let mut filters = Filters::default();
        filters.set(key, filter(minimum, ""));
        KeptItem {
            text: text.to_owned(),
            copied_at: at(0),
            price: Some(price),
            searched: None,
            filters,
            shape: vec![1, 2],
        }
    };
    let armour = FilterKey::Property(Property::Defence(Defence::Armour));
    let mut ring = kept("a ring", estimate(30.0), (FIRST_LINE, "11"));
    ring.searched = Some(at(60));
    ring.filters.toggle_state(ItemState::Corrupted);
    let items = vec![
        kept(
            "an orb",
            currency(),
            (FilterKey::Pseudo(Pseudo::Life), "40"),
        ),
        kept("a unique", unique(), (armour, "900")),
        ring,
    ];

    let history = KeptHistory {
        last_copy: Some("an orb".to_owned()),
        items,
    };

    let written = serde_json::to_value(&history).expect("a history written");

    let copied_at = json!({"secs_since_epoch": 1_761_400_000, "nanos_since_epoch": 0});
    let rates = json!({"chaos": 20.0, "divine": 400.0});
    let filter = |minimum| json!({"checked": true, "minimum": minimum, "maximum": ""});
    let items = json!([
        {
            "text": "an orb",
            "copied_at": copied_at,
            "price": {"Currency": {"id": "vaal", "snapshot": {
                "one": {"each": 8.0, "count": 1, "own": null},
                "orb": "Exalted",
                "rates": rates,
                "trend": {"change": 1.0, "days": 3},
                "hourly_units": 10,
                "today": 20815,
                "past_days": [
                    null, null, null, null,
                    {"day": 20813, "orbs": 4.0, "units": 12},
                    null,
                ],
            }}},
            "searched": null,
            "filters": {"changed": [[{"Pseudo": "Life"}, filter("40")]], "lit": []},
            "shape": [1, 2],
        },
        {
            "text": "a unique",
            "copied_at": copied_at,
            "price": {"Unique": {
                "exalted": 12.5,
                "offers": 40,
                "trend": {"change": -0.25, "days": 7},
                "rates": rates,
            }},
            "searched": null,
            "filters": {
                "changed": [[{"Property": {"Defence": "Armour"}}, filter("900")]],
                "lit": [],
            },
            "shape": [1, 2],
        },
        {
            "text": "a ring",
            "copied_at": copied_at,
            "price": {"Estimated": {
                "exalted": 30.0,
                "counted": 5,
                "cheapest": 20.0,
                "dearest": 45.5,
                "total": 120,
                "rates": rates,
                "page_median": 60.0,
                "searched_catalyst": "Mana",
            }},
            "searched": {"secs_since_epoch": 1_761_400_060, "nanos_since_epoch": 0},
            "filters": {
                "changed": [[{"Stat": {"modifier": 0, "line": 0}}, filter("11")]],
                "lit": ["Corrupted"],
            },
            "shape": [1, 2],
        },
    ]);
    assert_eq!(written, json!({"last_copy": "an orb", "items": items}));
    let read: KeptHistory = serde_json::from_value(written).expect("a history read");
    assert_eq!(read, history);
}

/// Compares what the file holds for each variant named, all those of the type: one added doesn't
/// compile until it is named here.
macro_rules! assert_written_as {
    ($type:ident { $($variant:ident $(($value:expr))? => $written:tt),+ $(,)? }) => {{
        let _ = |value: $type| match value { $($type::$variant { .. } => ()),+ };
        $(
            let written = serde_json::to_value($type::$variant $(($value))?);
            assert_eq!(written.expect("a variant written"), json!($written));
        )+
    }};
}

/// The names of the code are those of the file: one changed is another [`VERSION`].
#[test]
fn the_file_of_this_version_has_these_names() {
    assert_written_as!(FilterKey {
        Stat(StatKey { modifier: 1, line: 2 }) => {"Stat": {"modifier": 1, "line": 2}},
        BaseType => "BaseType",
        Rarity => "Rarity",
        Property(Property::ItemLevel) => {"Property": "ItemLevel"},
        Pseudo(Pseudo::Life) => {"Pseudo": "Life"},
        OpenPlaces(Affix::Prefix) => {"OpenPlaces": "Prefix"},
    });
    assert_written_as!(Property {
        ItemLevel => "ItemLevel",
        Sockets => "Sockets",
        Quality => "Quality",
        RequiredLevel => "RequiredLevel",
        PhysicalDps => "PhysicalDps",
        ElementalDps => "ElementalDps",
        Defence(Defence::Armour) => {"Defence": "Armour"},
        WaystoneTier => "WaystoneTier",
        Waystone(WaystoneProperty::Revives) => {"Waystone": "Revives"},
        GemLevel => "GemLevel",
        GemSockets => "GemSockets",
    });
    assert_written_as!(Affix {
        Prefix => "Prefix",
        Suffix => "Suffix",
    });
    assert_written_as!(Defence {
        Armour => "Armour",
        Evasion => "Evasion",
        EnergyShield => "EnergyShield",
        Block => "Block",
        RunicWard => "RunicWard",
    });
    assert_written_as!(WaystoneProperty {
        Revives => "Revives",
        ItemRarity => "ItemRarity",
        PackSize => "PackSize",
        MonsterRarity => "MonsterRarity",
        MonsterEffectiveness => "MonsterEffectiveness",
        DropChance => "DropChance",
    });
    assert_written_as!(Pseudo {
        ElementalResistance => "ElementalResistance",
        ChaosResistance => "ChaosResistance",
        Life => "Life",
        Mana => "Mana",
        Strength => "Strength",
        Dexterity => "Dexterity",
        Intelligence => "Intelligence",
        AllAttributes => "AllAttributes",
        ItemRarity => "ItemRarity",
        UnrevealedModifiers => "UnrevealedModifiers",
    });
    assert_written_as!(ItemState {
        Corrupted => "Corrupted",
        TwiceCorrupted => "TwiceCorrupted",
        Sanctified => "Sanctified",
        Fractured => "Fractured",
        Mirrored => "Mirrored",
        Unidentified => "Unidentified",
    });
    assert_written_as!(Catalyst {
        Life => "Life",
        Mana => "Mana",
        Defence => "Defence",
        Physical => "Physical",
        Fire => "Fire",
        Cold => "Cold",
        Lightning => "Lightning",
        Chaos => "Chaos",
        Attack => "Attack",
        Caster => "Caster",
        Speed => "Speed",
        Attribute => "Attribute",
        Minion => "Minion",
    });
    assert_written_as!(Orb {
        Divine => "Divine",
        Chaos => "Chaos",
        Exalted => "Exalted",
    });
}

/// The time the thread of the window spends on the file, on the 50 longest test items. In the
/// `target` folder: the temporary one may be in memory, where a write waits for no disk.
///
/// Run with `cargo test --release how_long_the_file -- --ignored --nocapture`. On 2026-12-31, on the
/// solid-state disk of the owner (Btrfs), for 56 KB: written in 1.1 ms, 2.7 ms at most; read in
/// 9.8 ms, 10.4 ms at most.
#[test]
#[ignore = "a measure, run by hand in a release build"]
fn how_long_the_file_takes_to_read_and_to_write() {
    const RUNS: usize = 20;
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/target/measure-item-history");
    let directory = TestDirectory(directory.into());
    let mut texts: Vec<_> = test_items::texts().map(str::to_owned).collect();
    texts.sort_by_key(|text| std::cmp::Reverse(text.len()));
    texts.truncate(REMEMBERED);
    let mut history = history(&texts);
    let mut times: [Vec<Duration>; 2] = Default::default();
    for run in 0..RUNS {
        last(&mut history).copied_at = at(run as u64);

        let start = Instant::now();
        launch(&directory).save(history.to_keep());
        times[0].push(start.elapsed());

        let start = Instant::now();
        let back = restored(loaded(&directory));
        times[1].push(start.elapsed());
        assert_eq!(back.len(), REMEMBERED);
        // The name a launch gives it, taken back for the next run.
        fs::rename(directory.0.join(LOADING_FILE), directory.0.join(KEPT_FILE)).expect("a file");
    }
    let bytes = fs::metadata(directory.0.join(KEPT_FILE))
        .expect("a file")
        .len();
    println!("{REMEMBERED} items, {bytes} bytes");
    for (name, mut times) in ["written", "read"].into_iter().zip(times) {
        times.sort();
        println!(
            "{name}: median {:?}, longest {:?}",
            times[RUNS / 2],
            times[RUNS - 1]
        );
    }
}

#[test]
fn every_test_item_comes_back_with_its_text_and_its_lines() {
    let texts: Vec<_> = test_items::texts().map(str::to_owned).collect();
    for texts in texts.chunks(REMEMBERED) {
        let kept = history(texts).to_keep();

        let back = restored(kept.clone());

        assert_eq!(back.to_keep(), kept);
        assert_eq!(kept.items.len(), texts.len());
    }
}
