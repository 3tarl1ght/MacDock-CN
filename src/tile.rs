//! macOS Tahoe look for Windows icons (port of IconTile.cs): every icon becomes the same squircle tile.
//! Icons that already are a square tile are trimmed and masked to the squircle; any other shape (circles,
//! gears, folders) sits at ~70% on a light tile, the way Tahoe frames legacy icons.

use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint,
    Point, SpreadMode, Stroke, Transform,
};

const CANVAS: f32 = 256.0;
const BODY: f32 = 226.0; // tile size inside the canvas, leaving room for the shadow
const GLYPH: f32 = 0.76; // a non-tile icon's longest side, relative to the tile

/// Superellipse |x|^5 + |y|^5 = 1: close to Apple's continuous-corner icon shape.
fn squircle(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    const N: usize = 160;
    const E: f64 = 5.0;
    let (cx, cy, a, b) = ((x + w / 2.0) as f64, (y + h / 2.0) as f64, (w / 2.0) as f64, (h / 2.0) as f64);
    let mut p = PathBuilder::new();
    for i in 0..N {
        let t = 2.0 * std::f64::consts::PI * i as f64 / N as f64;
        let (c, s) = (t.cos(), t.sin());
        let px = cx + a * c.signum() * c.abs().powf(2.0 / E);
        let py = cy + b * s.signum() * s.abs().powf(2.0 / E);
        if i == 0 {
            p.move_to(px as f32, py as f32);
        } else {
            p.line_to(px as f32, py as f32);
        }
    }
    p.close();
    p.finish()
}

/// How the plate behind a non-tile icon is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plate {
    White,
    Dark,
    InkDark,
    PaleTint,
    DeepTint,
}

/// The neutral plate for a dark mark: light enough to read as a soft grey card, not a black block.
const DARK_TOP: (u8, u8, u8) = (0xDC, 0xDA, 0xD8);
const DARK_BOTTOM: (u8, u8, u8) = (0xC9, 0xC5, 0xC1);

/// The plate decision: a clear dominant hue tints it, a white-only mark gets the darkest plate, and
/// everything else stays neutral (white for light icons, light grey for dark ones).
fn plate_for(tint: Option<(f32, f32, f32)>, ink: f32) -> Plate {
    if ink > 0.82 {
        Plate::InkDark
    } else if tint.is_some() {
        if ink < 0.48 { Plate::DeepTint } else { Plate::PaleTint }
    } else if ink < 0.48 {
        Plate::Dark
    } else {
        Plate::White
    }
}

/// The tile for an icon at `out` px (the 256 canvas scaled down). Input and output are premultiplied BGRA.
pub fn make(src: &Pixmap, out: u32) -> Option<Pixmap> {
    let (w, h) = (src.width() as usize, src.height() as usize);
    let data = src.data();
    // bounding box of the visible pixels, and how much of it is solid
    let (mut l, mut t, mut r, mut btm) = (w, h, 0usize, 0usize);
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if data[(y * w + x) * 4 + 3] > 40 {
                any = true;
                l = l.min(x);
                r = r.max(x);
                t = t.min(y);
                btm = btm.max(y);
            }
        }
    }
    if !any {
        return None;
    }
    let (bw, bh) = (r - l + 1, btm - t + 1);
    let mut solid = 0usize;
    for y in t..=btm {
        for x in l..=r {
            if data[(y * w + x) * 4 + 3] > 200 {
                solid += 1;
            }
        }
    }
    let fill = solid as f64 / (bw * bh) as f64;
    let square = (bw as f64 - bh as f64).abs() <= 0.08 * bw.max(bh) as f64;
    // a rounded square covers ~86-95% of its box (more with tighter corners), a circle 78.5%
    let is_tile = square && fill > 0.84;
    let tint = dominant(data, w, (l, t, r, btm));
    // how bright the icon's own pixels are: a white-only logo (the art a dark taskbar gets) cannot sit on the
    // pale card, it would be white on white
    let ink = ink_level(data, w, (l, t, r, btm));

    let k = out as f32 / CANVAS;
    let base = Transform::from_scale(k, k);
    let (tx, ty) = ((CANVAS - BODY) / 2.0, (CANVAS - BODY) / 2.0 - 3.0);
    let shape = squircle(tx, ty, BODY, BODY)?;
    let mut pm = Pixmap::new(out, out)?;

    // drop shadow: blur 10, 3 px down, 35% black (in canvas units, scaled)
    if let Some(scaled) = shape.clone().transform(base.pre_translate(0.0, 3.0)) {
        if let Some((sh, ox, oy)) = crate::gfx::shadow(&scaled, 10.0 * k, (0, 0, 0, 0x5A)) {
            pm.draw_pixmap(ox.round() as i32, oy.round() as i32, sh.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }

    let paint_img = PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() };
    // the cropped icon as its own pixmap so it can be scaled from (0, 0)
    let mut crop = Pixmap::new(bw as u32, bh as u32)?;
    crop.draw_pixmap(-(l as i32), -(t as i32), src.as_ref(), &PixmapPaint::default(), Transform::identity(), None);

    if is_tile {
        // a hair larger than the tile so the icon's own rounded corners fall outside the mask
        let over = BODY * 0.02;
        let (ox, oy, ow, oh) = (tx - over, ty - over, BODY + over * 2.0, BODY + over * 2.0);
        let mut mask = Mask::new(out, out)?;
        mask.fill_path(&shape, FillRule::Winding, true, base);
        let tf = base.pre_translate(ox, oy).pre_scale(ow / bw as f32, oh / bh as f32);
        pm.draw_pixmap(0, 0, crop.as_ref(), &paint_img, tf, Some(&mask));
    } else {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        // a pale tile tinted with the icon's own main colour, a touch deeper at the bottom, so each icon
        // reads as its own app instead of a sticker on the same white card (colours are BGRA)
        let mix = |c: (f32, f32, f32), k: f32| Color::from_rgba8(
            (255.0 - (255.0 - c.0) * k) as u8, (255.0 - (255.0 - c.1) * k) as u8, (255.0 - (255.0 - c.2) * k) as u8, 255,
        );
        // a dark icon keeps a dark plate; when its hue is clear, tint that plate instead of washing it
        // out to a pastel
        let deep = |c: (f32, f32, f32), k: f32| Color::from_rgba8(
            (c.0 * k) as u8, (c.1 * k) as u8, (c.2 * k) as u8, 255,
        );
        let (top, bottom) = match (plate_for(tint, ink), tint) {
            // white-only glyphs (Codex, any "light" variant a packaged app ships for the dark taskbar) get a
            // dark plate instead of vanishing on the pale one, the way macOS frames monochrome marks
            (Plate::InkDark, _) => (Color::from_rgba8(0x3B, 0x3A, 0x3F, 255), Color::from_rgba8(0x1B, 0x1A, 0x1E, 255)),
            // only a clearly dominant colour earns a tinted plate; a multicoloured or mostly grey icon
            // reads better on the neutral one
            (Plate::PaleTint, Some(c)) => (mix(c, 0.10), mix(c, 0.26)),
            (Plate::DeepTint, Some(c)) => (deep(c, 0.55), deep(c, 0.38)),
            // a dark icon on a white card looks like a sticker; a light grey plate keeps the mark readable
            // without turning the tile into a black block
            (Plate::Dark, _) => (
                Color::from_rgba8(DARK_TOP.0, DARK_TOP.1, DARK_TOP.2, 255),
                Color::from_rgba8(DARK_BOTTOM.0, DARK_BOTTOM.1, DARK_BOTTOM.2, 255),
            ),
            (Plate::White, _) | (Plate::PaleTint, None) | (Plate::DeepTint, None) => {
                (Color::from_rgba8(255, 255, 255, 255), Color::from_rgba8(0xEC, 0xE7, 0xE6, 255))
            }
        };
        paint.shader = LinearGradient::new(
            Point::from_xy(0.0, ty), Point::from_xy(0.0, ty + BODY),
            vec![GradientStop::new(0.0, top), GradientStop::new(1.0, bottom)],
            SpreadMode::Pad, Transform::identity(),
        )?;
        pm.fill_path(&shape, &paint, FillRule::Winding, base, None);
        let s = BODY * GLYPH / bw.max(bh) as f32;
        let (gw, gh) = (bw as f32 * s, bh as f32 * s);
        let tf = base.pre_translate(tx + (BODY - gw) / 2.0, ty + (BODY - gh) / 2.0).pre_scale(s, s);
        pm.draw_pixmap(0, 0, crop.as_ref(), &paint_img, tf, None);
    }
    // thin light rim, like the glass edge on Tahoe icons
    let mut rim = Paint::default();
    rim.anti_alias = true;
    rim.set_color(Color::from_rgba8(255, 255, 255, 0x40));
    pm.stroke_path(&shape, &rim, &Stroke { width: 2.0, ..Default::default() }, base, None);
    Some(pm)
}

/// The icon's main colour (b, g, r) in its box, but only when one hue family clearly owns it: at least
/// half of the solid pixels are strongly saturated in that hue, and the hue does not spread across four
/// or more bin steps. Grey, pastel, and multicoloured marks (Settings, Edge, Chrome) return None and keep
/// the neutral plate.
fn dominant(data: &[u8], w: usize, (l, t, r, b): (usize, usize, usize, usize)) -> Option<(f32, f32, f32)> {
    let mut bins = [(0u32, 0f32, 0f32, 0f32); 12];
    let mut total = 0u32;
    for y in (t..=b).step_by(2) {
        for x in (l..=r).step_by(2) {
            let i = (y * w + x) * 4;
            let a = data[i + 3];
            if a < 200 {
                continue;
            }
            total += 1;
            let (bb, gg, rr) = (data[i] as f32, data[i + 1] as f32, data[i + 2] as f32);
            let (mx, mn) = (rr.max(gg).max(bb), rr.min(gg).min(bb));
            if mx < 40.0 || (mx - mn) / mx < 0.55 {
                continue;
            }
            let d = mx - mn;
            let h = if mx == rr { ((gg - bb) / d).rem_euclid(6.0) } else if mx == gg { (bb - rr) / d + 2.0 } else { (rr - gg) / d + 4.0 };
            let k = ((h * 2.0) as usize).min(11);
            bins[k].0 += 1;
            bins[k].1 += bb;
            bins[k].2 += gg;
            bins[k].3 += rr;
        }
    }
    let best = *bins.iter().max_by_key(|b| b.0)?;
    let need = (total as f32 * 0.10).ceil() as u32;
    // longest run of adjacent occupied bins, wrapping around red
    let mut run_max = 0usize;
    let mut run_best = 0u32;
    for start in 0..12 {
        let mut run = 0usize;
        let mut count = 0u32;
        while run < 12 && bins[(start + run) % 12].0 >= need {
            count += bins[(start + run) % 12].0;
            run += 1;
        }
        run_max = run_max.max(run);
        run_best = run_best.max(count);
    }
    let saturated: u32 = bins.iter().map(|b| b.0).sum();
    if total == 0
        || (run_best as f32) < (total as f32) * 0.50
        || (run_best as f32) < (saturated as f32) * 0.75
        || run_max > 3
    {
        return None;
    }
    let n = best.0 as f32;
    Some((best.1 / n, best.2 / n, best.3 / n))
}

/// Mean luminance (0..1) of the icon's solid pixels (BT.709 on its premultiplied BGRA):
/// 1.0 for a white-only logo, low for a dark one.
fn ink_level(data: &[u8], w: usize, (l, t, r, b): (usize, usize, usize, usize)) -> f32 {
    let (mut sum, mut n) = (0f64, 0u32);
    for y in (t..=b).step_by(2) {
        for x in (l..=r).step_by(2) {
            let i = (y * w + x) * 4;
            if data[i + 3] < 200 {
                continue;
            }
            let (bb, gg, rr) = (data[i] as f64, data[i + 1] as f64, data[i + 2] as f64);
            sum += (0.0722 * bb + 0.7152 * gg + 0.2126 * rr) / 255.0;
            n += 1;
        }
    }
    if n == 0 { 0.0 } else { (sum / n as f64) as f32 }
}

/// A user-picked icon: trimmed to its visible pixels and fitted into the tile's box, no plate or mask
/// (it brings its own shape, e.g. a macOS-style PNG).
pub fn fit(src: &Pixmap, out: u32) -> Option<Pixmap> {
    let (w, h) = (src.width() as usize, src.height() as usize);
    let data = src.data();
    let (mut l, mut t, mut r, mut b) = (w, h, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            if data[(y * w + x) * 4 + 3] > 8 {
                l = l.min(x);
                r = r.max(x);
                t = t.min(y);
                b = b.max(y);
            }
        }
    }
    if r < l || b < t {
        return None;
    }
    let (bw, bh) = ((r - l + 1) as f32, (b - t + 1) as f32);
    let k = out as f32 / CANVAS;
    let s = BODY / bw.max(bh);
    let (ox, oy) = ((CANVAS - bw * s) / 2.0, (CANVAS - bh * s) / 2.0 - 3.0);
    let mut pm = Pixmap::new(out, out)?;
    let tf = Transform::from_scale(k, k).pre_translate(ox, oy).pre_scale(s, s).pre_translate(-(l as f32), -(t as f32));
    let paint = PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() };
    pm.draw_pixmap(0, 0, src.as_ref(), &paint, tf, None);
    Some(pm)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test icon made of equal-width vertical stripes, given as premultiplied BGRA.
    fn stripes(colors: &[[u8; 4]]) -> Pixmap {
        let w = 60usize;
        let mut data = vec![0u8; w * w * 4];
        for y in 0..w {
            for x in 0..w {
                let c = colors[x * colors.len() / w];
                let i = (y * w + x) * 4;
                data[i..i + 4].copy_from_slice(&c);
            }
        }
        Pixmap::from_vec(data, tiny_skia::IntSize::from_wh(w as u32, w as u32).unwrap()).unwrap()
    }

    fn tint_of(pm: &Pixmap) -> Option<(f32, f32, f32)> {
        dominant(pm.data(), pm.width() as usize, (0, 0, pm.width() as usize - 1, pm.height() as usize - 1))
    }

    #[test]
    fn only_one_clear_hue_gets_a_tint() {
        // one saturated colour owning the icon: tinted
        assert!(tint_of(&stripes(&[[200, 80, 20, 255]])).is_some());
        // grey: neutral
        assert!(tint_of(&stripes(&[[128, 128, 128, 255]])).is_none());
        // pale blue: not "clearly coloured"
        assert!(tint_of(&stripes(&[[210, 205, 190, 255]])).is_none());
    }

    #[test]
    fn multicolour_and_small_accents_stay_neutral() {
        // Chrome-like four-way colour wheel
        assert!(tint_of(&stripes(&[
            [0, 0, 220, 255],
            [0, 220, 0, 255],
            [220, 0, 0, 255],
            [0, 220, 220, 255],
        ]))
        .is_none());
        // two equal, unrelated hues
        assert!(tint_of(&stripes(&[[220, 20, 20, 255], [20, 20, 220, 255]])).is_none());
        // one blue accent covering a tenth of a grey gear
        let mut colors = vec![[128u8, 128, 128, 255]; 10];
        colors[0] = [170, 90, 20, 255];
        assert!(tint_of(&stripes(&colors)).is_none());
    }

    #[test]
    fn plate_follows_brightness_and_tint() {
        let blue = Some((200.0, 80.0, 20.0));
        assert_eq!(plate_for(None, 0.95), Plate::InkDark);
        assert_eq!(plate_for(None, 0.60), Plate::White);
        assert_eq!(plate_for(None, 0.30), Plate::Dark);
        assert_eq!(plate_for(blue, 0.60), Plate::PaleTint);
        assert_eq!(plate_for(blue, 0.30), Plate::DeepTint);
    }

    #[test]
    fn dark_marks_stay_on_a_light_plate() {
        for c in [DARK_TOP, DARK_BOTTOM] {
            let luma = 0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32;
            assert!(luma > 170.0, "the dark-icon plate must stay light: {c:?} has luma {luma}");
        }
    }
}
