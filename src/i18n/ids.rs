//! The identifiers of the messages of `locales/`: the messages without arguments, the variants
//! of [`Message`], and those read by a method of [`Translator`](super::Translator), which have
//! arguments, but for [`AGE_NOW`], [`SHORT_AGE_NOW`], [`ALREADY_OPEN_WHERE`], [`OFFERS_REPORT`],
//! [`OFFERS_REPORT_START`] and [`DOWNLOAD_QUOTES`].

/// Declares [`Message`], its list for the tests and the identifier of each message in the
/// `.ftl` files, from one table, so that a message without arguments is declared once.
macro_rules! messages {
    ($($(#[$attribute:meta])* $variant:ident => $id:literal,)*) => {
        /// A message of the interface without arguments.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Message {
            $($(#[$attribute])* $variant,)*
        }

        impl Message {
            /// Every message, for the tests.
            #[cfg(test)]
            pub(super) const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Its identifier in the `.ftl` files.
            pub(super) fn id(self) -> &'static str {
                match self {
                    $(Self::$variant => $id,)*
                }
            }
        }
    };
}

messages! {
    LeagueModeSoftcore => "league-mode-softcore",
    LeagueModeHardcore => "league-mode-hardcore",
    LeagueLoading => "league-loading",
    NewLeagueSwitch => "new-league-switch",
    UpdateDownload => "update-download",
    HomeTooltip => "home-tooltip",
    SettingsTooltip => "settings-tooltip",
    BugReportTooltip => "bug-report-tooltip",
    MinimizeTooltip => "minimize-tooltip",
    CloseTooltip => "close-tooltip",
    StatusPricesUnavailable => "status-prices-unavailable",
    StatusPricesDownloading => "status-prices-downloading",
    StatusTradeIdle => "status-trade-idle",
    StatusKeyboard => "status-keyboard",
    StatusKeyboardSingleScreen => "status-keyboard-single-screen",
    StatusKeyboardSingleScreenMoveAway => "status-keyboard-single-screen-move-away",
    EmptyCopy => "empty-copy",
    EmptyPrice => "empty-price",
    EmptyDisplayMode => "empty-display-mode",
    ClipboardUnreadable => "clipboard-unreadable",
    PricesUnavailable => "prices-unavailable",
    PricesUnreadableRetrying => "prices-unreadable-retrying",
    ItemUnreadable => "item-unreadable",
    ItemUnreadableHint => "item-unreadable-hint",
    /// In the empty search field of the market, and the tooltip of the cross that empties it.
    MarketSearch => "market-search",
    MarketSearchClear => "market-search-clear",
    /// The title of the orbs every price is in, over the categories.
    MarketPopular => "market-popular",
    CategoryCurrency => "category-currency",
    CategoryAbyss => "category-abyss",
    CategoryAtzirisTemple => "category-atziris-temple",
    CategoryBreach => "category-breach",
    CategoryConquerors => "category-conquerors",
    CategoryDelirium => "category-delirium",
    CategoryEssences => "category-essences",
    CategoryExpedition => "category-expedition",
    CategoryFragments => "category-fragments",
    CategoryIdols => "category-idols",
    CategoryLineageGems => "category-lineage-gems",
    CategoryRitual => "category-ritual",
    CategoryRunes => "category-runes",
    CategorySoulCores => "category-soul-cores",
    CategoryUncutGems => "category-uncut-gems",
    SettingsGeneral => "settings-general",
    SettingsSearch => "settings-search",
    SettingsLanguage => "settings-language",
    LanguageSystem => "language-system",
    LanguageEnglish => "language-english",
    LanguageFrench => "language-french",
    SettingsAlwaysOnTop => "settings-always-on-top",
    SettingsAlwaysOnTopHelp => "settings-always-on-top-help",
    SettingsCloseWithGame => "settings-close-with-game",
    SettingsCloseWithGameHelp => "settings-close-with-game-help",
    SettingsGame => "settings-game",
    SettingsOffers => "settings-offers",
    SettingsSearchOnHotkey => "settings-search-on-hotkey",
    SettingsSearchOnHotkeyHelp => "settings-search-on-hotkey-help",
    SettingsSellers => "settings-sellers",
    SettingsSellersBoth => "settings-sellers-both",
    SettingsSellersInstantBuyout => "settings-sellers-instant-buyout",
    SettingsSellersInPerson => "settings-sellers-in-person",
    SettingsSellersHelp => "settings-sellers-help",
    SettingsFilters => "settings-filters",
    SettingsPseudoTotals => "settings-pseudo-totals",
    SettingsPseudoTotalsHelp => "settings-pseudo-totals-help",
    SettingsCheckedTiers => "settings-checked-tiers",
    SettingsCheckedTiersNone => "settings-checked-tiers-none",
    SettingsCheckedTiersNoneHelp => "settings-checked-tiers-none-help",
    SettingsCheckedTiers1Help => "settings-checked-tiers-1-help",
    SettingsCheckedTiers1And2 => "settings-checked-tiers-1-and-2",
    SettingsCheckedTiers1And2Help => "settings-checked-tiers-1-and-2-help",
    SettingsCheckedTiers1To3 => "settings-checked-tiers-1-to-3",
    SettingsCheckedTiers1To3Help => "settings-checked-tiers-1-to-3-help",
    SettingsFilterStart => "settings-filter-start",
    SettingsFilterStartHelp => "settings-filter-start-help",
    SettingsFilterStartExactHelp => "settings-filter-start-exact-help",
    SettingsHotkey => "settings-hotkey",
    SettingsHotkeyPriceCheck => "settings-hotkey-price-check",
    SettingsHotkeyHelp => "settings-hotkey-help",
    SettingsCloseWhenCursorMovesAway => "settings-close-when-cursor-moves-away",
    SettingsCloseWhenCursorMovesAwayHelp => "settings-close-when-cursor-moves-away-help",
    SettingsHotkeyChange => "settings-hotkey-change",
    SettingsHotkeyDefault => "settings-hotkey-default",
    KeyShift => "key-shift",
    DonationLink => "donation-link",
    Disclaimer => "disclaimer",
    BugReportTitle => "bug-report-title",
    BugReportIntro => "bug-report-intro",
    BugReportSent => "bug-report-sent",
    BugReportLog => "bug-report-log",
    BugReportLogNote => "bug-report-log-note",
    BugReportThisSession => "bug-report-this-session",
    BugReportPreviousSession => "bug-report-previous-session",
    BugReportNoLog => "bug-report-no-log",
    BugReportJoinUnreadable => "bug-report-join-unreadable",
    BugReportOpen => "bug-report-open",
    BugReportCopy => "bug-report-copy",
    BugReportCopied => "bug-report-copied",
    BugReportCopyFailed => "bug-report-copy-failed",
    BugReportAccount => "bug-report-account",
    CheckOnTrade => "check-on-trade",
    TagCorrupted => "tag-corrupted",
    TagTwiceCorrupted => "tag-twice-corrupted",
    TagSanctified => "tag-sanctified",
    TagFractured => "tag-fractured",
    TagMirrored => "tag-mirrored",
    TagUnidentified => "tag-unidentified",
    TabItemHistory => "tab-item-history",
    TabMarket => "tab-market",
    HistoryClear => "history-clear",
    HistoryCopy => "history-copy",
    HistoryUndo => "history-undo",
    RowNotSearched => "row-not-searched",
    RowSearching => "row-searching",
    RowNoEstimate => "row-no-estimate",
    RowNoPriceYet => "row-no-price-yet",
    /// The tooltip of a state tag, gray or lit.
    StateCorruptedOrNot => "state-corrupted-or-not",
    StateCorruptedOnly => "state-corrupted-only",
    StateTwiceCorruptedOnly => "state-twice-corrupted-only",
    StateSanctifiedOrNot => "state-sanctified-or-not",
    StateSanctifiedOnly => "state-sanctified-only",
    StateFracturedOrNot => "state-fractured-or-not",
    StateFracturedOnly => "state-fractured-only",
    StateMirroredOrNot => "state-mirrored-or-not",
    StateMirroredOnly => "state-mirrored-only",
    /// The tooltip of a tag of the open places of an affix, while its filter is off.
    OpenPrefixOrNot => "open-prefix-or-not",
    OpenSuffixOrNot => "open-suffix-or-not",
    PriceLabel => "price-label",
    AlsoWorth => "also-worth",
    UnitsExchanged => "units-exchanged",
    EstimatedPriceLabel => "estimated-price-label",
    PossibleUniques => "possible-uniques",
    IdentifyToPrice => "identify-to-price",
    NoOffers => "no-offers",
    SearchToEstimate => "search-to-estimate",
    CheckToEstimate => "check-to-estimate",
    NoOfferCountedToEstimate => "no-offer-counted-to-estimate",
    FrenchNamesDownloading => "french-names-downloading",
    PricesDownloadingNoLeague => "prices-downloading-no-league",
    HideStats => "hide-stats",
    GroupImplicit => "group-implicit",
    GroupPrefixes => "group-prefixes",
    GroupSuffixes => "group-suffixes",
    GroupExplicit => "group-explicit",
    DpsPhysical => "dps-physical",
    DpsElemental => "dps-elemental",
    DpsChaos => "dps-chaos",
    DpsTooltip => "dps-tooltip",
    DefenceArmour => "defence-armour",
    DefenceEvasion => "defence-evasion",
    DefenceEnergyShield => "defence-energy-shield",
    DefenceBlock => "defence-block",
    DefenceRunicWard => "defence-runic-ward",
    /// The properties of a waystone in the item block, two of them written short, their name
    /// of the game in their tooltip (`…Full`).
    WaystoneRevives => "waystone-revives",
    WaystoneRevivesFull => "waystone-revives-full",
    WaystoneItemRarity => "waystone-item-rarity",
    WaystonePackSize => "waystone-pack-size",
    WaystoneMonsterRarity => "waystone-monster-rarity",
    WaystoneMonsterEffectiveness => "waystone-monster-effectiveness",
    WaystoneDropChance => "waystone-drop-chance",
    WaystoneDropChanceFull => "waystone-drop-chance-full",
    GroupEnchant => "group-enchant",
    GroupRunes => "group-runes",
    GroupUnique => "group-unique",
    GroupItem => "group-item",
    GroupWeapon => "group-weapon",
    GroupDefences => "group-defences",
    GroupWaystone => "group-waystone",
    GroupGem => "group-gem",
    GroupPseudo => "group-pseudo",
    ShowFilters => "show-filters",
    HideFilters => "hide-filters",
    /// The links of every filter at once, beside the pill of the stats, with their tooltips.
    UncheckAll => "uncheck-all",
    UncheckAllTooltip => "uncheck-all-tooltip",
    UncheckAllWaystoneTooltip => "uncheck-all-waystone-tooltip",
    ResetFilters => "reset-filters",
    ResetFiltersTooltip => "reset-filters-tooltip",
    FilterRange => "filter-range",
    FilterLowerBetter => "filter-lower-better",
    /// The tooltip of a range field at the values of the item themselves, in place of
    /// [`Translator::filter_share`].
    ///
    /// [`Translator::filter_share`]: super::Translator::filter_share
    FilterExactValue => "filter-exact-value",
    FilterUnsearchable => "filter-unsearchable",
    FilterUnsearchableHint => "filter-unsearchable-hint",
    /// The tooltip of the filter of the quality of a catalyst.
    FilterAnyQualityKind => "filter-any-quality-kind",
    /// The filter of the rarity, before the name of the rarity ([`Translator::rarity`]).
    ///
    /// [`Translator::rarity`]: super::Translator::rarity
    FilterRarity => "filter-rarity",
    OriginDesecrated => "origin-desecrated",
    OriginFractured => "origin-fractured",
    OriginCrafted => "origin-crafted",
    OriginVaal => "origin-vaal",
    /// The currency that adds a modifier whose tier the game doesn't write, in place of its
    /// origin.
    OriginEssence => "origin-essence",
    OriginAlloy => "origin-alloy",
    /// The line of a modifier not revealed yet, and the note under the stats of its item.
    UnrevealedPrefix => "unrevealed-prefix",
    UnrevealedSuffix => "unrevealed-suffix",
    UnrevealedNote => "unrevealed-note",
    /// The note under the stats of a rare or magic item copied from the in-game trade, and its
    /// second sentence once a line is in doubt.
    TradeCopyNote => "trade-copy-note",
    UncertainTierNote => "uncertain-tier-note",
    /// The note under the stats of a sanctified item copied from the in-game trade, in place
    /// of the one above.
    SanctifiedNote => "sanctified-note",
    /// The note under the stats of a unique copied from the in-game trade.
    UniqueRollsNote => "unique-rolls-note",
    /// After the range of a line of a Time-Lost jewel, the passive skills in its radius it is
    /// granted to.
    RadiusSmall => "radius-small",
    RadiusNotable => "radius-notable",
    /// In place of the tier of a line copied from the in-game trade that has none, why: a line
    /// in doubt, or a value no modifier holds, with its tooltip.
    TierUncertain => "tier-uncertain",
    TierNotFound => "tier-not-found",
    TierNotFoundWhy => "tier-not-found-why",
    /// After the range of a tier found from the values, the affix it is the tier of.
    AffixPrefix => "affix-prefix",
    AffixSuffix => "affix-suffix",
    /// The tooltip of the suffix of a line that adds up a prefix and a suffix.
    AddedUpWithPrefix => "added-up-with-prefix",
    /// After the range of the part of a hybrid in a line that adds up two modifiers, and of
    /// its other lines; with its affix when the other part is of the other affix.
    Hybrid => "hybrid",
    HybridPrefix => "hybrid-prefix",
    HybridSuffix => "hybrid-suffix",
    OffersLabel => "offers-label",
    OffersSearchHint => "offers-search-hint",
    OffersLeftToClick => "offers-left-to-click",
    OffersSearchTooltip => "offers-search-tooltip",
    /// The unit of the countdown of the waiting block, under its number.
    CountdownSeconds => "countdown-seconds",
    CountdownMinutes => "countdown-minutes",
    OffersSearching => "offers-searching",
    OffersColumnPrice => "offers-column-price",
    OffersColumnPerUnit => "offers-column-per-unit",
    OffersColumnStack => "offers-column-stack",
    OffersColumnItemLevel => "offers-column-item-level",
    OffersColumnListed => "offers-column-listed",
    OffersAgainTooltip => "offers-again-tooltip",
    OffersBusyTooltip => "offers-busy-tooltip",
    OffersNone => "offers-none",
    OffersNoneOnline => "offers-none-online",
    OffersNoneHint => "offers-none-hint",
    /// No offer of a currency, which has no filter, searched at any price.
    OffersNoneOfItem => "offers-none-of-item",
    OffersNoneOfItemOnline => "offers-none-of-item-online",
    /// The same, searched from a floor of its price.
    OffersNoneNearPrice => "offers-none-near-price",
    OffersUnreachable => "offers-unreachable",
    /// The trade site turned the search down with an error.
    OffersRefused => "offers-refused",
    /// The trade site asks for an account, then where to see the offers.
    OffersAccount => "offers-account",
    OffersAccountHint => "offers-account-hint",
    OffersSearchesWithoutAccount => "offers-searches-without-account",
    /// The answer of the trade site can't be read.
    OffersUnreadable => "offers-unreadable",
    OffersIdentify => "offers-identify",
    OffersMoreTooltip => "offers-more-tooltip",
    OffersSuspicious => "offers-suspicious",
    /// Under the name of an offer of another kind of quality, while the quality is searched.
    OffersOtherQuality => "offers-other-quality",
    OfferNotCounted => "offer-not-counted",
    SellerOnline => "seller-online",
    SellerAway => "seller-away",
    SellerOffline => "seller-offline",
    /// The name of the bolt of an offer of instant buyout, in the list and in its tooltip.
    InstantBuyout => "instant-buyout",
    CopyWhisper => "copy-whisper",
    WhisperCopied => "whisper-copied",
    WhisperCopyFailed => "whisper-copy-failed",
}

/// The identifiers of the messages read by a method of the translator.
pub(super) const STATUS_BAR: &str = "status-bar";
pub(super) const LEAGUE_TOOLTIP: &str = "league-tooltip";
pub(super) const STATUS_MADE_BY: &str = "status-made-by";
pub(super) const NEW_LEAGUE: &str = "new-league";
pub(super) const UPDATE_AVAILABLE: &str = "update-available";
pub(super) const STATUS_UPDATE: &str = "status-update";
pub(super) const HOTKEY_TAKEN: &str = "hotkey-taken";
pub(super) const HOTKEY_TAKEN_WARNING: &str = "hotkey-taken-warning";
pub(super) const HOTKEY_TAKEN_SETTINGS: &str = "hotkey-taken-settings";
pub(super) const BUG_REPORT_JOIN_ITEM: &str = "bug-report-join-item";
pub(super) const BUG_REPORT_LOG_SESSION: &str = "bug-report-log-session";
pub(super) const SETTINGS_CHECKED_TIERS_SPOKEN: &str = "settings-checked-tiers-spoken";
pub(super) const SETTINGS_FILTER_START_SHARE: &str = "settings-filter-start-share";
pub(super) const SETTINGS_FILTER_START_SPOKEN: &str = "settings-filter-start-spoken";
pub(super) const WINDOW_ERROR_DISPLAY: &str = "window-error-display";
pub(super) const WINDOW_ERROR_DISPLAY_FIX: &str = "window-error-display-fix";
pub(super) const WINDOW_ERROR_OPENGL: &str = "window-error-opengl";
pub(super) const WINDOW_ERROR_OPENGL_FIX: &str = "window-error-opengl-fix";
pub(super) const WINDOW_ERROR_OTHER: &str = "window-error-other";
pub(super) const WINDOW_ERROR_OTHER_FIX: &str = "window-error-other-fix";
pub(super) const WINDOW_ERROR_LOG: &str = "window-error-log";
pub(super) const WINDOW_ERROR_DETAILS: &str = "window-error-details";
pub(super) const ALREADY_OPEN: &str = "already-open";
pub(super) const ALREADY_OPEN_WHERE: &str = "already-open-where";
pub(super) const STATUS_PRICES: &str = "status-prices";
pub(super) const STATUS_PRICES_OFFLINE: &str = "status-prices-offline";
pub(super) const STATUS_PRICES_UNREADABLE: &str = "status-prices-unreadable";
pub(super) const PRICES_UNREACHABLE: &str = "prices-unreachable";
pub(super) const PRICES_UNREADABLE: &str = "prices-unreadable";
pub(super) const AGE_NOW: &str = "age-now";
pub(super) const AGE_MINUTES: &str = "age-minutes";
pub(super) const AGE_HOURS: &str = "age-hours";
pub(super) const AGE_DAYS: &str = "age-days";
pub(super) const SHORT_AGE_NOW: &str = "short-age-now";
pub(super) const SHORT_AGE_MINUTES: &str = "short-age-minutes";
pub(super) const SHORT_AGE_HOURS: &str = "short-age-hours";
pub(super) const SHORT_AGE_DAYS: &str = "short-age-days";
pub(super) const HISTORY_COUNT: &str = "history-count";
pub(super) const HISTORY_CLEARED: &str = "history-cleared";
pub(super) const POSSIBLE_COUNT: &str = "possible-count";
pub(super) const WAIT_SECONDS: &str = "wait-seconds";
pub(super) const WAIT_MINUTES: &str = "wait-minutes";
pub(super) const DOWNLOAD_TITLE: &str = "download-title";
pub(super) const TAG_QUALITY: &str = "tag-quality";
pub(super) const TAG_SOCKETS: &str = "tag-sockets";
pub(super) const TAG_ITEM_LEVEL: &str = "tag-item-level";
pub(super) const TAG_STACK: &str = "tag-stack";
pub(super) const GEM_LEVEL: &str = "gem-level";
pub(super) const GRANTED_SKILL: &str = "granted-skill";
pub(super) const REQUIRES: &str = "requires";
pub(super) const REQUIREMENT_LEVEL: &str = "requirement-level";
pub(super) const REQUIREMENT_STRENGTH: &str = "requirement-strength";
pub(super) const REQUIREMENT_DEXTERITY: &str = "requirement-dexterity";
pub(super) const REQUIREMENT_INTELLIGENCE: &str = "requirement-intelligence";
pub(super) const OFFERS: &str = "offers";
pub(super) const STACK_OF: &str = "stack-of";
pub(super) const PRICE_EACH: &str = "price-each";
pub(super) const DATE: &str = "date";
pub(super) const PRICE_ON_DATE: &str = "price-on-date";
pub(super) const NO_CURRENCY_FOUND: &str = "no-currency-found";
pub(super) const ORB_RATE_IN_EXALTED: &str = "orb-rate-in-exalted";
pub(super) const ORB_RATE_FOR_DIVINE: &str = "orb-rate-for-divine";
pub(super) const GOLD_FEE: &str = "gold-fee";
pub(super) const TREND_RISE: &str = "trend-rise";
pub(super) const TREND_FALL: &str = "trend-fall";
pub(super) const TREND_STABLE: &str = "trend-stable";
pub(super) const LOW_RELIABILITY_OFFERS: &str = "low-reliability-offers";
pub(super) const LOW_RELIABILITY_EXCHANGED: &str = "low-reliability-exchanged";
pub(super) const SIMILAR: &str = "similar";
pub(super) const LOW_RELIABILITY_SIMILAR: &str = "low-reliability-similar";
pub(super) const ESTIMATE_NOTE: &str = "estimate-note";
pub(super) const ESTIMATE_NOTE_RANGE: &str = "estimate-note-range";

/// The two messages of the note of an estimate: `plain`, and `of_kind` with the kind of the
/// quality of a catalyst searched.
#[derive(Clone, Copy)]
pub(super) struct EstimateNote {
    pub(super) plain: &'static str,
    pub(super) of_kind: &'static str,
}

pub(super) const MEDIAN: EstimateNote = EstimateNote {
    plain: "estimate-median",
    of_kind: "estimate-median-of",
};
pub(super) const MEDIAN_CHEAPEST: EstimateNote = EstimateNote {
    plain: "estimate-median-cheapest",
    of_kind: "estimate-median-cheapest-of",
};
pub(super) const QUALITY_OF_KIND: &str = "quality-of-kind";
pub(super) const OFFER_QUALITY_KIND: &str = "offer-quality-kind";
pub(super) const PRICES_DOWNLOADING: &str = "prices-downloading";
pub(super) const NO_PRICE_FOUND: &str = "no-price-found";
pub(super) const SHOW_STATS: &str = "show-stats";
pub(super) const GROUP_COMPARED_QUALITY: &str = "group-compared-quality";
pub(super) const GROUP_COMPARED_QUALITY_TOOLTIP: &str = "group-compared-quality-tooltip";
pub(super) const AFFIX_FILL: &str = "affix-fill";
pub(super) const OPEN_PLACES: &str = "open-places";
pub(super) const OPEN_PLACES_UP_TO: &str = "open-places-up-to";
pub(super) const OPEN_PLACES_OR_MORE: &str = "open-places-or-more";
pub(super) const OPEN_PREFIXES_OR_MORE: &str = "open-prefixes-or-more";
pub(super) const OPEN_SUFFIXES_OR_MORE: &str = "open-suffixes-or-more";
pub(super) const LORD_PREFIX: &str = "lord-prefix";
pub(super) const LORD_SUFFIX: &str = "lord-suffix";
pub(super) const ACTIVE_FILTERS: &str = "active-filters";
pub(super) const FILTER_ROLLS: &str = "filter-rolls";
pub(super) const FILTER_SHARE: &str = "filter-share";
pub(super) const HYBRID_WITH: &str = "hybrid-with";
pub(super) const HYBRID_LINES_AND: &str = "hybrid-lines-and";
pub(super) const HYBRID_PART: &str = "hybrid-part";
pub(super) const FILTER_BASE_TYPE: &str = "filter-base-type";
pub(super) const FILTER_ITEM_CLASS: &str = "filter-item-class";
pub(super) const RARITY: &str = "rarity";
pub(super) const FILTER_ITEM_LEVEL: &str = "filter-item-level";
pub(super) const FILTER_SOCKETS: &str = "filter-sockets";
pub(super) const FILTER_GEM_LEVEL: &str = "filter-gem-level";
pub(super) const FILTER_QUALITY: &str = "filter-quality";
pub(super) const FILTER_CATALYST_QUALITY: &str = "filter-catalyst-quality";
pub(super) const FILTER_REQUIRED_LEVEL: &str = "filter-required-level";
pub(super) const FILTER_PHYSICAL_DPS: &str = "filter-physical-dps";
pub(super) const FILTER_ELEMENTAL_DPS: &str = "filter-elemental-dps";
pub(super) const FILTER_ARMOUR: &str = "filter-armour";
pub(super) const FILTER_EVASION: &str = "filter-evasion";
pub(super) const FILTER_ENERGY_SHIELD: &str = "filter-energy-shield";
pub(super) const FILTER_BLOCK: &str = "filter-block";
pub(super) const FILTER_RUNIC_WARD: &str = "filter-runic-ward";
pub(super) const FILTER_WAYSTONE_TIER: &str = "filter-waystone-tier";
pub(super) const FILTER_WAYSTONE_REVIVES: &str = "filter-waystone-revives";
pub(super) const FILTER_WAYSTONE_ITEM_RARITY: &str = "filter-waystone-item-rarity";
pub(super) const FILTER_WAYSTONE_PACK_SIZE: &str = "filter-waystone-pack-size";
pub(super) const FILTER_WAYSTONE_MONSTER_RARITY: &str = "filter-waystone-monster-rarity";
pub(super) const FILTER_WAYSTONE_MONSTER_EFFECTIVENESS: &str =
    "filter-waystone-monster-effectiveness";
pub(super) const FILTER_WAYSTONE_DROP_CHANCE: &str = "filter-waystone-drop-chance";
pub(super) const PSEUDO_ELEMENTAL_RESISTANCE: &str = "pseudo-elemental-resistance";
pub(super) const PSEUDO_CHAOS_RESISTANCE: &str = "pseudo-chaos-resistance";
pub(super) const PSEUDO_LIFE: &str = "pseudo-life";
pub(super) const PSEUDO_MANA: &str = "pseudo-mana";
pub(super) const PSEUDO_STRENGTH: &str = "pseudo-strength";
pub(super) const PSEUDO_DEXTERITY: &str = "pseudo-dexterity";
pub(super) const PSEUDO_INTELLIGENCE: &str = "pseudo-intelligence";
pub(super) const PSEUDO_ALL_ATTRIBUTES: &str = "pseudo-all-attributes";
pub(super) const PSEUDO_ITEM_RARITY: &str = "pseudo-item-rarity";
pub(super) const PSEUDO_UNREVEALED_MODIFIERS: &str = "pseudo-unrevealed-modifiers";
pub(super) const STATUS_TRADE: &str = "status-trade";
pub(super) const STATUS_TRADE_WAIT: &str = "status-trade-wait";
pub(super) const OFFERS_SEARCHED: &str = "offers-searched";
/// Under the title of the offers, when those of the search aren't kept with its estimate.
pub(super) const OFFERS_FORGOTTEN: &str = "offers-forgotten";
pub(super) const OFFERS_COUNT: &str = "offers-count";
pub(super) const OFFERS_COUNT_ONLINE: &str = "offers-count-online";
pub(super) const OFFERS_NEXT_SEARCH_TOOLTIP: &str = "offers-next-search-tooltip";
pub(super) const OFFERS_LIMIT: &str = "offers-limit";
pub(super) const OFFERS_FORBIDDEN: &str = "offers-forbidden";
pub(super) const OFFERS_REPORT_HINT: &str = "offers-report-hint";
pub(super) const OFFERS_REFUSED_HINT: &str = "offers-refused-hint";
pub(super) const OFFERS_UNREADABLE_HINT: &str = "offers-unreadable-hint";
/// The words of the three hints above that open the bug report, inside a sentence and first.
pub(super) const OFFERS_REPORT: &str = "offers-report";
pub(super) const OFFERS_REPORT_START: &str = "offers-report-start";
/// The sentences under the bar of the download of the prices, one drawn at random per
/// download.
pub(super) const DOWNLOAD_QUOTES: [&str; 10] = [
    "download-quote-1",
    "download-quote-2",
    "download-quote-3",
    "download-quote-4",
    "download-quote-5",
    "download-quote-6",
    "download-quote-7",
    "download-quote-8",
    "download-quote-9",
    "download-quote-10",
];
/// The number of sentences of the download of the prices.
pub const DOWNLOAD_QUOTE_COUNT: usize = DOWNLOAD_QUOTES.len();
