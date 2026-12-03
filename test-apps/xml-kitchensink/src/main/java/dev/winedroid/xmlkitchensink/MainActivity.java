package dev.winedroid.xmlkitchensink;

import android.content.SharedPreferences;
import android.os.Bundle;
import android.view.Menu;
import android.view.MenuItem;
import android.widget.Button;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;
import androidx.fragment.app.Fragment;
import java.io.File;

public class MainActivity extends AppCompatActivity {
    public static final String PREFS_NAME = "xml_kitchensink_prefs";
    public static final String FILE_NAME = "kitchensink_note.txt";
    private static final String STATE_TAB = "selected_tab";

    private int selectedTab = 0;
    private Button[] tabButtons;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setTitle(R.string.app_name);
        }

        tabButtons = new Button[] {
            findViewById(R.id.tabLayouts),
            findViewById(R.id.tabInputs),
            findViewById(R.id.tabList),
            findViewById(R.id.tabSystem)
        };

        for (int i = 0; i < tabButtons.length; i++) {
            final int index = i;
            tabButtons[i].setOnClickListener(v -> selectTab(index));
        }

        if (savedInstanceState != null) {
            selectedTab = savedInstanceState.getInt(STATE_TAB, 0);
            updateTabStyles();
        } else {
            selectTab(0);
        }
    }

    @Override
    protected void onSaveInstanceState(@NonNull Bundle outState) {
        super.onSaveInstanceState(outState);
        outState.putInt(STATE_TAB, selectedTab);
    }

    private void selectTab(int index) {
        selectedTab = index;
        Fragment fragment;
        switch (index) {
            case 1:
                fragment = new InputsFragment();
                break;
            case 2:
                fragment = new ListFragment();
                break;
            case 3:
                fragment = new SystemFragment();
                break;
            default:
                fragment = new LayoutsFragment();
                break;
        }
        getSupportFragmentManager()
            .beginTransaction()
            .replace(R.id.fragmentContainer, fragment)
            .commit();
        updateTabStyles();
    }

    private void updateTabStyles() {
        for (int i = 0; i < tabButtons.length; i++) {
            boolean active = i == selectedTab;
            tabButtons[i].setEnabled(!active);
        }
    }

    @Override
    public boolean onCreateOptionsMenu(Menu menu) {
        getMenuInflater().inflate(R.menu.main_menu, menu);
        return true;
    }

    @Override
    public boolean onOptionsItemSelected(@NonNull MenuItem item) {
        int id = item.getItemId();
        if (id == R.id.action_about) {
            new AlertDialog.Builder(this)
                .setTitle(R.string.app_name)
                .setMessage(R.string.about_message)
                .setPositiveButton("OK", null)
                .show();
            return true;
        }
        if (id == R.id.action_reset) {
            SharedPreferences prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
            prefs.edit().clear().apply();
            try (NotesDbHelper db = new NotesDbHelper(this)) {
                db.clearAll();
            }
            File f = new File(getFilesDir(), FILE_NAME);
            if (f.exists()) {
                f.delete();
            }
            if (selectedTab == 3) {
                selectTab(3);
            }
            return true;
        }
        return super.onOptionsItemSelected(item);
    }
}
