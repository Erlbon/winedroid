package dev.winedroid.xmlkitchensink;

import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.TextView;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;
import androidx.recyclerview.widget.LinearLayoutManager;
import androidx.recyclerview.widget.RecyclerView;
import java.util.ArrayList;
import java.util.List;

public class ListFragment extends Fragment {
    private final List<TaskAdapter.TaskItem> allItems = new ArrayList<>();
    private boolean openOnly = false;
    private int nextId = 1;
    private String lastSelected = "none";

    private TextView statusText;
    private Button filterButton;
    private TaskAdapter adapter;

    @Nullable
    @Override
    public View onCreateView(
        @NonNull LayoutInflater inflater,
        @Nullable ViewGroup container,
        @Nullable Bundle savedInstanceState
    ) {
        View root = inflater.inflate(R.layout.fragment_list, container, false);

        if (allItems.isEmpty()) {
            String[] categories = new String[] { "Layout", "Input", "Storage", "Network", "Render" };
            for (int i = 0; i < 24; i++) {
                allItems.add(new TaskAdapter.TaskItem(
                    nextId,
                    "Task #" + nextId,
                    categories[i % categories.length],
                    i % 4 == 0
                ));
                nextId++;
            }
        }

        statusText = root.findViewById(R.id.listStatusText);
        filterButton = root.findViewById(R.id.filterOpenButton);
        Button addButton = root.findViewById(R.id.addItemButton);
        RecyclerView recyclerView = root.findViewById(R.id.tasksRecyclerView);

        adapter = new TaskAdapter(
            item -> {
                item.done = !item.done;
                lastSelected = item.title + (item.done ? " (DONE)" : " (OPEN)");
                refreshList();
            },
            item -> {
                allItems.remove(item);
                lastSelected = "Deleted " + item.title;
                refreshList();
            }
        );

        recyclerView.setLayoutManager(new LinearLayoutManager(requireContext()));
        recyclerView.setAdapter(adapter);

        filterButton.setOnClickListener(v -> {
            openOnly = !openOnly;
            filterButton.setText(openOnly ? "Open Only" : "All");
            refreshList();
        });

        addButton.setOnClickListener(v -> {
            TaskAdapter.TaskItem created = new TaskAdapter.TaskItem(
                nextId,
                "Task #" + nextId,
                "Custom",
                false
            );
            nextId++;
            allItems.add(0, created);
            lastSelected = "Added " + created.title;
            refreshList();
            recyclerView.scrollToPosition(0);
        });

        refreshList();
        return root;
    }

    private void refreshList() {
        List<TaskAdapter.TaskItem> visible = new ArrayList<>();
        for (TaskAdapter.TaskItem item : allItems) {
            if (!openOnly || !item.done) {
                visible.add(item);
            }
        }
        adapter.submit(visible);
        statusText.setText("Showing " + visible.size() + "/" + allItems.size() + " | " + lastSelected);
    }
}
