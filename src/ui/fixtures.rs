//! What the tests of the interface share.

use super::theme::color;

/// Runs one frame of `ctx` without a screen, drawn by `run` from `input`; what it drew.
pub fn run_frame(
    ctx: &egui::Context,
    input: egui::RawInput,
    run: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut output = ctx.run_ui(input, run);
    // epaint panics when the texture changes of a frame are dropped unapplied.
    output.textures_delta.clear();
    output
}

/// The texts of `shapes`, the shapes of a frame, in the order they were drawn.
pub fn drawn_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    drawn_text_shapes(shapes)
        .into_iter()
        .map(|shape| shape.galley.text().to_owned())
        .collect()
}

/// The first text of `shapes`, the shapes of a frame, that `is_it` accepts; none when no text
/// drawn is.
pub fn drawn_text(
    shapes: &[egui::epaint::ClippedShape],
    is_it: impl Fn(&str) -> bool,
) -> Option<&egui::epaint::TextShape> {
    drawn_text_shapes(shapes)
        .into_iter()
        .find(|shape| is_it(shape.galley.text()))
}

/// The shapes of the texts of `shapes`, the shapes of a frame, in the order they were drawn,
/// those of a group too.
pub fn drawn_text_shapes(shapes: &[egui::epaint::ClippedShape]) -> Vec<&egui::epaint::TextShape> {
    fn push_texts<'a>(shape: &'a egui::Shape, texts: &mut Vec<&'a egui::epaint::TextShape>) {
        match shape {
            egui::Shape::Text(shape) => texts.push(shape),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    push_texts(shape, texts);
                }
            }
            _ => {}
        }
    }
    let mut texts = Vec::new();
    for clipped in shapes {
        push_texts(&clipped.shape, &mut texts);
    }
    texts
}

/// The bands of `shapes`, from top to bottom: what is filled with one of their two colors, `width`
/// across.
pub fn drawn_bands(shapes: &[egui::epaint::ClippedShape], width: f32) -> Vec<egui::Rect> {
    let mut bands: Vec<egui::Rect> = shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape)
                if [color::BAND_A, color::BAND_B].contains(&shape.fill)
                    && shape.rect.width() >= width =>
            {
                Some(shape.rect)
            }
            _ => None,
        })
        .collect();
    bands.sort_by(|one, other| one.top().total_cmp(&other.top()));
    bands
}

/// The events of a click at `at`, a frame each: the pointer there, pressed, then released.
pub fn click_frames(at: egui::Pos2) -> [Vec<egui::Event>; 3] {
    [
        vec![egui::Event::PointerMoved(at)],
        vec![pointer_press(at)],
        vec![pointer_release(at)],
    ]
}

/// The main button of the pointer pressed at `at`.
pub fn pointer_press(at: egui::Pos2) -> egui::Event {
    primary_button(at, true)
}

/// The main button of the pointer released at `at`.
pub fn pointer_release(at: egui::Pos2) -> egui::Event {
    primary_button(at, false)
}

/// The main button of the pointer at `at`, `pressed` or released.
fn primary_button(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The wheel turned by `delta`, counted in `unit`.
pub fn wheel(unit: egui::MouseWheelUnit, delta: egui::Vec2) -> egui::Event {
    egui::Event::MouseWheel {
        unit,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    }
}
