// SPDX-License-Identifier: AGPL-3.0-or-later
#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    farmerjoe::native::run()
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Android startet über NativeActivity. Bitte cargo xtask android verwenden.");
}
