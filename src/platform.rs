//! Android-Dienste auf dem Spielthread. Die Activity koordiniert den Zugriff auf die UI.
use jni::{
    Env, JValue, JavaVM,
    errors::Result,
    jni_sig, jni_str,
    objects::{JClass, JObject, JString},
    refs::Global,
    strings::JNIStr,
};
use std::cell::RefCell;
use winit::platform::android::activity::AndroidApp;

thread_local! {
    static APP: RefCell<Option<AndroidApp>> = const { RefCell::new(None) };
}

pub fn init(app: AndroidApp) {
    APP.replace(Some(app));
}

fn with_activity<T: Default>(
    call: impl for<'local> FnOnce(&mut Env<'local>, JClass<'local>) -> Result<T>,
) -> T {
    APP.with_borrow(|app| {
        let Some(app) = app else {
            return T::default();
        };
        // android-activity hat die VM bereits beim Einstieg in android_main registriert.
        let result = JavaVM::singleton().and_then(|vm| {
            vm.attach_current_thread(|env| {
                let raw = app.activity_as_ptr().cast();
                // SAFETY: AndroidApp hält die globale Referenz während der gesamten Ausleihe
                // gültig. Der Cast leiht sie nur und löscht sie beim Verlassen nicht.
                let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
                let class = env.get_object_class(&*activity)?;
                call(env, class)
            })
        });
        result.unwrap_or_else(|error| {
            eprintln!("Farmer Joe’s: Android-Dienst fehlgeschlagen: {error}");
            T::default()
        })
    })
}

pub fn play(event: i32) {
    with_activity(|env, class| {
        env.call_static_method(
            class,
            jni_str!("play"),
            jni_sig!("(I)V"),
            &[JValue::Int(event)],
        )?
        .v()
    });
}

fn send_text(method: &JNIStr, text: &str) {
    with_activity(|env, class| {
        let text = env.new_string(text)?;
        env.call_static_method(
            class,
            method,
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::from(&text)],
        )?
        .v()
    });
}

pub fn speak(text: &str) {
    send_text(jni_str!("speak"), text);
}

pub fn export(json: &str) {
    send_text(jni_str!("exportSave"), json);
}

pub fn import() {
    with_activity(|env, class| {
        env.call_static_method(class, jni_str!("importSave"), jni_sig!("()V"), &[])?
            .v()
    });
}

pub fn poll() -> Option<String> {
    with_activity(|env, class| {
        let value = env
            .call_static_method(
                class,
                jni_str!("pollSave"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        if value.is_null() {
            return Ok(None);
        }
        env.cast_local::<JString>(value)?
            .try_to_string(env)
            .map(Some)
    })
}
