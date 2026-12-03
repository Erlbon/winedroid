package dev.winedroid.xmlkitchensink;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.ProgressBar;
import android.widget.RadioGroup;
import android.widget.SeekBar;
import android.widget.Spinner;
import android.widget.TextView;
import android.widget.Toast;
import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.widget.SwitchCompat;
import androidx.fragment.app.Fragment;

public class InputsFragment extends Fragment {
    private static final String[] PRIORITIES = new String[] { "Low", "Medium", "High", "Critical" };

    private int tapCount = 0;
    private int longPressCount = 0;
    private String dialogResult = "none";
    private String detailResult = "none";
    private String selectedPriority = PRIORITIES[1];
    private String selectedMode = "Alpha";

    private TextView summaryText;
    private EditText nameInput;
    private CheckBox featureCheckBox;
    private SwitchCompat syncSwitch;
    private SeekBar intensitySeekBar;

    private final ActivityResultLauncher<Intent> detailLauncher = registerForActivityResult(
        new ActivityResultContracts.StartActivityForResult(),
        result -> {
            if (result.getResultCode() == Activity.RESULT_OK && result.getData() != null) {
                String reply = result.getData().getStringExtra(DetailActivity.EXTRA_REPLY);
                if (reply != null && !reply.isEmpty()) {
                    detailResult = reply;
                    updateSummary();
                }
            }
        }
    );

    @Nullable
    @Override
    public View onCreateView(
        @NonNull LayoutInflater inflater,
        @Nullable ViewGroup container,
        @Nullable Bundle savedInstanceState
    ) {
        View root = inflater.inflate(R.layout.fragment_inputs, container, false);

        summaryText = root.findViewById(R.id.inputsSummaryText);
        nameInput = root.findViewById(R.id.nameInput);
        Button tapButton = root.findViewById(R.id.tapCounterButton);
        Button dialogButton = root.findViewById(R.id.showDialogButton);
        featureCheckBox = root.findViewById(R.id.featureCheckBox);
        syncSwitch = root.findViewById(R.id.syncSwitch);
        RadioGroup modeGroup = root.findViewById(R.id.modeRadioGroup);
        TextView sliderLabel = root.findViewById(R.id.sliderLabel);
        intensitySeekBar = root.findViewById(R.id.intensitySeekBar);
        ProgressBar intensityProgress = root.findViewById(R.id.intensityProgress);
        Spinner prioritySpinner = root.findViewById(R.id.prioritySpinner);
        Button openDetailButton = root.findViewById(R.id.openDetailButton);

        nameInput.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                updateSummary();
            }

            @Override
            public void afterTextChanged(Editable s) {}
        });

        tapButton.setOnClickListener(v -> {
            tapCount++;
            updateSummary();
        });

        tapButton.setOnLongClickListener(v -> {
            longPressCount++;
            Toast.makeText(requireContext(), "Long-press #" + longPressCount, Toast.LENGTH_SHORT).show();
            updateSummary();
            return true;
        });

        dialogButton.setOnClickListener(v -> new AlertDialog.Builder(requireContext())
            .setTitle("Confirm Action")
            .setMessage("Choose Approve or Cancel to update state.")
            .setPositiveButton("Approve", (d, w) -> {
                dialogResult = "Approved";
                updateSummary();
            })
            .setNegativeButton("Cancel", (d, w) -> {
                dialogResult = "Cancelled";
                updateSummary();
            })
            .show());

        featureCheckBox.setOnCheckedChangeListener((b, checked) -> updateSummary());
        syncSwitch.setOnCheckedChangeListener((b, checked) -> updateSummary());

        modeGroup.setOnCheckedChangeListener((group, checkedId) -> {
            if (checkedId == R.id.radioBeta) {
                selectedMode = "Beta";
            } else if (checkedId == R.id.radioGamma) {
                selectedMode = "Gamma";
            } else {
                selectedMode = "Alpha";
            }
            updateSummary();
        });

        intensitySeekBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser) {
                sliderLabel.setText("Intensity: " + progress + "%");
                intensityProgress.setProgress(progress);
                updateSummary();
            }

            @Override
            public void onStartTrackingTouch(SeekBar seekBar) {}

            @Override
            public void onStopTrackingTouch(SeekBar seekBar) {}
        });

        ArrayAdapter<String> spinnerAdapter = new ArrayAdapter<>(
            requireContext(),
            android.R.layout.simple_spinner_item,
            PRIORITIES
        );
        spinnerAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        prioritySpinner.setAdapter(spinnerAdapter);
        prioritySpinner.setSelection(1);
        prioritySpinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(AdapterView<?> parent, View view, int position, long id) {
                selectedPriority = PRIORITIES[position];
                updateSummary();
            }

            @Override
            public void onNothingSelected(AdapterView<?> parent) {}
        });

        openDetailButton.setOnClickListener(v -> {
            Intent intent = new Intent(requireContext(), DetailActivity.class);
            intent.putExtra(DetailActivity.EXTRA_SUMMARY, nameInput.getText().toString() + " (" + selectedMode + ")");
            detailLauncher.launch(intent);
        });

        updateSummary();
        return root;
    }

    private void updateSummary() {
        if (summaryText == null) {
            return;
        }
        String text = "Name: " + nameInput.getText().toString()
            + " | Taps: " + tapCount + " (Long: " + longPressCount + ")\n"
            + "Flag: " + featureCheckBox.isChecked()
            + " | Sync: " + syncSwitch.isChecked()
            + " | Mode: " + selectedMode
            + " | Intensity: " + intensitySeekBar.getProgress() + "%\n"
            + "Priority: " + selectedPriority
            + " | Dialog: " + dialogResult
            + " | Detail: " + detailResult;
        summaryText.setText(text);
    }
}
