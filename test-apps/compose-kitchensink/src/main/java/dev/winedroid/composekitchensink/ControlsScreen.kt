package dev.winedroid.composekitchensink

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
fun ControlsScreen() {
    var titleText by rememberSaveable { mutableStateOf("Compose") }
    var secondaryText by rememberSaveable { mutableStateOf("") }
    var counter by rememberSaveable { mutableIntStateOf(0) }
    var checked by rememberSaveable { mutableStateOf(false) }
    var switched by rememberSaveable { mutableStateOf(true) }
    var sliderValue by rememberSaveable { mutableFloatStateOf(0.45f) }
    var selectedTier by rememberSaveable { mutableStateOf("Balanced") }
    var expanded by rememberSaveable { mutableStateOf(false) }
    var showDialog by rememberSaveable { mutableStateOf(false) }
    var dialogChoice by rememberSaveable { mutableStateOf("none") }
    var showMenu by rememberSaveable { mutableStateOf(false) }
    var menuStatus by rememberSaveable { mutableStateOf("none") }
    var showSheet by rememberSaveable { mutableStateOf(false) }
    var sheetStatus by rememberSaveable { mutableStateOf("none") }
    var backTrapEnabled by rememberSaveable { mutableStateOf(false) }
    var backTrapHits by rememberSaveable { mutableIntStateOf(0) }
    var padState by rememberSaveable { mutableStateOf("idle") }
    var lastKeyCode by rememberSaveable { mutableIntStateOf(0) }

    BackHandler(enabled = backTrapEnabled) {
        backTrapHits++
    }

    val cardHeight by animateDpAsState(targetValue = if (expanded) 128.dp else 64.dp, label = "cardHeight")
    val cardColor by animateColorAsState(
        targetValue = if (expanded) Color(0xFFCCFBF1) else MaterialTheme.colorScheme.surfaceVariant,
        label = "cardColor"
    )

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text("Live Snapshot State", fontWeight = FontWeight.Bold)
                Text(
                    "Label=$titleText | Count=$counter | Check=$checked | Switch=$switched"
                )
                Text(
                    "Level=${(sliderValue * 100).roundToInt()}% | Tier=$selectedTier | Dialog=$dialogChoice"
                )
                Text(
                    "Menu=$menuStatus | Sheet=$sheetStatus | Back=$backTrapHits | Pad=$padState"
                )
            }
        }

        OutlinedTextField(
            value = titleText,
            onValueChange = { titleText = it },
            label = { Text("Reactive TextField") },
            singleLine = true,
            modifier = Modifier
                .fillMaxWidth()
                .onKeyEvent { event ->
                    if (event.type == KeyEventType.KeyDown) {
                        lastKeyCode = event.nativeKeyEvent.keyCode
                    }
                    false
                }
        )

        OutlinedTextField(
            value = secondaryText,
            onValueChange = { secondaryText = it },
            label = { Text("Secondary TextField (Key=$lastKeyCode)") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth()
        )

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(onClick = { counter++ }, modifier = Modifier.weight(1f)) {
                Text("Count +1")
            }
            FilledTonalButton(onClick = { counter = 0 }, modifier = Modifier.weight(1f)) {
                Text("Reset")
            }
            OutlinedButton(onClick = { showDialog = true }, modifier = Modifier.weight(1f)) {
                Text("Dialog")
            }
        }

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Box(modifier = Modifier.weight(1f)) {
                OutlinedButton(
                    onClick = { showMenu = true },
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Text("Menu")
                }
                DropdownMenu(
                    expanded = showMenu,
                    onDismissRequest = {
                        showMenu = false
                        if (menuStatus == "none" || menuStatus == "Open") {
                            menuStatus = "Dismissed"
                        }
                    }
                ) {
                    DropdownMenuItem(
                        text = { Text("Menu Option A") },
                        onClick = {
                            menuStatus = "OptionA"
                            showMenu = false
                        }
                    )
                    DropdownMenuItem(
                        text = { Text("Menu Option B") },
                        onClick = {
                            menuStatus = "OptionB"
                            showMenu = false
                        }
                    )
                }
            }
            OutlinedButton(
                onClick = {
                    sheetStatus = "Open"
                    showSheet = true
                },
                modifier = Modifier.weight(1f)
            ) {
                Text("Sheet")
            }
            FilledTonalButton(
                onClick = { backTrapEnabled = !backTrapEnabled },
                modifier = Modifier.weight(1f)
            ) {
                Text(if (backTrapEnabled) "Back: ON" else "Back: OFF")
            }
        }

        Surface(
            color = MaterialTheme.colorScheme.secondaryContainer,
            modifier = Modifier
                .fillMaxWidth()
                .combinedClickable(
                    onClick = { padState = "tap" },
                    onDoubleClick = { padState = "double" },
                    onLongClick = { padState = "long" }
                )
        ) {
            Text(
                text = "Combined Pad ($padState)",
                modifier = Modifier.padding(12.dp),
                fontWeight = FontWeight.Medium
            )
        }

        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(checked = checked, onCheckedChange = { checked = it })
                Text("Feature Flag")
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Switch(checked = switched, onCheckedChange = { switched = it })
                Spacer(Modifier.padding(horizontal = 4.dp))
                Text("Live Sync")
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text("Progress: ${(sliderValue * 100).roundToInt()}%")
            Slider(value = sliderValue, onValueChange = { sliderValue = it })
            LinearProgressIndicator(
                progress = { sliderValue },
                modifier = Modifier.fillMaxWidth()
            )
        }

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("Eco", "Balanced", "Turbo").forEach { tier ->
                FilterChip(
                    selected = selectedTier == tier,
                    onClick = { selectedTier = tier },
                    label = { Text(tier) }
                )
            }
        }

        Card(
            onClick = { expanded = !expanded },
            colors = CardDefaults.cardColors(containerColor = cardColor),
            modifier = Modifier
                .fillMaxWidth()
                .height(cardHeight)
        ) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    text = if (expanded) "Animated Card (Expanded - tap to collapse)" else "Animated Card (Tap to expand)",
                    fontWeight = FontWeight.SemiBold,
                    color = Color(0xFF0F172A)
                )
                if (expanded) {
                    Text(
                        text = "Exercises animateDpAsState and animateColorAsState inside Compose layout.",
                        color = Color(0xFF334155)
                    )
                }
            }
        }
    }

    if (showDialog) {
        AlertDialog(
            onDismissRequest = { showDialog = false },
            title = { Text("Compose Dialog") },
            text = { Text("Confirm or cancel to update reactive state.") },
            confirmButton = {
                TextButton(onClick = {
                    dialogChoice = "Accepted"
                    showDialog = false
                }) {
                    Text("Accept")
                }
            },
            dismissButton = {
                TextButton(onClick = {
                    dialogChoice = "Dismissed"
                    showDialog = false
                }) {
                    Text("Cancel")
                }
            }
        )
    }

    if (showSheet) {
        ModalBottomSheet(
            onDismissRequest = {
                showSheet = false
                sheetStatus = "Dismissed"
            }
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text("Compose Bottom Sheet", fontWeight = FontWeight.Bold)
                Text("Tap outside or press Back to dismiss this sheet.")
                Button(onClick = {
                    sheetStatus = "Closed"
                    showSheet = false
                }) {
                    Text("Close Sheet")
                }
            }
        }
    }
}
