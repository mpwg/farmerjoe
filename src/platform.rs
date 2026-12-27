//! NativeActivity stellt das Android-Fenster. Alle App-Funktionen liegen in Rust.
#[path = "../android/audio.rs"]
mod audio;
#[path = "../android/transfer.rs"]
mod transfer;

use audio::{Audio, Context};
use jni::{Env, JValue, JavaVM, errors::Result, jni_sig, jni_str, objects::JObject, refs::Global};
use std::cell::RefCell;
use winit::platform::android::activity::AndroidApp;

struct Services {
    app: AndroidApp,
    audio: Audio,
    imported: Option<String>,
}

thread_local! {
    static SERVICES: RefCell<Option<Services>> = const { RefCell::new(None) };
}

fn invoke(f: impl FnOnce(&mut Env) -> Result<()>) {
    if let Err(error) = JavaVM::singleton().and_then(|vm| vm.attach_current_thread(f)) {
        eprintln!("Android-Dienst fehlgeschlagen: {error}");
    }
}

fn on_main(app: &AndroidApp, f: impl FnOnce(&mut Env, &JObject) -> Result<()> + Send + 'static) {
    let owner = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        invoke(|env| {
            let raw = owner.activity_as_ptr().cast();
            // SAFETY: Die AndroidApp hält die globale Referenz bis zum Ende der Ausleihe
            // gültig. Der Cast leiht nur und übernimmt kein Eigentum.
            let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
            f(env, &activity)
        });
    }));
}

fn status(app: &AndroidApp, message: &'static str) {
    on_main(app, move |env, activity| {
        let text = env.new_string(message)?;
        let toast = env
            .call_static_method(
                jni_str!("android/widget/Toast"),
                jni_str!("makeText"),
                jni_sig!(
                    "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;"
                ),
                &[JValue::from(activity), JValue::from(&text), JValue::Int(1)],
            )?
            .l()?;
        env.call_method(toast, jni_str!("show"), jni_sig!("()V"), &[])?
            .v()
    });
}

pub fn init(app: AndroidApp) {
    if let Some(path) = app.external_data_path() {
        let _ = std::fs::create_dir_all(path.join("Transfer"));
    }
    on_main(&app, |env, activity| {
        let window = env
            .call_method(
                activity,
                jni_str!("getWindow"),
                jni_sig!("()Landroid/view/Window;"),
                &[],
            )?
            .l()?;
        let decor = env
            .call_method(
                window,
                jni_str!("getDecorView"),
                jni_sig!("()Landroid/view/View;"),
                &[],
            )?
            .l()?;
        // IMMERSIVE_STICKY, HIDE_NAVIGATION und FULLSCREEN sind auch auf Android 9 verfügbar.
        env.call_method(
            decor,
            jni_str!("setSystemUiVisibility"),
            jni_sig!("(I)V"),
            &[JValue::Int(0x1006)],
        )?
        .v()
    });
    let mut audio = Audio::default();
    invoke(|env| {
        let raw = app.activity_as_ptr().cast();
        // SAFETY: Die Activity ist ein Context. Ihre globale Referenz gehört AndroidApp
        // und bleibt gültig, solange dieser Aufruf sie ausleiht.
        let context = unsafe { env.as_cast_raw::<Global<Context>>(&raw)? };
        audio.init(env, &context)
    });
    SERVICES.replace(Some(Services {
        app,
        audio,
        imported: None,
    }));
}

fn with_services(f: impl FnOnce(&mut Services)) {
    SERVICES.with_borrow_mut(|services| {
        if let Some(services) = services {
            f(services);
        }
    });
}

pub fn play(event: i32) {
    with_services(|services| invoke(|env| services.audio.play(env, event)));
}

pub fn speak(text: &str) {
    with_services(|services| invoke(|env| services.audio.speak(env, text)));
}

pub fn export(json: &str) {
    with_services(|services| {
        let exported = services
            .app
            .external_data_path()
            .is_some_and(|path| transfer::export(&path.join("Transfer"), json).is_ok());
        status(
            &services.app,
            if exported {
                "Hof in Transfer/Export.json gesichert."
            } else {
                "Export fehlgeschlagen."
            },
        );
    });
}

pub fn import() {
    with_services(|services| {
        services.imported = services
            .app
            .external_data_path()
            .and_then(|path| transfer::import(&path.join("Transfer")).ok());
        if services.imported.is_none() {
            status(
                &services.app,
                "Transfer/Import.json fehlt oder ist ungültig.",
            );
        }
    });
}

pub fn poll() -> Option<String> {
    SERVICES.with_borrow_mut(|slot| slot.as_mut()?.imported.take())
}

pub fn asset(path: &str) -> anyhow::Result<Vec<u8>> {
    use anyhow::Context as _;
    let name = std::ffi::CString::new(path)?;
    SERVICES.with_borrow(|slot| {
        let manager = slot
            .as_ref()
            .context("Android ist nicht initialisiert")?
            .app
            .asset_manager();
        let mut file = manager
            .open(&name)
            .with_context(|| format!("APK assets/{path} fehlt"))?;
        Ok(file.buffer()?.to_vec())
    })
}
