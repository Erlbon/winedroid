package dev.winedroid.composekitchensink

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private data class DrawnStroke(
    val color: Color,
    val width: Float,
    val points: List<Offset>
)

@Composable
fun DrawScreen() {
    val infiniteTransition = rememberInfiniteTransition(label = "radar")
    val phase by infiniteTransition.animateFloat(
        initialValue = 0f,
        targetValue = (2.0 * PI).toFloat(),
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 3200, easing = LinearEasing),
            repeatMode = RepeatMode.Restart
        ),
        label = "phase"
    )

    val palette = listOf(
        "Teal" to Color(0xFF0F766E),
        "Blue" to Color(0xFF2563EB),
        "Rose" to Color(0xFFE11D48),
        "Amber" to Color(0xFFD97706)
    )

    var activeColor by remember { mutableStateOf(palette[0].second) }
    var strokeWidth by remember { mutableFloatStateOf(10f) }
    val strokes = remember { mutableStateListOf<DrawnStroke>() }
    val currentPoints = remember { mutableStateListOf<Offset>() }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Text("Animated Compose Canvas (Gradient + Path + Sweep)", fontWeight = FontWeight.Bold)

        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .height(170.dp)
                .clip(RoundedCornerShape(12.dp))
        ) {
            drawRoundRect(
                brush = Brush.linearGradient(
                    colors = listOf(Color(0xFF0F172A), Color(0xFF1E3A8A), Color(0xFF0F766E))
                ),
                cornerRadius = CornerRadius(24f, 24f),
                size = size
            )

            val wave = Path()
            val midY = size.height * 0.65f
            val amp = size.height * 0.16f
            val steps = 40
            for (i in 0..steps) {
                val x = size.width * i / steps
                val y = midY + sin(phase + i * 0.35f) * amp
                if (i == 0) {
                    wave.moveTo(x, y)
                } else {
                    wave.lineTo(x, y)
                }
            }
            drawPath(
                path = wave,
                color = Color(0xFF38BDF8),
                style = Stroke(width = 5f, cap = StrokeCap.Round, join = StrokeJoin.Round)
            )

            val center = Offset(size.width * 0.25f, size.height * 0.48f)
            val radius = size.minDimension * 0.32f
            drawCircle(
                color = Color(0x552DD4BF),
                radius = radius,
                center = center,
                style = Stroke(width = 3f)
            )
            drawCircle(
                color = Color(0x332DD4BF),
                radius = radius * 0.6f,
                center = center,
                style = Stroke(width = 2f)
            )
            val end = Offset(
                center.x + cos(phase) * radius,
                center.y + sin(phase) * radius
            )
            drawLine(
                color = Color(0xFF5EEAD4),
                start = center,
                end = end,
                strokeWidth = 5f,
                cap = StrokeCap.Round
            )

            drawRect(
                color = Color(0x66F59E0B),
                topLeft = Offset(size.width * 0.62f, size.height * 0.14f),
                size = Size(size.width * 0.3f, size.height * 0.32f)
            )
        }

        Text("Interactive Sketchpad (Strokes: ${strokes.size})", fontWeight = FontWeight.Bold)

        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.fillMaxWidth()) {
            palette.forEach { (name, color) ->
                Button(
                    onClick = { activeColor = color },
                    colors = ButtonDefaults.buttonColors(containerColor = color),
                    modifier = Modifier.weight(1f)
                ) {
                    Text(name, color = Color.White)
                }
            }
        }

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            Slider(
                value = strokeWidth,
                onValueChange = { strokeWidth = it },
                valueRange = 4f..24f,
                modifier = Modifier.weight(1f)
            )
            OutlinedButton(onClick = {
                strokes.clear()
                currentPoints.clear()
            }) {
                Text("Clear")
            }
        }

        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .clip(RoundedCornerShape(12.dp))
                .background(Color.White)
                .border(1.dp, MaterialTheme.colorScheme.outline, RoundedCornerShape(12.dp))
                .pointerInput(activeColor, strokeWidth) {
                    detectDragGestures(
                        onDragStart = { offset ->
                            currentPoints.clear()
                            currentPoints.add(offset)
                        },
                        onDrag = { change, _ ->
                            change.consume()
                            currentPoints.add(change.position)
                        },
                        onDragEnd = {
                            if (currentPoints.size >= 2) {
                                strokes.add(DrawnStroke(activeColor, strokeWidth, currentPoints.toList()))
                            }
                            currentPoints.clear()
                        }
                    )
                }
        ) {
            fun drawStroke(color: Color, width: Float, pts: List<Offset>) {
                if (pts.size < 2) {
                    return
                }
                val path = Path().apply {
                    moveTo(pts.first().x, pts.first().y)
                    for (i in 1 until pts.size) {
                        lineTo(pts[i].x, pts[i].y)
                    }
                }
                drawPath(
                    path = path,
                    color = color,
                    style = Stroke(width = width, cap = StrokeCap.Round, join = StrokeJoin.Round)
                )
            }

            strokes.forEach { s -> drawStroke(s.color, s.width, s.points) }
            drawStroke(activeColor, strokeWidth, currentPoints)
        }
    }
}
