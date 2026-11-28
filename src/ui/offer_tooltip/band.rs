//! The bottom of the tooltip of an offer: how it is bought, and Copy whisper.

use egui::{Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::i18n::{Message, Translator};
use crate::trade::offers::{Sale, SellerStatus};
use crate::ui::theme::{color, size, text};
use crate::ui::widgets;

const DOT_RADIUS: f32 = 3.5;
const DOT_GAP: f32 = 6.0;

/// What the pill of the whisper reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhisperPill {
    Copy,
    Copied,
    /// The system refused the text: a click tries again.
    Failed,
}

/// The seller status of an offer bought by `sale` on the left, or the bolt of an offer of
/// instant buyout and its name; Copy whisper, reading `pill`, on the right, when the seller can
/// answer. Whether the pill was clicked.
pub(super) fn show(ui: &mut Ui, sale: Sale, pill: WhisperPill, i18n: &Translator) -> bool {
    // The seller, told by their dot; none for the bolt.
    let (status, seller) = match sale {
        Sale::InstantBuyout { .. } => (Message::InstantBuyout, None),
        Sale::InPerson(seller) => (
            match seller {
                SellerStatus::Online => Message::SellerOnline,
                SellerStatus::Away => Message::SellerAway,
                SellerStatus::Offline => Message::SellerOffline,
            },
            Some(seller),
        ),
    };
    let status = widgets::text_line(ui, i18n.text(status), text::note());
    let whisper = sale.can_whisper().then(|| {
        i18n.text(match pill {
            WhisperPill::Copy => Message::CopyWhisper,
            WhisperPill::Copied => Message::WhisperCopied,
            WhisperPill::Failed => Message::WhisperCopyFailed,
        })
    });
    let pill_size = whisper.as_deref().map(|label| match pill {
        WhisperPill::Copied => widgets::copied_pill_size(ui, label),
        WhisperPill::Copy | WhisperPill::Failed => widgets::pill_size(ui, label),
    });
    let height = pill_size.map_or(status.size().y, |size| size.y.max(status.size().y));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let center_y = rect.center().y;
    let painter = ui.painter();
    let mark = pos2(rect.left() + DOT_RADIUS, center_y);
    match seller {
        Some(seller) => {
            painter.circle_filled(mark, DOT_RADIUS, widgets::seller_color(seller));
        }
        None => widgets::bolt(ui, Rect::from_center_size(mark, Vec2::splat(size::BOLT))),
    }
    painter.galley(
        pos2(
            rect.left() + 2.0 * DOT_RADIUS + DOT_GAP,
            center_y - status.size().y / 2.0,
        ),
        status,
        color::WEAK,
    );
    let (Some(label), Some(pill_size)) = (whisper, pill_size) else {
        return false;
    };
    let pill_rect = Rect::from_min_size(
        pos2(rect.right() - pill_size.x, center_y - pill_size.y / 2.0),
        pill_size,
    );
    // Placed at the right of the row the status took, which the pill was counted in.
    let mut pill_ui = ui.new_child(
        UiBuilder::new()
            .scope_id(ui.scope_id().with("copy-whisper"))
            .max_rect(pill_rect),
    );
    let pill = match pill {
        WhisperPill::Copy => widgets::control_pill(&mut pill_ui, &label),
        WhisperPill::Copied => widgets::copied_pill(&mut pill_ui, &label),
        WhisperPill::Failed => widgets::failed_pill(&mut pill_ui, &label),
    };
    pill.clicked()
}
