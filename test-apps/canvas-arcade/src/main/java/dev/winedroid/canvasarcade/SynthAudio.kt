package dev.winedroid.canvasarcade

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import java.util.concurrent.Executors
import kotlin.math.PI
import kotlin.math.sin

enum class SoundEffect {
    COLLECT,
    PULSE,
    HIT
}

class SynthAudio {
    private val sampleRate = 22050
    private val executor = Executors.newSingleThreadExecutor()
    private val collectPcm = synthesizeChirp(520.0, 960.0, 110)
    private val pulsePcm = synthesizeChirp(260.0, 120.0, 160)
    private val hitPcm = synthesizeChirp(180.0, 65.0, 180)

    fun play(effect: SoundEffect) {
        val pcm = when (effect) {
            SoundEffect.COLLECT -> collectPcm
            SoundEffect.PULSE -> pulsePcm
            SoundEffect.HIT -> hitPcm
        }
        executor.execute {
            runCatching {
                val byteCount = pcm.size * 2
                val track = AudioTrack.Builder()
                    .setAudioAttributes(
                        AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_GAME)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                            .build()
                    )
                    .setAudioFormat(
                        AudioFormat.Builder()
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setSampleRate(sampleRate)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                            .build()
                    )
                    .setBufferSizeInBytes(byteCount)
                    .setTransferMode(AudioTrack.MODE_STATIC)
                    .build()
                track.write(pcm, 0, pcm.size)
                track.play()
                Thread.sleep((pcm.size * 1000L / sampleRate) + 20L)
                track.stop()
                track.release()
            }
        }
    }

    fun release() {
        executor.shutdownNow()
    }

    private fun synthesizeChirp(startHz: Double, endHz: Double, durationMs: Int): ShortArray {
        val count = (sampleRate * durationMs) / 1000
        val out = ShortArray(count)
        var phase = 0.0
        for (i in 0 until count) {
            val t = i.toDouble() / count.toDouble()
            val freq = startHz + (endHz - startHz) * t
            phase += 2.0 * PI * freq / sampleRate
            val attack = (i / 120.0).coerceAtMost(1.0)
            val decay = (1.0 - t).coerceAtLeast(0.0)
            val env = attack * decay
            out[i] = (sin(phase) * env * 12000.0).toInt().toShort()
        }
        return out
    }
}
