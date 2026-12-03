package dev.winedroid.xmlkitchensink;

import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.core.content.ContextCompat;
import androidx.fragment.app.Fragment;

public class LayoutsFragment extends Fragment {
    private int visibilityStep = 0;
    private int dynamicCounter = 0;

    @Nullable
    @Override
    public View onCreateView(
        @NonNull LayoutInflater inflater,
        @Nullable ViewGroup container,
        @Nullable Bundle savedInstanceState
    ) {
        View root = inflater.inflate(R.layout.fragment_layouts, container, false);

        TextView visibilityTarget = root.findViewById(R.id.visibilityTarget);
        TextView visibilityStatus = root.findViewById(R.id.visibilityStatus);
        Button cycleButton = root.findViewById(R.id.cycleVisibilityButton);
        Button addChildButton = root.findViewById(R.id.addChildButton);
        Button removeChildButton = root.findViewById(R.id.removeChildButton);
        LinearLayout dynamicContainer = root.findViewById(R.id.dynamicContainer);

        cycleButton.setOnClickListener(v -> {
            visibilityStep = (visibilityStep + 1) % 3;
            if (visibilityStep == 0) {
                visibilityTarget.setVisibility(View.VISIBLE);
                visibilityTarget.setText("Visibility: VISIBLE");
                visibilityStatus.setText("State: VISIBLE");
            } else if (visibilityStep == 1) {
                visibilityTarget.setVisibility(View.INVISIBLE);
                visibilityStatus.setText("State: INVISIBLE");
            } else {
                visibilityTarget.setVisibility(View.GONE);
                visibilityStatus.setText("State: GONE");
            }
        });

        addChildButton.setOnClickListener(v -> {
            dynamicCounter++;
            TextView child = new TextView(requireContext());
            child.setText("Dynamic Row #" + dynamicCounter);
            child.setTextColor(ContextCompat.getColor(requireContext(), R.color.text_primary));
            child.setBackgroundColor(ContextCompat.getColor(requireContext(), R.color.tile_blue));
            int pad = (int) (8 * getResources().getDisplayMetrics().density);
            child.setPadding(pad, pad, pad, pad);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            );
            lp.topMargin = pad / 2;
            child.setLayoutParams(lp);
            dynamicContainer.addView(child);
        });

        removeChildButton.setOnClickListener(v -> {
            int count = dynamicContainer.getChildCount();
            if (count > 0) {
                dynamicContainer.removeViewAt(count - 1);
            }
        });

        return root;
    }
}
