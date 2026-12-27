//! What the tests of the stats share: the items they parse, the rows they decide, and the
//! texts these rows are compared with.

use super::model::{
    AffixFill, AffixRoom, Filled, Filtering, Group, Limit, ModifierTier, Row, Stat, StatFilter,
    StatRoll, StatText, TierRow, TierWord, WordTip,
};
use super::rolls::ranges_text;
use super::{LineFacts, Stats};
use crate::filters::{FilterKey, Filters, Half};
use crate::item::{Affix, CopiedItem, Item, NoTier, PartTier, Range, Rarity, StatLine};
use crate::roll_difference::CopiedLines;
use crate::settings::{CheckedTiers, FilterSettings, FilterStart, PseudoTotals};
use crate::tier_rolls::TierRolls;
use crate::trade::stat_checks::StatChecks;
use crate::trade::stat_filters::LineStats;
use crate::{format, game_data};

pub(super) fn parse(text: &str) -> Item {
    Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read")
}

/// The lines of a stat written on several lines, a ` / ` between them.
fn lines_text(lines: &[StatLine]) -> String {
    let texts: Vec<_> = lines.iter().map(|line| line.text.as_str()).collect();
    texts.join(" / ")
}

/// The rows of `item`, its lines read in English.
pub(super) fn rows(item: &Item) -> Vec<Row<'_>> {
    rows_of(item, base_type(item))
}

/// The rows of `item` of the base type `base_type`, its lines read in English: the base type
/// of a magic item is found among the names of the trade site.
pub(super) fn rows_of<'a>(item: &'a Item, base_type: Option<&'a str>) -> Vec<Row<'a>> {
    rows_with(item, base_type, FilterSettings::default())
}

/// The settings of the filters with the pseudo totals hidden.
pub(super) fn totals_hidden() -> FilterSettings {
    FilterSettings {
        pseudo_totals: PseudoTotals::Hidden,
        ..FilterSettings::default()
    }
}

/// The settings of the filters starting at `percent` of the values of the item.
pub(super) fn starting_at(percent: u8) -> FilterSettings {
    FilterSettings {
        start: FilterStart::try_from(percent).expect("a share"),
        ..FilterSettings::default()
    }
}

/// The settings of the filters with the lines of a rare of the `tiers` checked at first.
pub(super) fn checking(tiers: CheckedTiers) -> FilterSettings {
    FilterSettings {
        checked_tiers: tiers,
        ..FilterSettings::default()
    }
}

/// The lines of the modifiers of `item` whose filter starts checked with the `settings`, in
/// the order of its rows, as the game writes them: those of every group, its implicit
/// modifiers, runes and enchantments too.
pub(super) fn checked_lines(item: &Item, settings: FilterSettings) -> Vec<String> {
    rows_with(item, base_type(item), settings)
        .into_iter()
        .filter_map(|row| {
            let Row::Stat(stat) = row else {
                return None;
            };
            let is_line = matches!(stat.key, FilterKey::Stat(_));
            let is_checked = stat.filtering.filter().is_some_and(|filter| filter.checked);
            (is_line && is_checked).then(|| {
                stat_text(Stat {
                    filtering: Filtering::None,
                    roll: None,
                    ..stat
                })
            })
        })
        .collect()
}

/// The rows of [`rows_of`], their filters shaped by the `settings`.
pub(super) fn rows_with<'a>(
    item: &'a Item,
    base_type: Option<&'a str>,
    settings: FilterSettings,
) -> Vec<Row<'a>> {
    let lines = CopiedLines::new(
        item.language(),
        item.modifiers(),
        &LineStats::default(),
        None,
    );
    let stats = LineStats::new(item, item.modifiers(), None);
    let tiers = TierRolls::new(
        item.language(),
        item.modifiers(),
        base_type,
        item.item_level(),
    );
    super::rows(
        item,
        LineFacts {
            copied_lines: &lines,
            line_stats: &stats,
            tier_rolls: &tiers,
        },
        base_type,
        settings,
    )
}

/// The stats of `item`, their filters shaped by the `settings`.
pub(super) fn stats_with(item: &Item, settings: FilterSettings) -> Stats<'_> {
    Stats {
        item,
        base_type: base_type(item),
        rows: rows_with(item, base_type(item), settings),
    }
}

/// The stats of `item`, their filters shaped by the settings of the first launch.
pub(super) fn stats_of(item: &Item) -> Stats<'_> {
    stats_with(item, FilterSettings::default())
}

/// The base type the search of `item` looks for, among its filters: none for a unique.
pub(super) fn base_type(item: &Item) -> Option<&str> {
    (item.rarity() != Rarity::Unique).then(|| item.base_type())
}

/// The rows of `item` as texts, as [`row_texts`] writes them.
pub(super) fn texts(item: &Item) -> Vec<String> {
    row_texts(rows(item))
}

/// The rows as texts: a title (`Prefixes 2/3`; `Defences at 20%` when its numbers were brought
/// to that quality), a note, or a stat,
/// first `■ ` for a checked filter, `□ ` for an unchecked one or `⊘ ` for a line the trade
/// site can't search, then its minimum or its maximum and its roll (`■ +55 to maximum Life
/// ≥55 [40–60 0.75]`, `■ 18% reduced Movement Speed ≤18`, a line of a prefix or suffix
/// with its bar over every tier and, under its last line, its tier, its ranges and its
/// origin: `■ +86 to maximum Life ≥77 [0.37 T7 85–99]`, `[0.80 T2 71–79 Desecrated]`; the
/// tiers of a line that can be a prefix or a suffix, each row after a ` / `, its origin a
/// row of its own: `[T1 16–19 AffixPrefix / T1 15–18 AffixSuffix / Desecrated]`; the word
/// after the ranges followed by its tooltip, and two neighbouring tiers `T1/T2 155–179`); last,
/// the tag of the radius of a line of a Time-Lost jewel, `<Small>`.
pub(super) fn row_texts<'a>(rows: impl IntoIterator<Item = Row<'a>>) -> Vec<String> {
    // `2/3`, the count alone, `6`, or with the most places open while modifiers without affix
    // take some: `1/3 ≤1`.
    let fill = |fill: AffixFill| {
        let AffixFill { filled, room, .. } = fill;
        match room {
            None => filled.to_string(),
            Some(AffixRoom {
                max,
                open_at_most: None,
            }) => format!("{filled}/{max}"),
            Some(AffixRoom {
                max,
                open_at_most: Some(open),
            }) => format!("{filled}/{max} ≤{open}"),
        }
    };
    let raised = |title: &str, quality: Option<u32>| match quality {
        Some(quality) => format!("{title} at {quality}%"),
        None => title.to_owned(),
    };
    rows.into_iter()
        .map(|row| match row {
            Row::Group(Group::Prefixes(filled)) => format!("Prefixes {}", fill(filled)),
            Row::Group(Group::Suffixes(filled)) => format!("Suffixes {}", fill(filled)),
            Row::Group(Group::Weapon { raised_to_quality }) => raised("Weapon", raised_to_quality),
            Row::Group(Group::Defences { raised_to_quality }) => {
                raised("Defences", raised_to_quality)
            }
            Row::Group(group) => format!("{group:?}"),
            Row::UnrevealedNote => "Unrevealed note".to_owned(),
            Row::TradeCopyNote => "Trade copy note".to_owned(),
            Row::UncertainTierNote => "Uncertain tier note".to_owned(),
            Row::SanctifiedNote => "Sanctified note".to_owned(),
            Row::UniqueRollsNote => "Unique rolls note".to_owned(),
            Row::Stat(stat) => stat_text(stat),
        })
        .collect()
}

/// A stat as [`row_texts`] writes it: its check, its text, its limit, its roll and the tag of
/// its radius.
fn stat_text(stat: Stat<'_>) -> String {
    let Stat {
        text,
        filtering,
        roll,
        ..
    } = stat;
    let check = match filtering {
        Filtering::Unsearchable => "⊘ ",
        Filtering::Filter(StatFilter { checked: true, .. }) => "■ ",
        Filtering::Filter(StatFilter { checked: false, .. }) => "□ ",
        Filtering::None => "",
    };
    let limit = filtering
        .filter()
        .and_then(|filter| filter.limit)
        .map(|limit| {
            let sign = match limit.filled {
                Filled::Half(Half::Minimum) => '≥',
                Filled::Half(Half::Maximum) => '≤',
                Filled::Both => '=',
            };
            format!(" {sign}{}", format::number(limit.value))
        })
        .unwrap_or_default();
    let roll = match roll {
        None => String::new(),
        Some(StatRoll::Bar {
            share,
            ranges,
            origin,
        }) => {
            let origin = origin
                .map(|origin| format!(" {origin:?}"))
                .unwrap_or_default();
            format!(" [{} {share:.2}{origin}]", ranges_text(&ranges))
        }
        Some(StatRoll::Affix {
            share,
            tier,
            origin,
        }) => {
            let share = share.map(|share| format!("{share:.2}"));
            let tier = tier.as_deref().map(tier_row_text);
            let origin = origin.map(|origin| format!("{origin:?}"));
            let parts: Vec<String> = [share, tier, origin].into_iter().flatten().collect();
            format!(" [{}]", parts.join(" "))
        }
        Some(StatRoll::Tiers { rows, origin }) => {
            // The origin on a line of its own, after the tiers.
            let rows: Vec<String> = rows
                .iter()
                .map(tier_row_text)
                .chain(origin.map(|origin| format!("{origin:?}")))
                .collect();
            format!(" [{}]", rows.join(" / "))
        }
        Some(StatRoll::WaystoneTier(tier)) => format!(" [Waystone T{tier}]"),
    };
    let radius = text
        .radius_skills()
        .map(|skills| format!(" <{skills:?}>"))
        .unwrap_or_default();
    let text = match text {
        StatText::Line(line) | StatText::RadiusLine { line, .. } => line.to_owned(),
        StatText::Lines(lines) => lines_text(lines),
        StatText::BaseType { base_type, .. } => format!("Base: {base_type}"),
        StatText::Rarity(rarity) => format!("Rarity: {rarity:?}"),
        StatText::Property(property, value) => {
            format!("{property:?}: {}", format::number(value))
        }
        StatText::CatalystQuality(kind, value) => {
            let kind = kind
                .catalyst
                .map_or_else(|| kind.words.clone(), |catalyst| format!("{catalyst:?}"));
            format!("{kind} quality: {}", format::number(value))
        }
        StatText::Pseudo(pseudo, value) => {
            format!("{pseudo:?}: {}", format::number(value))
        }
        StatText::Unrevealed(affix) => format!("Unrevealed {affix:?}"),
    };
    format!("{check}{text}{limit}{roll}{radius}")
}

/// A tier under a line as [`row_texts`] writes it: `T1/T2 155–179`, then its word and its
/// tooltip, `AffixSuffix AddedUpWithPrefix`, `Hybrid (with +195 to Accuracy Rating)`, `Hybrid
/// (with 75–79 of 258% increased Physical Damage)`; the lord before the word, `Amanamu
/// AffixPrefix`, and a tier written in the style of its word between braces, `{T2 AffixSuffix}`.
fn tier_row_text(row: &TierRow) -> String {
    let tier = tier_text(&row.tier);
    let tier = match row.better {
        Some(better) => format!("T{better}/{tier}"),
        None => tier,
    };
    let word = row.word.map(|word| match word {
        TierWord::Affix { affix, lord, .. } => {
            let lord = lord.map(|lord| format!("{} ", lord.name()));
            format!("{}Affix{affix:?}", lord.unwrap_or_default())
        }
        TierWord::Hybrid(Some(affix)) => format!("Hybrid{affix:?}"),
        TierWord::Hybrid(None) => "Hybrid".to_owned(),
        TierWord::NoTier(NoTier::InDoubt) => "TierUncertain".to_owned(),
        TierWord::NoTier(NoTier::NoModifier) => "TierNotFound".to_owned(),
    });
    let tip = row.tip.as_ref().map(|tip| match tip {
        WordTip::Text(message) => format!("{message:?}"),
        WordTip::HybridLines(lines) => format!("(with {})", lines.join(" and ")),
        WordTip::HybridPart { ranges, line } => {
            format!("(with {} of {line})", ranges_text(ranges))
        }
    });
    let currency = row.currency.map(|currency| format!("{currency:?}"));
    let text = [Some(tier), word, tip, currency]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    // A tier written in the style of its word, between braces.
    if row.is_tier_in_word() {
        format!("{{{text}}}")
    } else {
        text
    }
}

/// A tier as [`row_texts`] writes it: `T1 15–18`, `15–18` for a modifier of one tier only.
fn tier_text(tier: &ModifierTier) -> String {
    let number = tier.number.map(|number| format!("T{number}"));
    [number.unwrap_or_default(), ranges_text(&tier.ranges)]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// `item`, copied from the in-game trade, read again with the tiers found from its values,
/// as the session does.
pub(super) fn read_again(mut item: Item) -> Item {
    let stats = LineStats::new(&item, item.modifiers(), None);
    let trade_item = crate::game_data::TradeItem {
        base: crate::game_data::ItemBase {
            language: item.language(),
            base_type: item.base_type(),
            item_level: item.item_level(),
        },
        limits: stats.affix_limits(&item),
        is_sanctified: item.has_state(crate::item::ItemState::Sanctified),
    };
    let modifiers = crate::game_data::with_trade_tiers(&trade_item, item.modifiers());
    item.set_modifiers(modifiers);
    item
}

/// `item`, a unique copied from the in-game trade, with the rolls poe2scout writes for Soul
/// Tether.
pub(super) fn with_soul_tether_rolls(mut item: Item) -> Item {
    let modifiers = game_data::with_unique_rolls(
        item.language(),
        item.modifiers(),
        &game_data::soul_tether_modifiers(),
        None,
    );
    item.set_modifiers(modifiers);
    item
}

/// The last stat of `rows`, before the titles without a modifier and the notes.
pub(super) fn last_stat<'r, 'a>(rows: &'r [Row<'a>]) -> &'r Row<'a> {
    rows.iter()
        .rfind(|row| matches!(row, Row::Stat(_)))
        .expect("a stat")
}

/// The limit of the filter of `row`.
pub(super) fn limit(row: &Row<'_>) -> Limit {
    match row {
        Row::Stat(Stat {
            filtering:
                Filtering::Filter(StatFilter {
                    limit: Some(limit), ..
                }),
            ..
        }) => *limit,
        row => panic!("{row:?}"),
    }
}

/// The rows of `item` from its first group `title` on.
pub(super) fn texts_from(item: &Item, title: &str) -> Vec<String> {
    let texts = texts(item);
    let start = texts
        .iter()
        .position(|text| text.starts_with(title))
        .unwrap_or_else(|| panic!("{title}: {texts:?}"));
    texts[start..].to_vec()
}

/// A part of a split line of `affix` in tier 1, over 1–2.
pub(super) fn part(affix: Affix) -> PartTier {
    PartTier {
        affix,
        tiers: vec![1],
        hides_number: false,
        ranges: vec![Range { min: 1.0, max: 2.0 }],
        currency: None,
    }
}

/// The rows of `texts` from the first group of prefixes, suffixes or explicit modifiers.
pub(super) fn explicit_rows(texts: Vec<String>) -> Vec<String> {
    texts
        .into_iter()
        .skip_while(|text| {
            !["Prefixes", "Suffixes", "Explicit"]
                .iter()
                .any(|group| text.starts_with(group))
        })
        .collect()
}

/// The checks of the filters of `item` by default, as the item view decides them.
pub(super) fn default_checks(item: &Item) -> StatChecks {
    default_checks_with(item, FilterSettings::default())
}

/// The checks of [`default_checks`], the filters shaped by the `settings`.
pub(super) fn default_checks_with(item: &Item, settings: FilterSettings) -> StatChecks {
    let base = base_type(item);
    let lines = CopiedLines::new(
        item.language(),
        item.modifiers(),
        &LineStats::default(),
        None,
    );
    let line_stats = LineStats::new(item, item.modifiers(), None);
    let tiers = TierRolls::new(item.language(), item.modifiers(), base, item.item_level());
    let stats = Stats::new(
        item,
        LineFacts {
            copied_lines: &lines,
            line_stats: &line_stats,
            tier_rolls: &tiers,
        },
        base,
        settings,
    );
    let all = stats.filters(&Filters::default());
    StatChecks::of(&line_stats.search_filters(&all), &line_stats, &all)
}

/// A rare item of `base`, of the item `class`, as the in-game trade copies it, without
/// header nor range: `top`, its properties, then its modifier `lines`.
pub(super) fn rare_item(base: &str, class: &str, top: &str, lines: &str) -> Item {
    parse(&format!(
        "Item Class: {class}\nRarity: Rare\nGale Coil\n{base}\n--------\n{top}\
         Item Level: 80\n--------\n{lines}"
    ))
}
