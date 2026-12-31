//! The offers searched for the currencies of the market: kept whichever is unfolded, so that an
//! answer comes to the one that asked for it, until another league is shown.

use std::collections::HashMap;

use crate::exchange_currencies::ExchangeCurrency;
use crate::offers_state::OffersState;

/// Those of a currency never searched.
static NOT_SEARCHED: OffersState = OffersState::Idle;

/// The offers of each currency searched, by its id.
#[derive(Debug, Default)]
pub(super) struct MarketOffers(HashMap<&'static str, OffersState>);

impl MarketOffers {
    /// Those of `currency`.
    pub(super) fn of(&self, currency: &ExchangeCurrency) -> &OffersState {
        self.0.get(currency.id.as_str()).unwrap_or(&NOT_SEARCHED)
    }

    /// Those of `currency`, to search them.
    pub(super) fn of_mut(&mut self, currency: &'static ExchangeCurrency) -> &mut OffersState {
        self.0.entry(currency.id.as_str()).or_default()
    }

    /// `currency` is unfolded again ([`OffersState::back`]).
    pub(super) fn come_back(&mut self, currency: &ExchangeCurrency) {
        if let Some(offers) = self.0.get_mut(currency.id.as_str()) {
            *offers = std::mem::take(offers).back();
        }
    }

    /// Those of every currency searched, one of which at most awaits an answer.
    pub(super) fn all_mut(&mut self) -> impl Iterator<Item = &mut OffersState> {
        self.0.values_mut()
    }
}
