package dev.winedroid.composekitchensink

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import java.io.BufferedReader
import java.io.File
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.ServerSocket
import java.net.URL
import java.nio.charset.StandardCharsets
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

private const val PREFS_NAME = "compose_kitchensink_prefs"
private const val KEY_SAVED = "saved_count"
private const val STATE_FILE = "compose_state.json"

@Composable
fun AsyncScreen() {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val prefs = remember { context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE) }

    var computeStatus by remember { mutableStateOf("Coroutines: idle") }
    var savedCount by remember { mutableIntStateOf(prefs.getInt(KEY_SAVED, 0)) }
    var fileStatus by remember { mutableStateOf(readStateFile(context)) }
    var urlInput by remember { mutableStateOf("https://httpbin.org/get") }
    var networkStatus by remember { mutableStateOf("Network: idle") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Kotlin Coroutines (Parallel Dispatchers.Default)", fontWeight = FontWeight.Bold)
                Text(computeStatus)
                Button(onClick = {
                    computeStatus = "Running 4 parallel workers..."
                    scope.launch {
                        val startNs = System.nanoTime()
                        val total = withContext(Dispatchers.Default) {
                            coroutineScope {
                                (1..4).map { worker ->
                                    async {
                                        var acc = 0L
                                        for (i in 1..25000) {
                                            acc += (i.toLong() * worker) % 97L
                                        }
                                        acc
                                    }
                                }.awaitAll().sum()
                            }
                        }
                        val ms = (System.nanoTime() - startNs) / 1_000_000L
                        computeStatus = "Done in ${ms}ms | checksum=$total"
                    }
                }) {
                    Text("Run Parallel Coroutines")
                }
            }
        }

        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Persistence (SharedPreferences + JSON File)", fontWeight = FontWeight.Bold)
                Text("Saved count = $savedCount")
                Text(fileStatus)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = {
                        savedCount++
                        prefs.edit().putInt(KEY_SAVED, savedCount).apply()
                        val json = JSONObject().put("count", savedCount).put("source", "compose").toString()
                        File(context.filesDir, STATE_FILE).writeText(json, StandardCharsets.UTF_8)
                        fileStatus = readStateFile(context)
                    }) {
                        Text("Save +1")
                    }
                    OutlinedButton(onClick = {
                        savedCount = 0
                        prefs.edit().clear().apply()
                        File(context.filesDir, STATE_FILE).delete()
                        fileStatus = readStateFile(context)
                    }) {
                        Text("Clear")
                    }
                }
            }
        }

        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Networking (Dispatchers.IO + HttpURLConnection)", fontWeight = FontWeight.Bold)
                OutlinedTextField(
                    value = urlInput,
                    onValueChange = { urlInput = it },
                    label = { Text("Endpoint URL") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(
                        onClick = {
                            networkStatus = "Running loopback HTTP probe..."
                            scope.launch {
                                networkStatus = withContext(Dispatchers.IO) {
                                    runCatching { runLoopbackRequest() }
                                        .getOrElse { "Error: ${it.javaClass.simpleName}: ${it.message}" }
                                }
                            }
                        },
                        modifier = Modifier.weight(1f)
                    ) {
                        Text("Loopback Test")
                    }
                    OutlinedButton(
                        onClick = {
                            val target = urlInput.trim()
                            networkStatus = "Fetching $target..."
                            scope.launch {
                                networkStatus = withContext(Dispatchers.IO) {
                                    runCatching { fetchHttp(target) }
                                        .getOrElse { "Error: ${it.javaClass.simpleName}: ${it.message}" }
                                }
                            }
                        },
                        modifier = Modifier.weight(1f)
                    ) {
                        Text("Fetch URL")
                    }
                }
                Text(networkStatus)
            }
        }
    }
}

private fun readStateFile(context: Context): String {
    val file = File(context.filesDir, STATE_FILE)
    if (!file.exists()) {
        return "JSON file: not written"
    }
    return "JSON file: ${file.readText(StandardCharsets.UTF_8)}"
}

private fun runLoopbackRequest(): String {
    ServerSocket(0, 2, InetAddress.getByName("127.0.0.1")).use { server ->
        server.soTimeout = 5000
        val port = server.localPort
        val worker = Thread {
            runCatching {
                server.accept().use { client ->
                    client.soTimeout = 3000
                    val reader = BufferedReader(InputStreamReader(client.getInputStream(), StandardCharsets.UTF_8))
                    while (true) {
                        val line = reader.readLine()
                        if (line.isNullOrEmpty()) break
                    }
                    val body = "{\"status\":\"ok\",\"client\":\"compose\",\"port\":$port}"
                    val bytes = body.toByteArray(StandardCharsets.UTF_8)
                    val header = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n" +
                        "Content-Length: ${bytes.size}\r\nConnection: close\r\n\r\n"
                    val out = client.getOutputStream()
                    out.write(header.toByteArray(StandardCharsets.UTF_8))
                    out.write(bytes)
                    out.flush()
                }
            }
        }
        worker.start()
        val result = fetchHttp("http://127.0.0.1:$port/compose")
        worker.join(2000)
        return "Loopback: $result"
    }
}

private fun fetchHttp(targetUrl: String): String {
    val conn = URL(targetUrl).openConnection() as HttpURLConnection
    conn.requestMethod = "GET"
    conn.connectTimeout = 5000
    conn.readTimeout = 5000
    return try {
        val code = conn.responseCode
        val stream = if (code >= 400) conn.errorStream else conn.inputStream
        val body = stream?.bufferedReader(StandardCharsets.UTF_8)?.use { it.readText() } ?: ""
        if (body.trim().startsWith("{")) {
            val json = JSONObject(body)
            if (json.has("status")) {
                return "HTTP $code status=${json.getString("status")} client=${json.optString("client", "remote")}"
            }
        }
        val preview = body.replace("\n", " ").take(120)
        "HTTP $code (${body.length} B): $preview"
    } finally {
        conn.disconnect()
    }
}
