package dev.winedroid.xmlkitchensink;

import android.content.Context;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.TextView;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class SystemFragment extends Fragment {
    private static final String KEY_COUNTER = "saved_counter";

    private final ExecutorService executor = Executors.newSingleThreadExecutor();
    private final Handler mainHandler = new Handler(Looper.getMainLooper());

    private TextView prefsStatusText;
    private TextView sqliteStatusText;
    private TextView fileStatusText;
    private TextView networkStatusText;
    private NotesDbHelper dbHelper;
    private int fileWriteCount = 0;

    @Nullable
    @Override
    public View onCreateView(
        @NonNull LayoutInflater inflater,
        @Nullable ViewGroup container,
        @Nullable Bundle savedInstanceState
    ) {
        View root = inflater.inflate(R.layout.fragment_system, container, false);
        dbHelper = new NotesDbHelper(requireContext());

        prefsStatusText = root.findViewById(R.id.prefsStatusText);
        sqliteStatusText = root.findViewById(R.id.sqliteStatusText);
        fileStatusText = root.findViewById(R.id.fileStatusText);
        networkStatusText = root.findViewById(R.id.networkStatusText);

        Button prefsInc = root.findViewById(R.id.prefsIncrementButton);
        Button prefsClear = root.findViewById(R.id.prefsClearButton);
        Button sqliteInsert = root.findViewById(R.id.sqliteInsertButton);
        Button sqliteClear = root.findViewById(R.id.sqliteClearButton);
        Button fileWrite = root.findViewById(R.id.fileWriteButton);
        Button fileRead = root.findViewById(R.id.fileReadButton);
        EditText urlInput = root.findViewById(R.id.urlInput);
        Button loopbackButton = root.findViewById(R.id.loopbackHttpButton);
        Button fetchUrlButton = root.findViewById(R.id.fetchUrlButton);

        SharedPreferences prefs = requireContext().getSharedPreferences(
            MainActivity.PREFS_NAME,
            Context.MODE_PRIVATE
        );

        prefsInc.setOnClickListener(v -> {
            int next = prefs.getInt(KEY_COUNTER, 0) + 1;
            prefs.edit().putInt(KEY_COUNTER, next).apply();
            refreshPrefs(prefs);
        });

        prefsClear.setOnClickListener(v -> {
            prefs.edit().remove(KEY_COUNTER).apply();
            refreshPrefs(prefs);
        });

        sqliteInsert.setOnClickListener(v -> {
            int nextNum = dbHelper.countRows() + 1;
            dbHelper.insertNote("SQLite Note " + nextNum);
            refreshSqlite();
        });

        sqliteClear.setOnClickListener(v -> {
            dbHelper.clearAll();
            refreshSqlite();
        });

        fileWrite.setOnClickListener(v -> {
            fileWriteCount++;
            String content = "Winedroid file payload #" + fileWriteCount;
            File outFile = new File(requireContext().getFilesDir(), MainActivity.FILE_NAME);
            try (FileOutputStream fos = new FileOutputStream(outFile)) {
                fos.write(content.getBytes(StandardCharsets.UTF_8));
                fileStatusText.setText("Wrote " + content.length() + " bytes: " + content);
            } catch (IOException e) {
                fileStatusText.setText("Write error: " + e.getMessage());
            }
        });

        fileRead.setOnClickListener(v -> refreshFile());

        loopbackButton.setOnClickListener(v -> {
            networkStatusText.setText("Network: running loopback probe...");
            executor.execute(() -> {
                String result;
                try {
                    result = LoopbackHttpProbe.runLoopbackProbe();
                } catch (Exception e) {
                    result = "Error: " + e.getClass().getSimpleName() + ": " + e.getMessage();
                }
                final String finalResult = result;
                mainHandler.post(() -> {
                    if (isAdded()) {
                        networkStatusText.setText("Loopback: " + finalResult);
                    }
                });
            });
        });

        fetchUrlButton.setOnClickListener(v -> {
            String targetUrl = urlInput.getText().toString().trim();
            networkStatusText.setText("Network: fetching " + targetUrl + "...");
            executor.execute(() -> {
                String result;
                try {
                    result = LoopbackHttpProbe.fetchUrl(targetUrl);
                } catch (Exception e) {
                    result = "Error: " + e.getClass().getSimpleName() + ": " + e.getMessage();
                }
                final String finalResult = result;
                mainHandler.post(() -> {
                    if (isAdded()) {
                        networkStatusText.setText("Fetch: " + finalResult);
                    }
                });
            });
        });

        refreshPrefs(prefs);
        refreshSqlite();
        refreshFile();
        return root;
    }

    private void refreshPrefs(SharedPreferences prefs) {
        int val = prefs.getInt(KEY_COUNTER, 0);
        prefsStatusText.setText("Persisted counter = " + val);
    }

    private void refreshSqlite() {
        int count = dbHelper.countRows();
        List<String> latest = dbHelper.listLatest(3);
        String preview = latest.isEmpty() ? "(empty)" : String.join(" | ", latest);
        sqliteStatusText.setText("Rows: " + count + " | Latest: " + preview);
    }

    private void refreshFile() {
        File file = new File(requireContext().getFilesDir(), MainActivity.FILE_NAME);
        if (!file.exists()) {
            fileStatusText.setText("File: not written yet");
            return;
        }
        try (FileInputStream fis = new FileInputStream(file)) {
            byte[] data = new byte[(int) file.length()];
            int read = fis.read(data);
            String text = read > 0 ? new String(data, 0, read, StandardCharsets.UTF_8) : "";
            fileStatusText.setText("Read (" + file.length() + " B): " + text);
        } catch (IOException e) {
            fileStatusText.setText("Read error: " + e.getMessage());
        }
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        if (dbHelper != null) {
            dbHelper.close();
            dbHelper = null;
        }
    }

    @Override
    public void onDestroy() {
        super.onDestroy();
        executor.shutdownNow();
    }
}
