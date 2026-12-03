package dev.winedroid.composekitchensink

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            ComposeKitchenSinkRoot()
        }
    }
}

private val LightPalette = lightColorScheme(
    primary = Color(0xFF0F766E),
    onPrimary = Color.White,
    secondary = Color(0xFF1D4ED8),
    background = Color(0xFFF8FAFC),
    surface = Color.White
)

private val DarkPalette = darkColorScheme(
    primary = Color(0xFF2DD4BF),
    onPrimary = Color(0xFF042F2E),
    secondary = Color(0xFF60A5FA),
    background = Color(0xFF0F172A),
    surface = Color(0xFF1E293B)
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ComposeKitchenSinkRoot() {
    var darkTheme by rememberSaveable { mutableStateOf(false) }
    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    var showAbout by rememberSaveable { mutableStateOf(false) }

    val tabs = listOf("Controls", "Feed", "Draw", "Async")
    val badges = listOf("UI", "LS", "2D", "IO")

    MaterialTheme(colorScheme = if (darkTheme) DarkPalette else LightPalette) {
        Scaffold(
            topBar = {
                TopAppBar(
                    title = { Text("Compose Kitchen Sink") },
                    colors = TopAppBarDefaults.topAppBarColors(
                        containerColor = MaterialTheme.colorScheme.primary,
                        titleContentColor = MaterialTheme.colorScheme.onPrimary,
                        actionIconContentColor = MaterialTheme.colorScheme.onPrimary
                    ),
                    actions = {
                        TextButton(onClick = { darkTheme = !darkTheme }) {
                            Text(
                                text = if (darkTheme) "Light" else "Dark",
                                color = MaterialTheme.colorScheme.onPrimary
                            )
                        }
                        TextButton(onClick = { showAbout = true }) {
                            Text(
                                text = "About",
                                color = MaterialTheme.colorScheme.onPrimary
                            )
                        }
                    }
                )
            },
            bottomBar = {
                NavigationBar {
                    tabs.forEachIndexed { index, label ->
                        NavigationBarItem(
                            selected = selectedTab == index,
                            onClick = { selectedTab = index },
                            icon = { Text(badges[index]) },
                            label = { Text(label) }
                        )
                    }
                }
            }
        ) { innerPadding ->
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
            ) {
                when (selectedTab) {
                    0 -> ControlsScreen()
                    1 -> FeedScreen()
                    2 -> DrawScreen()
                    else -> AsyncScreen()
                }
            }
        }

        if (showAbout) {
            AlertDialog(
                onDismissRequest = { showAbout = false },
                title = { Text("Compose Kitchen Sink") },
                text = {
                    Text(
                        "Jetpack Compose + Material 3 showcase covering state recomposition, " +
                            "LazyColumn, animations, Canvas drawing, Coroutines, persistence, and HTTP."
                    )
                },
                confirmButton = {
                    TextButton(onClick = { showAbout = false }) {
                        Text("OK")
                    }
                }
            )
        }
    }
}
