package dev.winedroid.xmlkitchensink;

import android.app.Activity;
import android.app.Dialog;
import android.content.Intent;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.GestureDetector;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.LayoutInflater;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowManager;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.PopupWindow;
import android.widget.ProgressBar;
import android.widget.RadioGroup;
import android.widget.SeekBar;
import android.widget.Spinner;
import android.widget.TextView;
import android.widget.Toast;
import androidx.activity.OnBackPressedCallback;
import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.widget.SwitchCompat;
import androidx.fragment.app.Fragment;

public class InputsFragment extends Fragment {
    private static final String[] PRIORITIES = new String[] { "Low", "Medium", "High", "Critical" };
    private static final int REQUEST_DETAIL = 1001;

    private int tapCount = 0;
    private int longPressCount = 0;
    private String dialogResult = "none";
    private String detailResult = "none";
    private String popupStatus = "none";
    private String sheetStatus = "none";
    private int backTrapHits = 0;
    private boolean backTrapEnabled = false;
    private String lastGesture = "idle";
    private int hoverCount = 0;
    private int wheelTicks = 0;
    private int lastKeyCode = 0;
    private String selectedPriority = PRIORITIES[1];
    private String selectedMode = "Alpha";

    private TextView summaryText;
    private TextView gestureStatusText;
    private EditText nameInput;
    private EditText secondaryInput;
    private CheckBox featureCheckBox;
    private SwitchCompat syncSwitch;
    private SeekBar intensitySeekBar;
    private OnBackPressedCallback backTrapCallback;

    @Override
    @SuppressWarnings("deprecation")
    public void onActivityResult(int requestCode, int resultCode, @Nullable Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQUEST_DETAIL && resultCode == Activity.RESULT_OK && data != null) {
            String reply = data.getStringExtra(DetailActivity.EXTRA_REPLY);
            if (reply != null && !reply.isEmpty()) {
                detailResult = reply;
                updateSummary();
            }
        }
    }

    @Nullable
    @Override
    public View onCreateView(
        @NonNull LayoutInflater inflater,
        @Nullable ViewGroup container,
        @Nullable Bundle savedInstanceState
    ) {
        View root = inflater.inflate(R.layout.fragment_inputs, container, false);

        summaryText = root.findViewById(R.id.inputsSummaryText);
        gestureStatusText = root.findViewById(R.id.gestureStatusText);
        nameInput = root.findViewById(R.id.nameInput);
        secondaryInput = root.findViewById(R.id.secondaryInput);
        Button tapButton = root.findViewById(R.id.tapCounterButton);
        Button dialogButton = root.findViewById(R.id.showDialogButton);
        Button popupButton = root.findViewById(R.id.showPopupButton);
        Button sheetButton = root.findViewById(R.id.showSheetButton);
        Button pushSubScreenButton = root.findViewById(R.id.pushSubScreenButton);
        Button toggleBackTrapButton = root.findViewById(R.id.toggleBackTrapButton);
        TextView gesturePad = root.findViewById(R.id.gesturePad);
        featureCheckBox = root.findViewById(R.id.featureCheckBox);
        syncSwitch = root.findViewById(R.id.syncSwitch);
        RadioGroup modeGroup = root.findViewById(R.id.modeRadioGroup);
        TextView sliderLabel = root.findViewById(R.id.sliderLabel);
        intensitySeekBar = root.findViewById(R.id.intensitySeekBar);
        ProgressBar intensityProgress = root.findViewById(R.id.intensityProgress);
        Spinner prioritySpinner = root.findViewById(R.id.prioritySpinner);
        Button openDetailButton = root.findViewById(R.id.openDetailButton);

        TextWatcher watcher = new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                updateSummary();
            }

            @Override
            public void afterTextChanged(Editable s) {}
        };
        nameInput.addTextChangedListener(watcher);
        secondaryInput.addTextChangedListener(watcher);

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

        popupButton.setOnClickListener(v -> {
            LinearLayout content = new LinearLayout(requireContext());
            content.setOrientation(LinearLayout.VERTICAL);
            content.setPadding(24, 16, 24, 16);
            TextView title = new TextView(requireContext());
            title.setText("Anchored Dropdown Popup");
            Button action = new Button(requireContext());
            action.setText("Pick Popup Item");
            content.addView(title);
            content.addView(action);

            PopupWindow popup = new PopupWindow(
                content,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                true
            );
            popup.setOutsideTouchable(true);
            popup.setFocusable(true);
            popup.setOnDismissListener(() -> {
                if (!"Picked".equals(popupStatus)) {
                    popupStatus = "Dismissed";
                }
                updateSummary();
            });
            action.setOnClickListener(item -> {
                popupStatus = "Picked";
                popup.dismiss();
            });
            popupStatus = "Open";
            updateSummary();
            popup.showAsDropDown(popupButton, 0, 8);
        });

        sheetButton.setOnClickListener(v -> {
            Dialog sheet = new Dialog(requireContext());
            LinearLayout content = new LinearLayout(requireContext());
            content.setOrientation(LinearLayout.VERTICAL);
            content.setPadding(32, 24, 32, 24);
            TextView title = new TextView(requireContext());
            title.setText("Bottom Sheet Dialog");
            Button closeButton = new Button(requireContext());
            closeButton.setText("Close Sheet");
            content.addView(title);
            content.addView(closeButton);
            sheet.setContentView(content);
            sheet.setCancelable(true);
            sheet.setCanceledOnTouchOutside(true);
            sheet.setOnCancelListener(d -> {
                sheetStatus = "Cancelled";
                updateSummary();
            });
            Window window = sheet.getWindow();
            if (window != null) {
                window.setGravity(Gravity.BOTTOM);
                window.setLayout(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT
                );
                window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND);
                window.setDimAmount(0.5f);
            }
            closeButton.setOnClickListener(btn -> {
                sheetStatus = "Closed";
                sheet.dismiss();
                updateSummary();
            });
            sheetStatus = "Open";
            updateSummary();
            sheet.show();
        });

        pushSubScreenButton.setOnClickListener(v -> getParentFragmentManager()
            .beginTransaction()
            .replace(R.id.fragmentContainer, new SubScreenFragment(), "subscreen")
            .addToBackStack("subscreen")
            .commit());

        backTrapCallback = new OnBackPressedCallback(false) {
            @Override
            public void handleOnBackPressed() {
                backTrapHits++;
                updateSummary();
            }
        };
        requireActivity().getOnBackPressedDispatcher().addCallback(backTrapCallback);
        toggleBackTrapButton.setOnClickListener(v -> {
            backTrapEnabled = !backTrapEnabled;
            backTrapCallback.setEnabled(backTrapEnabled);
            toggleBackTrapButton.setText(backTrapEnabled ? "Back Trap: ON" : "Back Trap: OFF");
            updateSummary();
        });

        GestureDetector detector = new GestureDetector(
            requireContext(),
            new GestureDetector.SimpleOnGestureListener() {
                @Override
                public boolean onDown(@NonNull MotionEvent e) {
                    return true;
                }

                @Override
                public boolean onSingleTapUp(@NonNull MotionEvent e) {
                    lastGesture = "tap";
                    updateGestureStatus();
                    return true;
                }

                @Override
                public boolean onDoubleTap(@NonNull MotionEvent e) {
                    lastGesture = "double-tap";
                    updateGestureStatus();
                    return true;
                }

                @Override
                public void onLongPress(@NonNull MotionEvent e) {
                    lastGesture = "long-press";
                    updateGestureStatus();
                }

                @Override
                public boolean onScroll(
                    @Nullable MotionEvent e1,
                    @NonNull MotionEvent e2,
                    float distanceX,
                    float distanceY
                ) {
                    lastGesture = "scroll";
                    updateGestureStatus();
                    return true;
                }

                @Override
                public boolean onFling(
                    @Nullable MotionEvent e1,
                    @NonNull MotionEvent e2,
                    float velocityX,
                    float velocityY
                ) {
                    lastGesture = "fling";
                    updateGestureStatus();
                    return true;
                }
            }
        );
        gesturePad.setOnTouchListener((v, event) -> detector.onTouchEvent(event));
        gesturePad.setOnHoverListener((v, event) -> {
            hoverCount++;
            updateGestureStatus();
            return true;
        });
        gesturePad.setOnGenericMotionListener((v, event) -> {
            if (event.getActionMasked() == MotionEvent.ACTION_SCROLL) {
                wheelTicks++;
                updateGestureStatus();
                return true;
            }
            return false;
        });
        gesturePad.setOnKeyListener((v, keyCode, event) -> {
            if (event.getAction() == KeyEvent.ACTION_DOWN) {
                lastKeyCode = keyCode;
                updateGestureStatus();
                return true;
            }
            return false;
        });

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
            startActivityForResult(intent, REQUEST_DETAIL);
        });

        updateSummary();
        updateGestureStatus();
        return root;
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        if (backTrapCallback != null) {
            backTrapCallback.remove();
        }
    }

    private void updateGestureStatus() {
        if (gestureStatusText == null) {
            return;
        }
        gestureStatusText.setText(
            "Gesture: " + lastGesture
                + " | Hover: " + hoverCount
                + " | Wheel: " + wheelTicks
                + " | Key: " + lastKeyCode
        );
    }

    private void updateSummary() {
        if (summaryText == null) {
            return;
        }
        String text = "Name: " + nameInput.getText().toString()
            + " | Copy: " + secondaryInput.getText().toString()
            + " | Taps: " + tapCount + " (Long: " + longPressCount + ")\n"
            + "Flag: " + featureCheckBox.isChecked()
            + " | Sync: " + syncSwitch.isChecked()
            + " | Mode: " + selectedMode
            + " | Intensity: " + intensitySeekBar.getProgress() + "%\n"
            + "Priority: " + selectedPriority
            + " | Dialog: " + dialogResult
            + " | Detail: " + detailResult + "\n"
            + "Popup: " + popupStatus
            + " | Sheet: " + sheetStatus
            + " | BackTrap: " + backTrapHits;
        summaryText.setText(text);
    }
}
