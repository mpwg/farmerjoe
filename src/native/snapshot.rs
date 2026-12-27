// SPDX-License-Identifier: AGPL-3.0-or-later
use super::{Files, Settings};
use crate::{app::App, gpu::Gpu};
use anyhow::{Context, Result, ensure};
use std::{ffi::OsString, fs, io::BufWriter, path::Path};
use winit::dpi::PhysicalSize;

pub(super) fn capture(mut files: Files, settings: &Settings, args: &[OsString]) -> Result<()> {
    ensure!(
        matches!(args.len(), 1 | 2),
        "Aufruf: farmerjoe --snapshot DATEI.png [BREITExHÖHE]"
    );
    let path = Path::new(&args[0]);
    ensure!(
        path.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("png")),
        "Datei mit Endung .png angeben"
    );
    let [width, height] = if let Some(size) = args.get(1) {
        let (w, h) = size
            .to_str()
            .and_then(|s| s.split_once('x'))
            .context("Format BREITExHÖHE erwartet")?;
        [w.parse()?, h.parse()?]
    } else {
        settings.snapshot_size
    };
    ensure!(width > 0 && height > 0, "Ungültige Aufnahmegröße");
    let size = PhysicalSize::new(width, height);

    // Auch automatische Sicherungen und das Laden älterer Spielstände bleiben vollständig isoliert.
    let work = std::env::temp_dir().join(format!("farmerjoe-snapshot-{}", std::process::id()));
    fs::create_dir(&work)?;
    let result = (|| {
        let save = work.join("hof-v1.json");
        if std::env::var_os("FARMERJOE_SAVE").is_some() && files.save.try_exists()? {
            fs::copy(&files.save, &save).context("Testspielstand kopieren")?;
        }
        files.save = save;
        let (mut app, atlas) = App::new(&files)?;
        let gpu = Gpu::new(None, atlas)?;
        let data = gpu.snapshot(size, || {
            app.resize(super::pixels(size));
            let vertices = app.draw();
            eprintln!("{width}×{height} · {} Dreiecke", vertices.len() / 3);
            vertices
        })?;
        let output = BufWriter::new(fs::File::create(path)?);
        let mut png = png::Encoder::new(output, width, height);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let mut writer = png.write_header()?;
        writer.write_image_data(&data)?;
        writer.finish()?;
        eprintln!("Vorschau gespeichert in {}", path.display());
        Ok(())
    })();
    result.and(fs::remove_dir_all(work).context("Vorschauverzeichnis entfernen"))
}
