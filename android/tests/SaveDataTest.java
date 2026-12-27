package at.mat.farmerjoe;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.util.Arrays;

/** Auf dem Bauhost ausführbar, auch ohne Emulator oder angeschlossenes Tablet. */
public final class SaveDataTest {
    public static void main(String[] args) throws IOException {
        String example = "{\"name\":\"Joes Mühle 🌾\"}";
        String full = "ä".repeat(SaveData.LIMIT / 2);
        for (String text : new String[]{example, full}) {
            byte[] data = SaveData.encode(text);
            if (!text.equals(SaveData.read(new ByteArrayInputStream(data)))) {
                throw new AssertionError("UTF-8-Übertragung hat den Spielstand verändert");
            }
        }

        try {
            SaveData.encode(full + "!");
            throw new AssertionError("Zu großer Export zugelassen");
        } catch (IOException expected) {
            // Ein weiteres ASCII-Zeichen überschreitet das Byte-Limit.
        }
        reject(new byte[]{(byte) 0xc3}); // Abgeschnittenes UTF-8-Zeichen
        reject(Arrays.copyOf(SaveData.encode(full), SaveData.LIMIT + 1));
    }

    private static void reject(byte[] data) {
        try {
            SaveData.read(new ByteArrayInputStream(data));
            throw new AssertionError("Ungültiger Import zugelassen");
        } catch (IOException expected) {
            // Die fehlerhafte Datei darf die Vorschau nicht erreichen.
        }
    }
}
