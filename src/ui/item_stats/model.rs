//! The rows of the stats as they are decided, before they are drawn: the small titles, the
//! stats with their text, their filter and their roll, the tiers written under a line.

use std::borrow::Cow;

use super::property_value;
use crate::filters::{self, Filter, FilterKey, Half, Property};
use crate::format;
use crate::i18n::{Message, Translator};
use crate::item::{
    self, Affix, AffixTier, Currency, Lord, Modifier, ModifierOrigin, NoTier, PartTier,
    QualityKind, RadiusSkills, Range, Rarity, StatLine, TierFromValues,
};
use crate::settings::FilterStart;
use crate::tier_rolls::TierSpan;
use crate::trade::pseudo::Pseudo;

/// A small title of the stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Group {
    /// The filters of a rare, magic or normal item itself
    /// ([`item_filters`](super::properties::item_filters)).
    Item,
    /// The DPS of a weapon.
    Weapon {
        /// The quality its physical DPS was brought to, in percent, said after its title:
        /// none when it is the one of the item.
        raised_to_quality: Option<u32>,
    },
    /// The defences of an armour piece or a shield.
    Defences {
        /// The quality its numbers were brought to, in percent, said after its title: none
        /// when they are those the item shows.
        raised_to_quality: Option<u32>,
    },
    /// The properties of a waystone.
    Waystone,
    /// The level, the quality and the sockets of a skill gem.
    Gem,
    /// The totals the trade site adds up from several lines.
    Pseudo,
    /// The enchantments, and the modifiers added by the corruption.
    Enchant,
    Runes,
    Implicit,
    Prefixes(AffixFill),
    Suffixes(AffixFill),
    /// The explicit modifiers of a magic or rare item whose header doesn't tell their affix:
    /// a header the parser doesn't know, or lines before the first header.
    Explicit,
    /// The modifiers of a unique, no prefix nor suffix.
    Unique,
}

/// The fill of the prefixes, or of the suffixes, of an item: beside the title of their group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AffixFill {
    /// How many the item has, their affix known.
    pub(super) filled: u32,
    /// The room they fill; none for a corrupted waystone, its count alone
    /// ([`crate::game_data::AffixLimits::counted_only`]).
    pub(super) room: Option<AffixRoom>,
    /// Whether the search can ask for the places open in that room, a filter
    /// ([`OpenPlaces`](super::open_places::OpenPlaces)): on an item that can still be crafted.
    pub(super) can_search_open: bool,
}

impl AffixFill {
    /// The places it has open, when one is open or may be: none in a room that is full, nor
    /// without room.
    pub(super) fn open(self) -> Option<OpenCount> {
        let AffixRoom { max, open_at_most } = self.room?;
        let open = match open_at_most {
            None => OpenCount::Exactly(max.saturating_sub(self.filled)),
            Some(most) => OpenCount::AtMost(most),
        };
        let (OpenCount::Exactly(count) | OpenCount::AtMost(count)) = open;
        (count > 0).then_some(open)
    }
}

/// The room an item has for its prefixes, or for its suffixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AffixRoom {
    /// The most it can have.
    pub(super) max: u32,
    /// The most places open while modifiers of the item have no affix known, in **Explicit**,
    /// which take places the fill doesn't count; none when every modifier has its affix, the
    /// places left being then all open.
    pub(super) open_at_most: Option<u32>,
}

/// The places an affix has open, one at least: after its fill, "2 of 3 · 1 open".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OpenCount {
    /// Every place left, each modifier of the item having its affix known: "2 open".
    Exactly(u32),
    /// A most, while modifiers without affix known take places the fill doesn't count: "up to
    /// 2 open".
    AtMost(u32),
}

/// The word after the roll of a modifier: its origin, as the game writes it, or the currency
/// that adds it, which the modifier tables tell. Written as the word alone in a debug output
/// (`Desecrated`, `Essence`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    Written(ModifierOrigin),
    Currency(Currency),
}

impl Origin {
    /// The word after a prefix or suffix of `origin` that `currency` adds: the currency, an
    /// essence (which the game writes as an ordinary modifier) or an alloy (crafted), so that a
    /// line without tier says why; its origin otherwise, also for a modifier of a currency
    /// fractured or desecrated.
    fn of_affix(origin: Option<ModifierOrigin>, currency: Option<Currency>) -> Option<Self> {
        match (origin, currency) {
            (None | Some(ModifierOrigin::Crafted), Some(currency)) => {
                Some(Self::Currency(currency))
            }
            (origin, _) => origin.map(Self::Written),
        }
    }

    /// The word after the prefix or suffix `modifier` that `currency` adds ([`Self::of_affix`]);
    /// for a line that adds up two modifiers, the currency of a part follows the tier of that
    /// part, in place of "Crafted" under the line.
    pub(super) fn of_modifier(modifier: &Modifier, currency: Option<Currency>) -> Option<Self> {
        match &modifier.tier_from_values {
            Some(TierFromValues::Split { whole, added, .. })
                if whole.currency.or(added.currency).is_some() =>
            {
                let crafted = Some(ModifierOrigin::Crafted);
                modifier
                    .origin
                    .filter(|&origin| Some(origin) != crafted)
                    .map(Self::Written)
            }
            Some(
                TierFromValues::Split { .. }
                | TierFromValues::EitherAffix { .. }
                | TierFromValues::NoTier(_),
            )
            | None => Self::of_affix(modifier.origin, currency),
        }
    }
}

impl std::fmt::Debug for Origin {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Written(origin) => origin.fmt(formatter),
            Self::Currency(currency) => currency.fmt(formatter),
        }
    }
}

/// The roll of a stat, the lines its tooltips name borrowed from the item.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum StatRoll<'a> {
    /// Where its value falls in its ranges, from 0 to 1, and the ranges; then, under the last
    /// line of a Vaal modifier of a unique, its origin.
    Bar {
        share: f32,
        ranges: Vec<Range>,
        origin: Option<Origin>,
    },
    /// A line of a prefix or a suffix: where its value falls over every tier of its modifier
    /// on the base, from 0 to 1, when the modifier tables know them; under the last line of the
    /// modifier, its tier and the ranges of that tier, of all its lines for a hybrid, so that it
    /// reads as one modifier, then its origin when it is desecrated, fractured or crafted, or the
    /// currency that adds it (an essence, an alloy). Also the origin alone under a line of a
    /// unique that never varies (a fixed Vaal modifier), without bar nor tier. Under the other
    /// lines of a hybrid whose part a line adds up, the tier of the hybrid, "Hybrid" after its
    /// ranges. Boxed, so that a row stays small.
    Affix {
        share: Option<f32>,
        tier: Option<Box<TierRow<'a>>>,
        origin: Option<Origin>,
    },
    /// Under the last line of a modifier copied from the in-game trade that can be a prefix or
    /// a suffix: the tier of each and its ranges, one under the other, a word after the ranges
    /// ("Prefix"), without bar; then its origin on a line of its own, since the line has it
    /// whichever affix it is. The same under a line that adds up two modifiers, for the tier
    /// of each.
    Tiers {
        rows: Vec<TierRow<'a>>,
        origin: Option<Origin>,
    },
    /// Under the filter of the tier of a waystone: a bar of its tier over every tier, then the
    /// tier, both in the color of the tier, which tells how dangerous the map is.
    WaystoneTier(u32),
}

/// The tier of a prefix or suffix, written by the advanced copy or found from the values, and
/// the ranges of that tier.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ModifierTier {
    /// 1 is the best; none for a modifier of one tier only on its base, whose T1 would read as
    /// "the best" while it is "the only one".
    pub(super) number: Option<u32>,
    pub(super) ranges: Vec<Range>,
}

/// A tier under a line, or two neighbouring ones, and the word after its ranges.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TierRow<'a> {
    /// The tier, or the worse of two neighbouring tiers.
    pub(super) tier: ModifierTier,
    /// The better of two neighbouring tiers the modifier may be: `T1/T2`.
    pub(super) better: Option<u32>,
    /// In gray after the ranges, or alone for a line without tier.
    pub(super) word: Option<TierWord>,
    /// The tooltip of that word.
    pub(super) tip: Option<WordTip<'a>>,
    /// The currency that adds the part of a line that adds up two modifiers, an essence or an
    /// alloy, named last, as after the ranges of any modifier it adds.
    pub(super) currency: Option<Currency>,
}

/// The word after the ranges of a tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TierWord {
    /// The affix of the tier, "Prefix".
    Affix {
        affix: Affix,
        /// The lord of the Abyss whose modifier it is, named before the affix: "Amanamu Prefix".
        lord: Option<Lord>,
        /// Whether the tier is written with the word, in its style, "T2 Suffix": under a line
        /// that can be a prefix or a suffix, for a tier without range (a fixed value), so that
        /// both read as one (owner's choice on 2026-10-30). Otherwise the tier keeps its color
        /// ("T1 Hybrid suffix" under the other line of a hybrid split from a summed line, whose
        /// T1 the summed line writes too).
        holds_tier: bool,
    },
    /// A hybrid whose part a line adds up with another modifier, on that line and under its
    /// other lines, "Hybrid"; with its affix when that modifier is of the other one, "Hybrid
    /// prefix".
    Hybrid(Option<Affix>),
    /// Why a line has no tier, "Uncertain tier".
    NoTier(NoTier),
}

impl TierWord {
    /// The word of `affix` alone, after the ranges of its tier.
    pub(super) fn of_affix(affix: Affix) -> Self {
        Self::Affix {
            affix,
            lord: None,
            holds_tier: false,
        }
    }

    /// The word in `i18n`, without the tier it may hold.
    fn text(self, i18n: &Translator) -> String {
        let message = match self {
            Self::Affix {
                affix,
                lord: Some(lord),
                ..
            } => return i18n.lord_affix(affix, lord),
            Self::Affix {
                affix: Affix::Prefix,
                ..
            } => Message::AffixPrefix,
            Self::Affix {
                affix: Affix::Suffix,
                ..
            } => Message::AffixSuffix,
            Self::Hybrid(None) => Message::Hybrid,
            Self::Hybrid(Some(Affix::Prefix)) => Message::HybridPrefix,
            Self::Hybrid(Some(Affix::Suffix)) => Message::HybridSuffix,
            Self::NoTier(NoTier::InDoubt) => Message::TierUncertain,
            Self::NoTier(NoTier::NoModifier) => Message::TierNotFound,
        };
        i18n.text(message)
    }
}

/// The tooltip of the word after the ranges of a tier.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum WordTip<'a> {
    /// A sentence: "Added up with the prefix on this line".
    Text(Message),
    /// On the line that adds up the part of a hybrid, its other lines: "With +195 to Accuracy
    /// Rating".
    HybridLines(Vec<&'a str>),
    /// Under the other lines of that hybrid, the ranges of its part and the line that adds it
    /// up: "With 75–79 of 258% increased Physical Damage".
    HybridPart { ranges: Vec<Range>, line: &'a str },
}

impl<'a> TierRow<'a> {
    /// The tier `tier` of a modifier, without word.
    pub(super) fn plain(tier: ModifierTier) -> Self {
        Self {
            tier,
            better: None,
            word: None,
            tip: None,
            currency: None,
        }
    }

    /// In place of the tier of a line copied from the in-game trade that has none, `why`:
    /// "Uncertain tier" for a line in doubt, which the note under the stats explains, or "No
    /// tier found" for a value no modifier holds, rarer, with its tooltip.
    pub(super) fn no_tier(why: NoTier) -> Self {
        let tip = match why {
            NoTier::InDoubt => None,
            NoTier::NoModifier => Some(WordTip::Text(Message::TierNotFoundWhy)),
        };
        Self {
            word: Some(TierWord::NoTier(why)),
            tip,
            ..Self::plain(ModifierTier {
                number: None,
                ranges: Vec::new(),
            })
        }
    }

    /// The tier `found` for one affix of a line that can be either, "Prefix" after its ranges;
    /// without number for a modifier of one tier only, or whose tier the game doesn't write.
    pub(super) fn affix(found: &AffixTier) -> Self {
        Self {
            word: Some(TierWord::Affix {
                affix: found.affix,
                lord: found.lord,
                holds_tier: found.ranges.is_empty(),
            }),
            ..Self::plain(ModifierTier {
                number: found.written(),
                ranges: found.ranges.clone(),
            })
        }
    }

    /// The tiers of a part of a line that adds up two modifiers, over the range of both when
    /// they are two, with `word` and its `tip`.
    pub(super) fn part(
        part: &PartTier,
        word: Option<TierWord>,
        tip: Option<WordTip<'a>>,
    ) -> Option<Self> {
        Self::tiers(part, part.ranges.clone(), word, tip)
    }

    /// The tiers `part` may be, the best first (one, or two neighbouring ones), over `ranges`,
    /// with `word` and its `tip`; without number for a modifier of one tier only, or whose tier
    /// the game doesn't write.
    pub(super) fn tiers(
        part: &PartTier,
        ranges: Vec<Range>,
        word: Option<TierWord>,
        tip: Option<WordTip<'a>>,
    ) -> Option<Self> {
        let worse = part.worst()?;
        Some(Self {
            tier: ModifierTier {
                number: part.worst_written(),
                ranges,
            },
            better: part
                .tiers
                .first()
                .copied()
                .filter(|&better| better != worse),
            word,
            tip,
            currency: part.currency,
        })
    }

    /// Whether its tier is written with its word, in its style ([`TierWord::Affix`]).
    pub(super) fn is_tier_in_word(&self) -> bool {
        match self.word {
            Some(TierWord::Affix { holds_tier, .. }) => holds_tier,
            Some(TierWord::Hybrid(_) | TierWord::NoTier(_)) | None => false,
        }
    }

    /// The words after its ranges, in `i18n`: its word, after its tier when it holds it, "T2
    /// Suffix".
    pub(super) fn words(&self, i18n: &Translator) -> Option<String> {
        let word = self.word?.text(i18n);
        Some(match self.tier.number.filter(|_| self.is_tier_in_word()) {
            Some(number) => format!("{} {word}", format::tier(number)),
            None => word,
        })
    }
}

/// A filter of the search, as it starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StatFilter {
    pub(super) checked: bool,
    /// None for a line that never varies, e.g. a fixed implicit of a rare.
    pub(super) limit: Option<Limit>,
}

/// The limit of a filter at first: its value, the halves of the range field it fills, and the
/// range it stays in, when known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Limit {
    pub(super) value: f64,
    pub(super) filled: Filled,
    pub(super) bounds: Option<Range>,
    /// The rolls the tooltip of the field tells: the range of today of a line with one
    /// number; the field of a line with several holds their average, not a roll.
    pub(super) rolls: Option<Range>,
    /// The tiers of the lowest and of the highest of `rolls`, for a prefix or a suffix, which
    /// the tooltip writes under them: "T13–T1".
    pub(super) tiers: Option<TierSpan>,
    /// Where the limit starts from, which the tooltip of the field writes first: a share of a
    /// value of a rare, magic or normal item, "90 % of 76".
    pub(super) share_of: Option<ShareOf>,
}

/// A limit at a share of a value of the item: the filters starting at `start` of `value`, the
/// value shown in its row (the average of the numbers of a line, the DPS rounded as the item
/// block writes it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ShareOf {
    pub(super) start: FilterStart,
    pub(super) value: f64,
}

impl ShareOf {
    /// The share of the value a limit that fills `filled` stands at, in per cent: the share the
    /// filters start at below the value (90), as far above it on the other side (110). The
    /// minimum of a positive value and the maximum of a negative one are below it; the minimum
    /// of `-15` is `-17`, 110 % of it.
    pub(super) fn percent(self, filled: Filled) -> u8 {
        let start = self.start.percent();
        let is_minimum = match filled {
            Filled::Half(Half::Minimum) | Filled::Both => true,
            Filled::Half(Half::Maximum) => false,
        };
        if is_minimum == (self.value >= 0.0) {
            start
        } else {
            200 - start
        }
    }
}

/// The halves of the range field a limit fills at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Filled {
    /// One half: the maximum for a line better lower, the minimum otherwise.
    Half(Half),
    /// Both, at the same value: the tier of a waystone, "12 – 12", which the player widens.
    Both,
}

/// The characters a number of a stat reaches for its range field to hold four a side.
const WIDE_CHARACTERS: usize = 4;

impl Limit {
    /// A minimum of `value`, with no range to stay in.
    pub(super) fn minimum(value: f64) -> Self {
        Self {
            value,
            filled: Filled::Half(Half::Minimum),
            bounds: None,
            rolls: None,
            tiers: None,
            share_of: None,
        }
    }

    /// A maximum of `value`, with no range to stay in.
    pub(super) fn maximum(value: f64) -> Self {
        Self {
            filled: Filled::Half(Half::Maximum),
            ..Self::minimum(value)
        }
    }

    /// Exactly `value`, a minimum and a maximum, with no range to stay in.
    pub(super) fn exactly(value: f64) -> Self {
        Self {
            filled: Filled::Both,
            ..Self::minimum(value)
        }
    }

    /// A limit at the value `copied` of `line` filling `half`, which rolls in `range`: its
    /// bounds are `range`, widened to hold `copied` for a legacy unique, rolled in a range
    /// that changed since.
    pub(super) fn new(copied: f64, half: Half, range: Option<Range>, line: &StatLine) -> Self {
        Self {
            value: copied,
            filled: Filled::Half(half),
            bounds: range.map(|range| range.holding(copied)),
            rolls: range.filter(|_| line.rolls.len() == 1),
            tiers: None,
            share_of: None,
        }
    }

    /// The limit at `value`, brought back within its bounds.
    pub(super) fn at(self, value: f64) -> Self {
        Self {
            value: self.bounds.map_or(value, |bounds| bounds.clamp(value)),
            ..self
        }
    }

    /// The limit, set at the share `start` of the `value` of the item: the tooltip of its field
    /// says where it starts from.
    pub(super) fn with_share_of(self, start: FilterStart, value: f64) -> Self {
        Self {
            share_of: Some(ShareOf { start, value }),
            ..self
        }
    }

    /// The limit kept within `bounds`, all the values its property can take, widened to hold
    /// its value: an item the checks didn't meet, or of a patch that raised them, keeps it.
    pub(super) fn within(self, bounds: Range) -> Self {
        Self {
            bounds: Some(bounds.holding(self.value)),
            ..self
        }
    }

    /// The minus sign is allowed in the field.
    pub(super) fn allows_minus_sign(self) -> bool {
        self.value < 0.0 || self.bounds.is_some_and(|bounds| bounds.min < 0.0)
    }

    /// The halves of the field hold four characters: a number of its stat reaches them.
    pub(super) fn is_wide(self) -> bool {
        let reaches = |value: f64| filters::limit_text(value).chars().count() >= WIDE_CHARACTERS;
        reaches(self.value)
            || self
                .bounds
                .is_some_and(|bounds| reaches(bounds.min) || reaches(bounds.max))
    }
}

impl StatFilter {
    /// The filter as the player finds it.
    pub(super) fn default_choice(self) -> Filter {
        let mut filter = Filter {
            checked: self.checked,
            minimum: String::new(),
            maximum: String::new(),
            bounds: self.limit.and_then(|limit| limit.bounds),
        };
        if let Some(limit) = self.limit {
            let text = filters::limit_text(limit.value);
            match limit.filled {
                Filled::Half(half) => *filter.text_mut(half) = text,
                Filled::Both => {
                    filter.minimum.clone_from(&text);
                    filter.maximum = text;
                }
            }
        }
        filter
    }
}

/// The tag of the passive `skills` a line of a Time-Lost jewel is granted to, after the range
/// of the line: "Small", "Notable".
pub(super) fn radius_word(skills: RadiusSkills) -> Message {
    match skills {
        RadiusSkills::Small => Message::RadiusSmall,
        RadiusSkills::Notable => Message::RadiusNotable,
    }
}

/// The text of a stat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum StatText<'a> {
    /// A line of a modifier.
    Line(&'a str),
    /// A stat the game writes on several lines, its lines joined by a space, so that nothing
    /// comes between them.
    Lines(&'a [StatLine]),
    /// A line of a Time-Lost jewel, without the words of its radius (`line`), and the whole
    /// line, which names it to a screen reader.
    RadiusLine {
        skills: RadiusSkills,
        line: &'a str,
        whole: &'a str,
    },
    /// The base type, with the item class searched in its place when it is unchecked; none
    /// for a base the game data doesn't know, searched among any base instead.
    BaseType {
        base_type: &'a str,
        class: Option<&'a str>,
    },
    /// The rarity of a normal, magic or rare item, its name drawn in its color.
    Rarity(Rarity),
    /// A property of the item, with its value.
    Property(Property, f64),
    /// The quality of a catalyst, with its kind.
    CatalystQuality(&'a QualityKind, f64),
    Pseudo(Pseudo, f64),
    /// A desecrated modifier not revealed yet, of its affix.
    Unrevealed(Affix),
}

impl<'a> StatText<'a> {
    /// A line of a modifier, without the words of its radius for a line of a Time-Lost jewel.
    pub(super) fn line(text: &'a str) -> Self {
        match item::radius_line(text) {
            Some((skills, line)) => Self::RadiusLine {
                skills,
                line,
                whole: text,
            },
            None => Self::Line(text),
        }
    }

    /// The passive skills a line of a Time-Lost jewel is granted to.
    pub(super) fn radius_skills(self) -> Option<RadiusSkills> {
        match self {
            Self::RadiusLine { skills, .. } => Some(skills),
            Self::Line(_)
            | Self::Lines(_)
            | Self::BaseType { .. }
            | Self::Rarity(_)
            | Self::Property(..)
            | Self::CatalystQuality(..)
            | Self::Pseudo(..)
            | Self::Unrevealed(_) => None,
        }
    }

    /// The text that names the stat to a screen reader: the whole line of a Time-Lost jewel,
    /// with the words of its radius shown as a tag.
    pub(super) fn label(self, i18n: &Translator) -> Cow<'a, str> {
        match self {
            Self::RadiusLine { whole, .. } => Cow::Borrowed(whole),
            Self::Line(_)
            | Self::Lines(_)
            | Self::BaseType { .. }
            | Self::Rarity(_)
            | Self::Property(..)
            | Self::CatalystQuality(..)
            | Self::Pseudo(..)
            | Self::Unrevealed(_) => self.text(i18n),
        }
    }

    /// The tooltip of the text: the quality of a catalyst, whose kinds the trade site doesn't
    /// tell apart.
    pub(super) fn tip(self) -> Option<Message> {
        matches!(self, Self::CatalystQuality(..)).then_some(Message::FilterAnyQualityKind)
    }

    /// The text of the stat, its lines joined by a space, in the language of `i18n`.
    pub(super) fn text(self, i18n: &Translator) -> Cow<'a, str> {
        match self {
            Self::Line(text) | Self::RadiusLine { line: text, .. } => Cow::Borrowed(text),
            Self::Lines(lines) => Cow::Owned(
                lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            Self::BaseType { base_type, .. } => Cow::Owned(i18n.filter_base_type(base_type)),
            Self::Rarity(rarity) => {
                let (label, name) = rarity_words(rarity, i18n);
                Cow::Owned(label + &name)
            }
            Self::Property(property, value) => {
                Cow::Owned(i18n.filter_property(property, &property_value(property, value)))
            }
            Self::CatalystQuality(kind, value) => {
                Cow::Owned(i18n.filter_catalyst_quality(kind, &format::number(value)))
            }
            Self::Pseudo(pseudo, value) => {
                Cow::Owned(i18n.filter_pseudo(pseudo, &format::number(value)))
            }
            Self::Unrevealed(Affix::Prefix) => i18n.text(Message::UnrevealedPrefix).into(),
            Self::Unrevealed(Affix::Suffix) => i18n.text(Message::UnrevealedSuffix).into(),
        }
    }
}

/// The words of the filter of `rarity`, its label with the space after it and the name of the
/// rarity, which the view draws in its color: "Rarity: " and "Magic".
pub(super) fn rarity_words(rarity: Rarity, i18n: &Translator) -> (String, String) {
    (
        format!("{} ", i18n.text(Message::FilterRarity)),
        i18n.rarity(rarity),
    )
}

/// What the search makes of a stat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Filtering {
    /// A filter of the search, with its checkbox and its range field.
    Filter(StatFilter),
    /// A line the trade site can't search, which would be a filter: the "not allowed" sign in
    /// place of its checkbox.
    Unsearchable,
    /// No filter: a line of a unique that never varies, a line of a stat searched by its first
    /// line, a modifier not revealed yet; its text alone, the whole row across.
    None,
}

impl Filtering {
    /// The filter, when the stat is one.
    pub(super) fn filter(self) -> Option<StatFilter> {
        match self {
            Self::Filter(filter) => Some(filter),
            Self::Unsearchable | Self::None => None,
        }
    }
}

/// A stat: a line of a modifier, or a property of the item.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stat<'a> {
    pub(super) key: FilterKey,
    pub(super) text: StatText<'a>,
    pub(super) filtering: Filtering,
    pub(super) roll: Option<StatRoll<'a>>,
}

impl<'a> Stat<'a> {
    /// The stat `key`, of the text `text`, that the search filters by `filter`; without roll,
    /// which a line that has one adds.
    pub(super) fn with_filter(key: FilterKey, text: StatText<'a>, filter: StatFilter) -> Self {
        Self {
            key,
            text,
            filtering: Filtering::Filter(filter),
            roll: None,
        }
    }
}

/// A row of the stats.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Row<'a> {
    Group(Group),
    Stat(Stat<'a>),
    /// Under the stats of an item with an unrevealed modifier.
    UnrevealedNote,
    /// Under the stats of a rare or magic item copied from the in-game trade, whose tiers are
    /// found from the values.
    TradeCopyNote,
    /// Under that note, once a line of the item is in doubt: when a tier is uncertain.
    UncertainTierNote,
    /// Under the stats of a sanctified item copied from the in-game trade, in place of both:
    /// why no tier is found.
    SanctifiedNote,
    /// Under the stats of a unique copied from the in-game trade, whose rolls come from the
    /// price database.
    UniqueRollsNote,
}

#[cfg(test)]
mod tests;
