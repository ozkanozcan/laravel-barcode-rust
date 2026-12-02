use std::fmt::Write as _;

use crate::barcode::RenderOptions;
use crate::encode::Encoded;
use crate::error::Result;
use crate::options::Color;

const TEXT_HEIGHT: u32 = 16;
const FONT_SIZE: u32 = 12;

pub(crate) fn render(encoded: &Encoded, options: &RenderOptions, prolog: bool) -> Result<String> {
    let show_text = options.show_text && !encoded.text().is_empty();
    let (width, height) = options.dimensions(encoded.modules().len(), if show_text { TEXT_HEIGHT } else { 0 })?;
    let module = options.module_width;
    let mut svg = String::new();

    if prolog {
        svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    }

    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" shape-rendering=\"crispEdges\">"
    );

    if !options.background.is_transparent() {
        let _ = write!(
            svg,
            "<rect width=\"{width}\" height=\"{height}\"{}/>",
            fill(options.background)
        );
    }

    let _ = write!(svg, "<path{} d=\"", fill(options.foreground));

    let modules = encoded.modules();
    let mut index = 0;

    while index < modules.len() {
        if !modules[index] {
            index += 1;
            continue;
        }

        let start = index;

        while index < modules.len() && modules[index] {
            index += 1;
        }

        let x = (options.quiet_zone as usize + start) * module as usize;
        let run = (index - start) * module as usize;

        let _ = write!(svg, "M{x},0h{run}v{}h-{run}z", options.height);
    }

    svg.push_str("\"/>");

    if show_text {
        let _ = write!(
            svg,
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"{FONT_SIZE}\"{}>{}</text>",
            f64::from(width) / 2.0,
            options.height + TEXT_HEIGHT - 4,
            fill(options.foreground),
            escape(encoded.text())
        );
    }

    svg.push_str("</svg>");

    if prolog {
        svg.push('\n');
    }

    Ok(svg)
}

fn fill(color: Color) -> String {
    if color.is_opaque() {
        format!(" fill=\"{}\"", color.rgb_hex())
    } else {
        format!(
            " fill=\"{}\" fill-opacity=\"{}\"",
            color.rgb_hex(),
            (f64::from(color.a) / 255.0 * 1000.0).round() / 1000.0
        )
    }
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());

    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(character),
        }
    }

    out
}
