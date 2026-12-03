use std::fmt::Write as _;

use crate::barcode::RenderOptions;
use crate::draw::{self, FONT_SIZE};
use crate::encode::Encoded;
use crate::error::Result;
use crate::options::Color;
use crate::svg::escape;

/// The `getBarcodeHTML()` output: a relatively positioned `div` with one absolutely positioned
/// `div` per bar run, so it works without images or SVG (in email clients, for example).
pub(crate) fn render(encoded: &Encoded, options: &RenderOptions) -> Result<String> {
    let drawing = draw::layout(encoded, options, true)?;
    let mut html = String::new();
    let background = if options.background.is_transparent() {
        String::new()
    } else {
        format!("background-color:{};", css(options.background))
    };

    let _ = write!(
        html,
        "<div style=\"font-size:0;position:relative;width:{}px;height:{}px;{background}\">",
        drawing.width, drawing.height
    );

    let color = css(options.foreground);

    for rect in &drawing.rects {
        let _ = write!(
            html,
            "<div style=\"background-color:{color};position:absolute;left:{}px;top:{}px;width:{}px;height:{}px;\"></div>",
            rect.x, rect.y, rect.width, rect.height
        );
    }

    if let Some((text, baseline)) = &drawing.label {
        let _ = write!(
            html,
            "<div style=\"position:absolute;left:0;top:{}px;width:{}px;text-align:center;font:{FONT_SIZE}px monospace;line-height:{FONT_SIZE}px;color:{color};\">{}</div>",
            baseline.saturating_sub(FONT_SIZE - 2),
            drawing.width,
            escape(text)
        );
    }

    html.push_str("</div>");

    Ok(html)
}

fn css(color: Color) -> String {
    if color.is_opaque() {
        color.rgb_hex()
    } else {
        format!(
            "rgba({},{},{},{})",
            color.r,
            color.g,
            color.b,
            (f64::from(color.a) / 255.0 * 1000.0).round() / 1000.0
        )
    }
}
