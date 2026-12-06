//! What the tests of the interface share.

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
    fn push_texts(shape: &egui::Shape, texts: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(shape) => texts.push(shape.galley.text().to_owned()),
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
