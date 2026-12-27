package at.mat.farmerjoe;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.widget.Toast;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.concurrent.atomic.AtomicReference;

/** Nur die ausgewählte Datei öffnen. Der Spielkern validiert den Hof vor der Vorschau. */
final class SavePicker {
    private static final int OPEN = 10;
    private static final int CREATE = 11;
    private final AtomicReference<String> result = new AtomicReference<>();
    private int request;
    private byte[] export;

    String poll() {
        return result.getAndSet(null);
    }

    void choose(Activity owner, String json) {
        if (request != 0) return;
        result.set(null);
        Intent dialog;
        if (json == null) {
            // Einige Dateianbieter erkennen .json nur als allgemeine Datei.
            dialog = new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*");
            request = OPEN;
        } else {
            try {
                export = SaveData.encode(json);
            } catch (IOException error) {
                Toast.makeText(owner, "Spielstand zu groß.", Toast.LENGTH_LONG).show();
                return;
            }
            dialog = new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json")
                .putExtra(Intent.EXTRA_TITLE, "FarmerJoes.json");
            request = CREATE;
        }
        try {
            owner.startActivityForResult(dialog.addCategory(Intent.CATEGORY_OPENABLE), request);
        } catch (ActivityNotFoundException | SecurityException error) {
            clear();
            Toast.makeText(owner, "Dateiauswahl nicht verfügbar.", Toast.LENGTH_LONG).show();
        }
    }

    void finish(Activity owner, int code, int status, Intent data) {
        if (request == 0 || code != request) return;
        Uri file = data == null ? null : data.getData();
        if (status != Activity.RESULT_OK || file == null || !"content".equals(file.getScheme())) {
            clear();
            return;
        }
        byte[] bytes = export;
        // Auch langsame Dokumentanbieter dürfen das Zeichnen und die Eingabe nicht blockieren.
        new Thread(() -> {
            String imported = null;
            try {
                if (code == OPEN) {
                    try (InputStream input = owner.getContentResolver().openInputStream(file)) {
                        if (input == null) throw new IOException();
                        imported = SaveData.read(input);
                    }
                } else {
                    try (OutputStream output = owner.getContentResolver().openOutputStream(file, "wt")) {
                        if (output == null) throw new IOException();
                        output.write(bytes);
                    }
                }
            } catch (IOException | RuntimeException error) {
                owner.runOnUiThread(() -> complete(owner, null, "Datei konnte nicht übertragen werden."));
                return;
            }
            String content = imported;
            owner.runOnUiThread(() -> complete(owner, content, code == CREATE ? "Hof exportiert." : null));
        }, "FarmerJoe-Dokument").start();
    }

    private void complete(Activity owner, String content, String message) {
        clear();
        if (owner.isDestroyed() || owner.isFinishing()) return;
        result.set(content);
        if (message != null) Toast.makeText(owner, message, Toast.LENGTH_LONG).show();
    }

    private void clear() {
        request = 0;
        export = null;
    }
}
