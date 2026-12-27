package at.mat.farmerjoe;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;

/** Dieselbe Grenze für Import und Export. Dateigrößen von Dokumentanbietern sind optional. */
final class SaveData {
    static final int LIMIT = 1024 * 1024;

    static byte[] encode(String json) throws IOException {
        byte[] content = json.getBytes(StandardCharsets.UTF_8);
        if (content.length > LIMIT) throw new IOException("Spielstand größer als 1 MiB");
        return content;
    }

    static String read(InputStream input) throws IOException {
        ByteArrayOutputStream data = new ByteArrayOutputStream();
        byte[] chunk = new byte[8192];
        int count;
        while ((count = input.read(chunk)) != -1) {
            if (data.size() + count > LIMIT) throw new IOException("Datei größer als 1 MiB");
            data.write(chunk, 0, count);
        }
        return StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(data.toByteArray())).toString();
    }
}
