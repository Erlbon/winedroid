package dev.winedroid.canvasarcade

import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.os.Bundle
import android.view.KeyEvent
import android.widget.Button
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var arcadeCanvas: ArcadeCanvasView
    private lateinit var hudStatusText: TextView
    private lateinit var modeButton: Button
    private lateinit var loadButton: Button
    private lateinit var soundButton: Button
    private lateinit var synthAudio: SynthAudio

    private val stressLoads = intArrayOf(200, 600, 1500)
    private var loadIndex = 0
    private var soundEnabled = true
    private var pauseDialog: AlertDialog? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val prefs = getSharedPreferences("canvas_arcade_prefs", Context.MODE_PRIVATE)
        val bestScore = prefs.getInt("best_score", 0)

        synthAudio = SynthAudio()
        arcadeCanvas = findViewById(R.id.arcadeCanvas)
        hudStatusText = findViewById(R.id.hudStatusText)
        modeButton = findViewById(R.id.modeButton)
        loadButton = findViewById(R.id.loadButton)
        soundButton = findViewById(R.id.soundButton)
        val resetButton = findViewById<Button>(R.id.resetButton)

        arcadeCanvas.configure(
            initialBestScore = bestScore,
            onSound = { effect ->
                if (soundEnabled) {
                    synthAudio.play(effect)
                }
            },
            onBestScoreChanged = { nextBest ->
                prefs.edit().putInt("best_score", nextBest).apply()
            },
            onHudUpdate = { status ->
                hudStatusText.text = status
            }
        )

        modeButton.setOnClickListener {
            val isStress = arcadeCanvas.toggleMode()
            modeButton.text = if (isStress) "Mode: Stress" else "Mode: Play"
        }

        loadButton.setOnClickListener {
            loadIndex = (loadIndex + 1) % stressLoads.size
            val nextLoad = stressLoads[loadIndex]
            arcadeCanvas.setStressEntityCount(nextLoad)
            loadButton.text = "Load: $nextLoad"
        }

        soundButton.setOnClickListener {
            soundEnabled = !soundEnabled
            soundButton.text = if (soundEnabled) "Sound: ON" else "Sound: OFF"
        }

        resetButton.setOnClickListener {
            arcadeCanvas.resetScene()
        }
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode == KeyEvent.KEYCODE_ESCAPE) {
            showPauseDialog()
            return true
        }
        if (arcadeCanvas.handleKeyDown(keyCode)) {
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        showPauseDialog()
    }

    private fun showPauseDialog() {
        if (pauseDialog?.isShowing == true) {
            return
        }
        arcadeCanvas.stopLoop()
        pauseDialog = AlertDialog.Builder(this)
            .setTitle("Paused")
            .setMessage("Arcade paused. Choose Resume or Quit.")
            .setPositiveButton("Resume") { dialog, _ ->
                dialog.dismiss()
                pauseDialog = null
                arcadeCanvas.startLoop()
            }
            .setNegativeButton("Quit") { _, _ ->
                pauseDialog = null
                finish()
            }
            .setOnCancelListener {
                pauseDialog = null
                arcadeCanvas.startLoop()
            }
            .show()
    }

    override fun onResume() {
        super.onResume()
        arcadeCanvas.startLoop()
    }

    override fun onPause() {
        arcadeCanvas.stopLoop()
        super.onPause()
    }

    override fun onDestroy() {
        arcadeCanvas.stopLoop()
        synthAudio.release()
        super.onDestroy()
    }
}
