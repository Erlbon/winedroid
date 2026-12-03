package dev.winedroid.composekitchensink

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

private data class FeedEntry(
    val id: Int,
    val title: String,
    val category: String,
    val summary: String,
    val favorite: Boolean
)

@Composable
fun FeedScreen() {
    val categories = listOf("All", "UI", "JIT", "IO", "GFX")
    val entries = remember {
        mutableStateListOf<FeedEntry>().apply {
            val cats = listOf("UI", "JIT", "IO", "GFX")
            for (i in 1..40) {
                val cat = cats[(i - 1) % cats.size]
                add(
                    FeedEntry(
                        id = i,
                        title = "Compose Card #$i",
                        category = cat,
                        summary = "LazyColumn item $i in category $cat",
                        favorite = i % 5 == 0
                    )
                )
            }
        }
    }

    var nextId by rememberSaveable { mutableIntStateOf(41) }
    var query by rememberSaveable { mutableStateOf("") }
    var selectedCategory by rememberSaveable { mutableStateOf("All") }
    var inspected by remember { mutableStateOf<FeedEntry?>(null) }

    val filtered = entries.filter { entry ->
        (selectedCategory == "All" || entry.category == selectedCategory) &&
            (query.isBlank() || entry.title.contains(query, ignoreCase = true) || entry.category.contains(query, ignoreCase = true))
    }

    Box(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                label = { Text("Search cards") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth()
            )

            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                categories.forEach { cat ->
                    FilterChip(
                        selected = selectedCategory == cat,
                        onClick = { selectedCategory = cat },
                        label = { Text(cat) }
                    )
                }
            }

            Text(
                text = "Visible: ${filtered.size} / ${entries.size} | Favorites: ${entries.count { it.favorite }}",
                fontWeight = FontWeight.Medium
            )

            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 76.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                items(filtered, key = { it.id }) { item ->
                    Card(
                        onClick = { inspected = item },
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(12.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(item.title, fontWeight = FontWeight.Bold)
                                Text(item.summary)
                            }
                            TextButton(onClick = {
                                val idx = entries.indexOfFirst { it.id == item.id }
                                if (idx >= 0) {
                                    entries[idx] = entries[idx].copy(favorite = !entries[idx].favorite)
                                }
                            }) {
                                Text(if (item.favorite) "Starred" else "Star")
                            }
                        }
                    }
                }
            }
        }

        FloatingActionButton(
            onClick = {
                entries.add(
                    0,
                    FeedEntry(
                        id = nextId,
                        title = "Compose Card #$nextId",
                        category = "UI",
                        summary = "Newly inserted dynamic LazyColumn card #$nextId",
                        favorite = false
                    )
                )
                nextId++
            },
            modifier = Modifier
                .align(Alignment.BottomEnd)
                .padding(16.dp)
        ) {
            Text("+Add")
        }
    }

    inspected?.let { item ->
        AlertDialog(
            onDismissRequest = { inspected = null },
            title = { Text(item.title) },
            text = { Text("${item.summary}\nFavorite: ${item.favorite}") },
            confirmButton = {
                TextButton(onClick = { inspected = null }) {
                    Text("Close")
                }
            }
        )
    }
}
