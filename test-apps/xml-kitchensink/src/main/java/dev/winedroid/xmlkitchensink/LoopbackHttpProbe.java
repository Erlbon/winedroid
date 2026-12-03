package dev.winedroid.xmlkitchensink;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import org.json.JSONObject;

public final class LoopbackHttpProbe {
    private LoopbackHttpProbe() {}

    public static String runLoopbackProbe() throws Exception {
        try (ServerSocket server = new ServerSocket(0, 2, InetAddress.getByName("127.0.0.1"))) {
            server.setSoTimeout(5000);
            int port = server.getLocalPort();
            Thread responder = new Thread(() -> {
                try (Socket client = server.accept()) {
                    client.setSoTimeout(3000);
                    BufferedReader reader = new BufferedReader(
                        new InputStreamReader(client.getInputStream(), StandardCharsets.UTF_8)
                    );
                    String line;
                    while ((line = reader.readLine()) != null && !line.isEmpty()) {
                    }
                    String payload = "{\"status\":\"ok\",\"engine\":\"loopback\",\"port\":" + port + "}";
                    byte[] bodyBytes = payload.getBytes(StandardCharsets.UTF_8);
                    String header = "HTTP/1.1 200 OK\r\n"
                        + "Content-Type: application/json\r\n"
                        + "Content-Length: " + bodyBytes.length + "\r\n"
                        + "Connection: close\r\n\r\n";
                    OutputStream out = client.getOutputStream();
                    out.write(header.getBytes(StandardCharsets.UTF_8));
                    out.write(bodyBytes);
                    out.flush();
                } catch (IOException ignored) {
                }
            });
            responder.start();

            String response = fetchUrl("http://127.0.0.1:" + port + "/ping");
            responder.join(2000);
            return response;
        }
    }

    public static String fetchUrl(String urlText) throws Exception {
        HttpURLConnection connection = (HttpURLConnection) new URL(urlText).openConnection();
        connection.setRequestMethod("GET");
        connection.setConnectTimeout(5000);
        connection.setReadTimeout(5000);
        try {
            int code = connection.getResponseCode();
            InputStream stream = code >= 400 ? connection.getErrorStream() : connection.getInputStream();
            String body = readStream(stream);
            String preview = body.length() > 140 ? body.substring(0, 140) + "..." : body;
            if (body.trim().startsWith("{")) {
                JSONObject json = new JSONObject(body);
                if (json.has("status")) {
                    return "HTTP " + code + " JSON status=" + json.getString("status")
                        + " engine=" + json.optString("engine", "remote");
                }
            }
            return "HTTP " + code + " (" + body.length() + " bytes): " + preview.replace("\n", " ");
        } finally {
            connection.disconnect();
        }
    }

    private static String readStream(InputStream stream) throws IOException {
        if (stream == null) {
            return "";
        }
        StringBuilder sb = new StringBuilder();
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(stream, StandardCharsets.UTF_8))) {
            String line;
            while ((line = reader.readLine()) != null) {
                if (sb.length() > 0) {
                    sb.append('\n');
                }
                sb.append(line);
            }
        }
        return sb.toString();
    }
}
