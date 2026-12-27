//! Android stellt die Ton- und Sprachdienste. Alle Aufrufe erfolgen aus Rust.
use jni::{
    Env, JavaVM, bind_java_type,
    errors::Result,
    objects::{IntoAuto, Reference},
    refs::Global,
};

bind_java_type! { pub(super) Context => "android.content.Context" }
bind_java_type! { Listener => "android.speech.tts.TextToSpeech$OnInitListener" }
bind_java_type! { Bundle => "android.os.Bundle" }
bind_java_type! {
    Tone => "android.media.ToneGenerator",
    constructors { fn new(stream: i32, volume: i32) },
    methods {
        fn start_tone(id: i32, duration: i32) -> bool,
        fn release(),
    }
}
bind_java_type! {
    Locale => "java.util.Locale",
    methods { fn get_language() -> JString }
}
bind_java_type! {
    Voice => "android.speech.tts.Voice",
    type_map { Locale => "java.util.Locale" },
    methods {
        fn get_locale() -> Locale,
        fn get_features() -> JSet,
        fn is_network_connection_required() -> bool,
    }
}
bind_java_type! {
    Speech => "android.speech.tts.TextToSpeech",
    type_map {
        Context => "android.content.Context",
        Listener => "android.speech.tts.TextToSpeech$OnInitListener",
        Bundle => "android.os.Bundle",
        Voice => "android.speech.tts.Voice",
    },
    constructors { fn new(context: Context, listener: Listener) },
    methods {
        fn get_voices() -> JSet,
        fn set_voice(voice: Voice) -> i32,
        fn speak(text: JCharSequence, queue: i32, params: Bundle, id: JString) -> i32,
        fn shutdown(),
    }
}

#[derive(Default)]
pub(super) struct Audio {
    tones: Option<Global<Tone<'static>>>,
    speech: Option<Global<Speech<'static>>>,
    ready: bool,
}

impl Audio {
    pub fn init(&mut self, env: &mut Env, context: &Context) -> Result<()> {
        // Der Dienst verbindet sich asynchron. Erst sprechen, wenn eine lokale Stimme bereit ist.
        let speech = Speech::new(env, context, Listener::null())?;
        self.speech = Some(env.new_global_ref(speech)?);
        Ok(())
    }

    pub fn play(&mut self, env: &mut Env, event: i32) -> Result<()> {
        let (tone, duration) = match event {
            0 => (24, 35),  // TONE_PROP_BEEP
            1 => (25, 300), // TONE_PROP_ACK
            2 => (28, 270), // TONE_PROP_BEEP2
            3 => (26, 140), // TONE_PROP_NACK
            _ => return Ok(()),
        };
        if self.tones.is_none() {
            let generator = Tone::new(env, 3, 35)?; // STREAM_MUSIC
            self.tones = Some(env.new_global_ref(generator)?);
        }
        if let Some(generator) = &self.tones {
            generator.start_tone(env, tone, duration)?;
        }
        Ok(())
    }

    pub fn speak(&mut self, env: &mut Env, text: &str) -> Result<()> {
        let Some(speech) = &self.speech else {
            return Ok(());
        };
        if !self.ready {
            self.ready = select_offline_voice(env, speech)?;
        }
        if self.ready {
            let sentence = env.new_string(text)?;
            let id = env.new_string("farmerjoe")?;
            self.ready =
                speech.speak(env, sentence.as_char_sequence(), 0, Bundle::null(), id)? == 0;
        }
        Ok(())
    }
}

fn select_offline_voice(env: &mut Env, speech: &Speech) -> Result<bool> {
    let voices = speech.get_voices(env)?;
    if voices.is_null() {
        return Ok(false);
    }
    let missing = env.new_string("notInstalled")?;
    let iter = voices.iterator(env)?;
    while let Some(item) = iter.next(env)? {
        let voice = env.cast_local::<Voice>(item)?.auto();
        if voice.is_network_connection_required(env)? {
            continue;
        }
        let locale = voice.get_locale(env)?.auto();
        let language = locale.get_language(env)?.auto();
        if language.try_to_string(env)? != "de" {
            continue;
        }
        let features = voice.get_features(env)?.auto();
        if !features.is_null()
            && !features.contains(env, &missing)?
            && speech.set_voice(env, &*voice)? == 0
        {
            return Ok(true);
        }
    }
    Ok(false)
}

impl Drop for Audio {
    fn drop(&mut self) {
        if let Ok(vm) = JavaVM::singleton() {
            if let Some(speech) = self.speech.take() {
                let _ = vm.attach_current_thread(|env| speech.shutdown(env));
            }
            if let Some(tones) = self.tones.take() {
                let _ = vm.attach_current_thread(|env| tones.release(env));
            }
        }
    }
}
