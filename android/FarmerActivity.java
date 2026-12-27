package at.mat.farmerjoe;

import android.app.NativeActivity;
import android.content.Intent;
import android.media.AudioManager;
import android.media.ToneGenerator;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.tts.TextToSpeech;
import android.speech.tts.Voice;
import android.util.Log;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;

import java.util.Set;

/** Kleine Android-Brücke für Vollbild, Tonsignale und die lokale Sprachausgabe. */
public final class FarmerActivity extends NativeActivity {
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static final int[] TONES = {
        ToneGenerator.TONE_PROP_BEEP, ToneGenerator.TONE_PROP_ACK,
        ToneGenerator.TONE_PROP_BEEP2, ToneGenerator.TONE_PROP_NACK
    };
    // Rust ruft die statischen Methoden vom Spielthread aus auf.
    private static volatile FarmerActivity active;
    private final SavePicker saves = new SavePicker();
    private ToneGenerator tones;
    private TextToSpeech speech;
    private boolean voiceReady;
    private String pending;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        try {
            tones = new ToneGenerator(AudioManager.STREAM_MUSIC, 35);
        } catch (RuntimeException error) {
            Log.w("FarmerJoe", "Tonsignale nicht verfügbar", error);
        }
        try {
            speech = new TextToSpeech(this, status -> MAIN.post(() -> prepareSpeech(status)));
        } catch (SecurityException error) {
            Log.w("FarmerJoe", "Sprachausgabe nicht verfügbar", error);
        }
    }

    private void prepareSpeech(int status) {
        if (speech == null || status != TextToSpeech.SUCCESS) return;
        Set<Voice> voices = speech.getVoices();
        if (voices == null) return;
        // Keine Installation anstoßen und keinen Text an eine Netzstimme weitergeben.
        for (Voice voice : voices) {
            if (voice.getLocale().getLanguage().equals("de")
                    && !voice.isNetworkConnectionRequired()
                    && !voice.getFeatures().contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)
                    && speech.setVoice(voice) == TextToSpeech.SUCCESS) {
                voiceReady = true;
                if (active == this && pending != null) say(pending);
                return;
            }
        }
    }

    public static void play(int event) {
        MAIN.post(() -> {
            if (active != null && active.tones != null && event >= 0 && event < TONES.length) {
                active.tones.startTone(TONES[event], event == 3 ? 140 : 300);
            }
        });
    }

    public static void speak(String text) {
        MAIN.post(() -> {
            if (active != null) active.say(text);
        });
    }

    public static void exportSave(String json) {
        MAIN.post(() -> {
            if (active != null && json != null) active.saves.choose(active, json);
        });
    }

    public static void importSave() {
        MAIN.post(() -> {
            if (active != null) active.saves.choose(active, null);
        });
    }

    public static String pollSave() {
        FarmerActivity current = active;
        return current == null ? null : current.saves.poll();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        saves.finish(this, requestCode, resultCode, data);
    }

    private void say(String text) {
        if (!voiceReady) {
            pending = text;
            return;
        }
        pending = null;
        speech.speak(text, TextToSpeech.QUEUE_FLUSH, null, "farmerjoe");
    }

    @Override
    protected void onResume() {
        super.onResume();
        active = this;
    }

    @Override
    protected void onPause() {
        if (active == this) active = null;
        pending = null;
        if (tones != null) tones.stopTone();
        if (voiceReady) speech.stop();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (tones != null) tones.release();
        if (speech != null) speech.shutdown();
        speech = null;
        super.onDestroy();
    }

    @Override
    @SuppressWarnings("deprecation")  // Das Fire mit Android 9 benötigt den älteren Vollbildmodus.
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            if (Build.VERSION.SDK_INT < 30) {
                getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
            } else {
                WindowInsetsController controller = getWindow().getInsetsController();
                controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(WindowInsets.Type.systemBars());
            }
        }
    }
}
