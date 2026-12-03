package dev.winedroid.xmlkitchensink;

import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.TextView;
import androidx.annotation.NonNull;
import androidx.recyclerview.widget.RecyclerView;
import java.util.ArrayList;
import java.util.List;

public class TaskAdapter extends RecyclerView.Adapter<TaskAdapter.Holder> {
    public static class TaskItem {
        public final int id;
        public final String title;
        public final String category;
        public boolean done;

        public TaskItem(int id, String title, String category, boolean done) {
            this.id = id;
            this.title = title;
            this.category = category;
            this.done = done;
        }
    }

    public interface OnItemAction {
        void onAction(TaskItem item);
    }

    private final List<TaskItem> items = new ArrayList<>();
    private final OnItemAction onToggle;
    private final OnItemAction onDelete;

    public TaskAdapter(OnItemAction onToggle, OnItemAction onDelete) {
        this.onToggle = onToggle;
        this.onDelete = onDelete;
    }

    public void submit(List<TaskItem> newItems) {
        items.clear();
        items.addAll(newItems);
        notifyDataSetChanged();
    }

    @NonNull
    @Override
    public Holder onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
        View view = LayoutInflater.from(parent.getContext()).inflate(R.layout.item_task_row, parent, false);
        return new Holder(view);
    }

    @Override
    public void onBindViewHolder(@NonNull Holder holder, int position) {
        TaskItem item = items.get(position);
        holder.title.setText(item.title);
        holder.subtitle.setText(item.done ? "Status: DONE (tap row to toggle)" : "Status: OPEN (tap row to toggle)");
        holder.badge.setText(item.category);
        holder.itemView.setOnClickListener(v -> onToggle.onAction(item));
        holder.deleteButton.setOnClickListener(v -> onDelete.onAction(item));
    }

    @Override
    public int getItemCount() {
        return items.size();
    }

    static class Holder extends RecyclerView.ViewHolder {
        final TextView title;
        final TextView subtitle;
        final TextView badge;
        final Button deleteButton;

        Holder(@NonNull View itemView) {
            super(itemView);
            title = itemView.findViewById(R.id.rowTitle);
            subtitle = itemView.findViewById(R.id.rowSubtitle);
            badge = itemView.findViewById(R.id.rowBadge);
            deleteButton = itemView.findViewById(R.id.rowDeleteButton);
        }
    }
}
