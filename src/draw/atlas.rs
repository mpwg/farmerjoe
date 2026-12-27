// SPDX-License-Identifier: AGPL-3.0-or-later
//! Load independently editable sheets and rasterise the font once per session.
use super::{Canvas, Files, Region};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, VariableFont, point};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::{collections::HashMap, io::Cursor};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Art {
    version: u8,
    font: String,
    weight: f32,
    sheets: Vec<Sheet>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    file: String,
    regions: HashMap<String, [u32; 4]>,
}

pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
struct Builder {
    atlas: Atlas,
    x: u32,
    y: u32,
    next: u32,
}
impl Builder {
    fn new() -> Self {
        Self {
            atlas: Atlas {
                width: 4096,
                height: 0,
                rgba: Vec::new(),
            },
            x: 0,
            y: 0,
            next: 0,
        }
    }
    fn reserve(&mut self, w: u32, h: u32) -> Result<(u32, u32)> {
        let atlas = &mut self.atlas;
        ensure!(
            w > 0 && w <= atlas.width && h > 0 && h <= 4096,
            "Ungültige Bildgröße {w} × {h}"
        );
        if self.x + w > atlas.width {
            self.x = 0;
            self.y = self.next;
        }
        let start = (self.x, self.y);
        self.x += w + 2;
        self.next = self.next.max(self.y + h + 2);
        ensure!(self.next <= 4096, "Texturatlas zu groß");
        if self.next > atlas.height {
            atlas.height = self.next;
            atlas
                .rgba
                .resize((atlas.width * atlas.height * 4) as usize, 0);
        }
        Ok(start)
    }
    fn row(&mut self, x: u32, y: u32, w: u32) -> &mut [u8] {
        let i = ((y * self.atlas.width + x) * 4) as usize;
        &mut self.atlas.rgba[i..i + 4 * w as usize]
    }
    fn sheet(
        &mut self,
        data: &[u8],
        sheet: &Sheet,
        regions: &mut HashMap<String, Region>,
    ) -> Result<()> {
        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info()?;
        let (w, h) = reader.info().size();
        let (x, y) = self.reserve(w, h)?;
        let mut pixels = vec![0; reader.output_buffer_size().context("PNG-Größe")?];
        let info = reader.next_frame(&mut pixels)?;
        for (dy, line) in pixels
            .chunks_exact(info.line_size)
            .take(h as usize)
            .enumerate()
        {
            let dst = self.row(x, y + dy as u32, w);
            match info.color_type {
                png::ColorType::Rgba => dst.copy_from_slice(line),
                png::ColorType::Rgb => {
                    for (rgb, out) in line
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .zip(dst.as_chunks_mut::<4>().0)
                    {
                        out[..3].copy_from_slice(rgb);
                        out[3] = 255;
                    }
                }
                _ => anyhow::bail!("RGB oder RGBA erwartet"),
            }
        }
        for (id, &[left, top, right, bottom]) in &sheet.regions {
            ensure!(
                left < right && top < bottom && right <= w && bottom <= h,
                "{id}: Ausschnitt außerhalb von {w}×{h}"
            );
            let inset = Vec2::splat(0.5);
            let min = Vec2::new((x + left) as f32, (y + top) as f32) + inset;
            let max = Vec2::new((x + right) as f32, (y + bottom) as f32) - inset;
            ensure!(
                regions.insert(id.clone(), Region { min, max }).is_none(),
                "Doppelte Grafik {id}"
            );
        }
        Ok(())
    }
    fn mask(
        &mut self,
        w: u32,
        h: u32,
        f: impl FnOnce(&mut dyn FnMut(u32, u32, f32)),
    ) -> Result<Region> {
        let (x, y) = self.reserve(w, h)?;
        f(&mut |dx, dy, a| {
            self.row(x + dx, y + dy, 1).copy_from_slice(&[
                255,
                255,
                255,
                (a.clamp(0., 1.) * 255.).round() as u8,
            ]);
        });
        let min = Vec2::new(x as f32, y as f32);
        Ok(Region {
            min,
            max: min + Vec2::new(w as f32, h as f32),
        })
    }
}
#[derive(Clone, Copy)]
pub(super) struct Letter {
    pub region: Region,
    pub offset: Vec2,
    pub size: Vec2,
    pub advance: f32,
}
pub(super) struct Typeface(HashMap<char, Letter>);
impl Typeface {
    pub fn glyph(&self, ch: char) -> Letter {
        self.0.get(&ch).copied().unwrap_or_else(|| self.0[&'?'])
    }
    fn load(bytes: &[u8], weight: f32, b: &mut Builder) -> Result<Self> {
        let mut font = FontRef::try_from_slice(bytes)?;
        ensure!(
            font.set_variation(b"wght", weight),
            "Schrift ohne Gewichtsachse"
        );
        let raster = 64.0;
        let scale = PxScale::from(raster);
        let scaled = font.as_scaled(scale);
        let mut letters = HashMap::new();
        for ch in (' '..='~').chain("äÄüÜöÖßẞ·×–−…éà’".chars()) {
            let id = font.glyph_id(ch);
            if id.0 == 0 {
                continue;
            }
            let mut glyph = Letter {
                advance: scaled.h_advance(id) / raster,
                size: Vec2::ZERO,
                offset: Vec2::ZERO,
                region: Region {
                    min: Vec2::ZERO,
                    max: Vec2::ZERO,
                },
            };
            if let Some(outlined) =
                scaled.outline_glyph(id.with_scale_and_position(scale, point(0., 0.)))
            {
                let rect = outlined.px_bounds();
                glyph.offset = Vec2::new(
                    rect.min.x,
                    rect.min.y + (scaled.ascent() + scaled.descent()) * 0.5,
                ) / raster;
                glyph.size = Vec2::new(rect.width(), rect.height()) / raster;
                glyph.region = b.mask(rect.width() as u32, rect.height() as u32, |emit| {
                    outlined.draw(emit)
                })?;
            }
            letters.insert(ch, glyph);
        }
        ensure!(letters.contains_key(&'?'), "Ungültige Schriftdatei");
        Ok(Self(letters))
    }
}
pub(super) fn load(files: &Files) -> Result<(Canvas, Atlas)> {
    let art: Art = serde_json::from_slice(&files.read("art.json")?).context("art.json")?;
    ensure!(art.version == 1, "art.json: Unbekannte Version");
    let mut b = Builder::new();
    let mut regions = HashMap::new();
    for sheet in &art.sheets {
        b.sheet(&files.read(&sheet.file)?, sheet, &mut regions)
            .with_context(|| format!("art.json / {}", sheet.file))?;
    }
    let mut font = Typeface::load(&files.read(&art.font)?, art.weight, &mut b)
        .context("art.json / Schrift")?;
    let n = 96;
    let mut circle = b.mask(n, n, |put| {
        for y in 0..n {
            for x in 0..n {
                let d =
                    (Vec2::new(x as f32, y as f32) - Vec2::splat((n - 1) as f32 * 0.5)).length();
                put(x, y, n as f32 * 0.5 - d);
            }
        }
    })?;
    let scale = Vec2::new(b.atlas.width as f32, b.atlas.height as f32);
    for r in regions
        .values_mut()
        .chain(font.0.values_mut().map(|g| &mut g.region))
        .chain([&mut circle])
    {
        r.min /= scale;
        r.max /= scale;
    }
    Ok((
        Canvas {
            size: Vec2::ONE,
            regions,
            font,
            circle,
            vertices: Vec::with_capacity(15000),
        },
        b.atlas,
    ))
}
