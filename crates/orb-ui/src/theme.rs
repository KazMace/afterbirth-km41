//! Color themes of the panel (Afterbirth KM41): a theme replaces colors of the art's palette
//! (`crates/orb-ui-art/src/svg.rs`, `pal`) in a part's SVG before it is rasterized, and may
//! draw a pattern over a part. The parts themselves (`assets/ui`) stay as they are.

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A theme: its name in the Options menu and its replacements, `(from, to)` as lowercase
/// `rrggbb`.
pub struct Theme {
    pub name: &'static str,
    colors: &'static [(&'static str, &'static str)],
    /// The parts that get a spider's web drawn over them.
    web: &'static [&'static str],
}

/// The themes, the first one the art as it is.
pub const THEMES: [Theme; 5] = [
    Theme {
        name: "Classic",
        colors: &[],
        web: &[],
    },
    // Red faces, blue sections, black wood and a web: no logo or character of anyone's.
    Theme {
        name: "Spider",
        colors: &[
            // the 303 and 909 faces
            ("ecebe5", "c4161c"),
            ("d5d3cb", "a51217"),
            ("dcd9d0", "c4161c"),
            ("cfcabd", "a81318"),
            ("c4c0b5", "8f1014"),
            ("e0a06a", "6f9be8"),
            // the sections
            ("3b4656", "163a8c"),
            ("2c3542", "102c6b"),
            ("56647a", "3b62b8"),
            ("1d2127", "0b0d14"),
            ("2a2b2d", "111319"),
            // the headers
            ("bf4a2b", "c4161c"),
            ("762e1b", "7d0e12"),
            ("3b8a8f", "c4161c"),
            ("255659", "7d0e12"),
            ("2f66b3", "c4161c"),
            ("1d3f6f", "7d0e12"),
            ("cdb54a", "e6e9ef"),
            ("7f702e", "8d9099"),
            // the accents
            ("f08a24", "e6e9ef"),
            ("ffb000", "e6e9ef"),
            // the wood
            ("7b4f30", "0e1016"),
            ("6a4228", "090a0e"),
            ("8a5c39", "161922"),
        ],
        web: &["bg_tb303", "bg_tr909", "bg_transport"],
    },
    Theme {
        name: "Purple Haze",
        colors: &[
            ("3b4656", "3d2f5c"),
            ("2c3542", "2c2145"),
            ("56647a", "6a5796"),
            ("1d2127", "17121f"),
            ("bf4a2b", "8b3fbf"),
            ("762e1b", "55277a"),
            ("3b8a8f", "bf3f8a"),
            ("255659", "7a2759"),
            ("2f66b3", "5a3fd0"),
            ("1d3f6f", "35268a"),
            ("ecebe5", "e9e4f2"),
            ("d5d3cb", "cfc6e0"),
            ("dcd9d0", "dcd4ea"),
            ("cfcabd", "c9bfdc"),
            ("c4c0b5", "bdb2d2"),
            ("e0a06a", "c79be8"),
            ("f08a24", "ff5fd2"),
            ("ffb000", "ff5fd2"),
            ("7b4f30", "2a1f3d"),
            ("6a4228", "211832"),
            ("8a5c39", "352850"),
        ],
        web: &[],
    },
    Theme {
        name: "Acid",
        colors: &[
            ("3b4656", "2b3a1f"),
            ("2c3542", "1f2a16"),
            ("56647a", "4f6a35"),
            ("1d2127", "10140c"),
            ("bf4a2b", "5fae1c"),
            ("762e1b", "3b6e11"),
            ("3b8a8f", "5fae1c"),
            ("255659", "3b6e11"),
            ("2f66b3", "5fae1c"),
            ("1d3f6f", "3b6e11"),
            ("ecebe5", "e6edd0"),
            ("d5d3cb", "cdd6b0"),
            ("dcd9d0", "dde6c2"),
            ("cfcabd", "c8d2aa"),
            ("c4c0b5", "bac69a"),
            ("e0a06a", "b7e04a"),
            ("f08a24", "d7ff1f"),
            ("ffb000", "d7ff1f"),
            ("7b4f30", "1c2414"),
            ("6a4228", "151b0f"),
            ("8a5c39", "253019"),
        ],
        web: &[],
    },
    Theme {
        name: "Arctic",
        colors: &[
            ("3b4656", "1f4a5c"),
            ("2c3542", "173846"),
            ("56647a", "3f7f97"),
            ("1d2127", "0d1c22"),
            ("bf4a2b", "19a7c9"),
            ("762e1b", "0f6d84"),
            ("3b8a8f", "19a7c9"),
            ("255659", "0f6d84"),
            ("2f66b3", "19a7c9"),
            ("1d3f6f", "0f6d84"),
            ("ecebe5", "e3f1f5"),
            ("d5d3cb", "c5dde4"),
            ("dcd9d0", "d6e9ee"),
            ("cfcabd", "c0d8df"),
            ("c4c0b5", "b0ccd4"),
            ("e0a06a", "8fd3e6"),
            ("f08a24", "7fe3ff"),
            ("ffb000", "7fe3ff"),
            ("7b4f30", "dfe9ec"),
            ("6a4228", "c9d6da"),
            ("8a5c39", "eef4f6"),
        ],
        web: &[],
    },
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// The index in [`THEMES`] of the theme in use.
pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

/// Sets the theme in use; an index out of range is the first theme.
pub fn set(i: usize) {
    CURRENT.store(if i < THEMES.len() { i } else { 0 }, Ordering::Relaxed);
}

/// The index of the theme called `name` (ignoring ASCII case).
pub fn by_name(name: &str) -> Option<usize> {
    THEMES
        .iter()
        .position(|t| t.name.eq_ignore_ascii_case(name))
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

fn replacement(theme: &Theme, rgb: &[u8]) -> Option<&'static str> {
    theme
        .colors
        .iter()
        .find(|(from, _)| from.as_bytes().eq_ignore_ascii_case(rgb))
        .map(|&(_, to)| to)
}

/// A spider's web from the top left corner over a `w` x `h` part, as SVG elements.
fn web(w: f32, h: f32) -> String {
    let reach = w.hypot(h);
    let mut s = String::from(
        "<g fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.22\" stroke-width=\"0.5\">",
    );
    let spokes = 9;
    for i in 0..=spokes {
        let a = std::f32::consts::FRAC_PI_2 * i as f32 / spokes as f32;
        s += &format!(
            "<path d=\"M0 0 L{:.1} {:.1}\"/>",
            reach * a.cos(),
            reach * a.sin()
        );
    }
    // the threads between the spokes sag toward the corner
    let mut r = 14.0;
    while r < reach {
        let mut d = String::new();
        for i in 0..=spokes {
            let a = std::f32::consts::FRAC_PI_2 * i as f32 / spokes as f32;
            let (x, y) = (r * a.cos(), r * a.sin());
            if i == 0 {
                d += &format!("M{x:.1} {y:.1}");
            } else {
                let m = std::f32::consts::FRAC_PI_2 * (i as f32 - 0.5) / spokes as f32;
                let k = r * 0.9;
                d += &format!(" Q{:.1} {:.1} {x:.1} {y:.1}", k * m.cos(), k * m.sin());
            }
        }
        s += &format!("<path d=\"{d}\"/>");
        r += 14.0 + r * 0.08;
    }
    s += "</g>";
    s
}

/// The number after `key="` in the SVG's root element.
fn attr(svg: &str, key: &str) -> Option<f32> {
    let at = svg.find(&format!("{key}=\""))? + key.len() + 2;
    let end = svg[at..].find('"')? + at;
    svg[at..end].parse().ok()
}

/// The SVG of the part `name` in the theme `i`: its colors replaced, its web drawn.
pub fn apply(i: usize, name: &str, svg: &'static [u8]) -> Cow<'static, [u8]> {
    let Some(theme) = THEMES.get(i).filter(|t| !t.colors.is_empty()) else {
        return Cow::Borrowed(svg);
    };
    let mut out = Vec::with_capacity(svg.len() + 64);
    let mut at = 0;
    while at < svg.len() {
        let c = svg[at];
        if c == b'#' && svg.len() >= at + 7 && svg[at + 1..at + 7].iter().all(|&h| hex(h).is_some())
        {
            out.push(b'#');
            match replacement(theme, &svg[at + 1..at + 7]) {
                Some(to) => out.extend_from_slice(to.as_bytes()),
                None => out.extend_from_slice(&svg[at + 1..at + 7]),
            }
            at += 7;
        } else {
            out.push(c);
            at += 1;
        }
    }
    if theme.web.contains(&name)
        && let Ok(text) = std::str::from_utf8(&out)
        && let (Some(w), Some(h)) = (attr(text, "width"), attr(text, "height"))
        && let Some(end) = text.rfind("</svg>")
    {
        let mut text = text.to_owned();
        text.insert_str(end, &web(w, h));
        out = text.into_bytes();
    }
    Cow::Owned(out)
}

/// A color the app paints itself (a knob's arc) in the theme in use.
pub fn color(rgb: [u8; 3]) -> [u8; 3] {
    let theme = &THEMES[current()];
    let from = format!("{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
    match replacement(theme, from.as_bytes()) {
        Some(to) => {
            let b = to.as_bytes();
            let v = |k: usize| hex(b[k]).unwrap_or(0) * 16 + hex(b[k + 1]).unwrap_or(0);
            [v(0), v(2), v(4)]
        }
        None => rgb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_is_the_art_as_it_is() {
        let svg: &'static [u8] = b"<svg width=\"4\" height=\"4\"><rect fill=\"#3b4656\"/></svg>";
        assert!(matches!(apply(0, "bg_tb303", svg), Cow::Borrowed(_)));
    }

    #[test]
    fn a_theme_replaces_palette_colors_and_keeps_the_others() {
        let svg: &'static [u8] =
            b"<svg width=\"4\" height=\"4\"><rect fill=\"#3B4656\"/><rect fill=\"#12345678\"/></svg>";
        let i = by_name("spider").unwrap();
        let out = apply(i, "knob_22", svg);
        let text = std::str::from_utf8(&out).unwrap();
        assert!(text.contains("#163a8c") && text.contains("#12345678"));
        assert!(!text.contains("stroke-opacity"));
        let web = apply(i, "bg_tb303", svg);
        assert!(std::str::from_utf8(&web).unwrap().contains("stroke-opacity"));
    }
}
