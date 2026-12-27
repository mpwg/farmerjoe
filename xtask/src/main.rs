// SPDX-License-Identifier: AGPL-3.0-or-later
mod android;
mod macos;

fn main() -> std::io::Result<()> {
    std::env::set_current_dir(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap(),
    )?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("macos") if args.len() == 1 => macos::run(),
        Some("android") if args.len() == 1 => android::run(),
        Some("all") if args.len() == 1 => {
            macos::run()?;
            android::run()
        }
        _ => Err(std::io::Error::other("cargo xtask macos | android | all")),
    }
}

pub fn invoke(command: &mut std::process::Command) -> std::io::Result<String> {
    use std::process::Stdio;
    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .stdin(Stdio::inherit())
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        return Err(std::io::Error::other(format!(
            "{:?} ({}): {}",
            command.get_program(),
            output.status,
            text
        )));
    }
    Ok(text.into_owned())
}
