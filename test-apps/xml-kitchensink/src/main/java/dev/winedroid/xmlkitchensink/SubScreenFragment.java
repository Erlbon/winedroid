package dev.winedroid.xmlkitchensink;

import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;

public class SubScreenFragment extends Fragment {
    @Nullable
    @Override
    public View onCreateView(
        @NonNull LayoutInflater inflater,
        @Nullable ViewGroup container,
        @Nullable Bundle savedInstanceState
    ) {
        View root = inflater.inflate(R.layout.fragment_subscreen, container, false);
        Button popButton = root.findViewById(R.id.popSubScreenButton);
        popButton.setOnClickListener(v -> getParentFragmentManager().popBackStack());
        return root;
    }
}
