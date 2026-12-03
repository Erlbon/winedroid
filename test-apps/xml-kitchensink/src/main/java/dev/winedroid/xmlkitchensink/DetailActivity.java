package dev.winedroid.xmlkitchensink;

import android.content.Intent;
import android.os.Bundle;
import android.view.MenuItem;
import android.widget.Button;
import android.widget.EditText;
import android.widget.TextView;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;

public class DetailActivity extends AppCompatActivity {
    public static final String EXTRA_SUMMARY = "extra_summary";
    public static final String EXTRA_REPLY = "extra_reply";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_detail);

        Toolbar toolbar = findViewById(R.id.detailToolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setTitle(R.string.detail_title);
            getSupportActionBar().setDisplayHomeAsUpEnabled(true);
        }

        String incoming = getIntent().getStringExtra(EXTRA_SUMMARY);
        if (incoming == null) {
            incoming = "(no payload)";
        }

        TextView incomingText = findViewById(R.id.detailIncomingText);
        incomingText.setText("Received: " + incoming);

        EditText replyInput = findViewById(R.id.detailReplyInput);
        Button confirmButton = findViewById(R.id.detailConfirmButton);
        confirmButton.setOnClickListener(v -> {
            Intent data = new Intent();
            data.putExtra(EXTRA_REPLY, replyInput.getText().toString());
            setResult(RESULT_OK, data);
            finish();
        });
    }

    @Override
    public boolean onOptionsItemSelected(@NonNull MenuItem item) {
        if (item.getItemId() == android.R.id.home) {
            finish();
            return true;
        }
        return super.onOptionsItemSelected(item);
    }
}
