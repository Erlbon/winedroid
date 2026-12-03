package dev.winedroid.canvasarcade

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.util.AttributeSet
import android.view.Choreographer
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin
import kotlin.random.Random

class ArcadeCanvasView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null
) : View(context, attrs), Choreographer.FrameCallback {

    private data class Asteroid(
        var x: Float,
        var y: Float,
        var vx: Float,
        var vy: Float,
        var radius: Float,
        var angle: Float,
        var spin: Float
    )

    private data class Shard(
        var x: Float,
        var y: Float,
        var phase: Float
    )

    private data class Particle(
        var x: Float,
        var y: Float,
        var vx: Float,
        var vy: Float,
        var life: Float,
        var color: Int
    )

    private data class StressSprite(
        var x: Float,
        var y: Float,
        var vx: Float,
        var vy: Float,
        var angle: Float,
        var spin: Float,
        var scale: Float
    )

    private val random = Random(42)
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val bgPaint = Paint()
    private val ribbonPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 6f
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
        color = Color.argb(160, 56, 189, 248)
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textSize = 36f
        textAlign = Paint.Align.CENTER
    }
    private val hudGraphPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val ribbonPath = Path()
    private val portalPath = Path()
    private val clipRect = RectF()

    private val shipSprite = buildShipSprite(72)
    private val shardSprite = buildShardSprite(46)
    private val asteroidSprite = buildAsteroidSprite(72)
    private val stressSprite = buildStressSprite(36)

    private val asteroids = ArrayList<Asteroid>()
    private val shards = ArrayList<Shard>()
    private val particles = ArrayList<Particle>()
    private val stressSprites = ArrayList<StressSprite>()
    private val trailX = FloatArray(18)
    private val trailY = FloatArray(18)
    private var trailHead = 0
    private var trailFilled = 0

    private val frameMsHistory = FloatArray(60)
    private var frameHistoryIndex = 0
    private var frameHistoryCount = 0

    private var onSound: (SoundEffect) -> Unit = {}
    private var onBestScoreChanged: (Int) -> Unit = {}
    private var onHudUpdate: (String) -> Unit = {}

    private var running = false
    private var lastFrameNanos = 0L
    private var hudAccumSec = 0f
    private var stressMode = false
    private var stressTargetCount = 200

    private var score = 0
    private var bestScore = 0
    private var lives = 3
    private var gameOver = false
    private var invulnSec = 0f
    private var pulseRadius = 0f
    private var pulseAlpha = 0f
    private var elapsedSec = 0f

    private var playerX = 200f
    private var playerY = 300f
    private var targetX = 200f
    private var targetY = 300f
    private var dragging = false
    private var sceneInitialized = false
    private var pulseCount = 0
    private var keySteerCount = 0
    private var hoverEvents = 0
    private var wheelTicks = 0
    private var hoverActive = false
    private var hoverX = 0f
    private var hoverY = 0f

    init {
        isFocusable = true
        isFocusableInTouchMode = true
    }

    fun configure(
        initialBestScore: Int,
        onSound: (SoundEffect) -> Unit,
        onBestScoreChanged: (Int) -> Unit,
        onHudUpdate: (String) -> Unit
    ) {
        this.bestScore = initialBestScore
        this.onSound = onSound
        this.onBestScoreChanged = onBestScoreChanged
        this.onHudUpdate = onHudUpdate
        emitHud(60f, 16.6f, 16.6f)
    }

    fun toggleMode(): Boolean {
        stressMode = !stressMode
        if (stressMode) {
            rebuildStressSprites()
        } else if (!sceneInitialized || gameOver) {
            resetPlayScene()
        }
        emitHudNow()
        invalidate()
        return stressMode
    }

    fun setStressEntityCount(count: Int) {
        stressTargetCount = count
        rebuildStressSprites()
        emitHudNow()
    }

    fun resetScene() {
        if (stressMode) {
            rebuildStressSprites()
        } else {
            resetPlayScene()
        }
        emitHudNow()
        invalidate()
    }

    fun startLoop() {
        if (!running) {
            running = true
            lastFrameNanos = 0L
            Choreographer.getInstance().postFrameCallback(this)
        }
    }

    fun stopLoop() {
        running = false
        Choreographer.getInstance().removeFrameCallback(this)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (w <= 0 || h <= 0) {
            return
        }
        bgPaint.shader = LinearGradient(
            0f,
            0f,
            w.toFloat(),
            h.toFloat(),
            intArrayOf(Color.rgb(9, 13, 26), Color.rgb(17, 24, 52), Color.rgb(12, 34, 48)),
            null,
            Shader.TileMode.CLAMP
        )
        if (!sceneInitialized) {
            resetPlayScene()
            rebuildStressSprites()
            sceneInitialized = true
        }
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!running) {
            return
        }
        val dt = if (lastFrameNanos == 0L) {
            1f / 60f
        } else {
            ((frameTimeNanos - lastFrameNanos) / 1_000_000_000.0).toFloat().coerceIn(0.001f, 0.05f)
        }
        lastFrameNanos = frameTimeNanos

        val frameMs = dt * 1000f
        frameMsHistory[frameHistoryIndex] = frameMs
        frameHistoryIndex = (frameHistoryIndex + 1) % frameMsHistory.size
        frameHistoryCount = min(frameHistoryCount + 1, frameMsHistory.size)

        elapsedSec += dt
        if (width > 0 && height > 0) {
            if (stressMode) {
                stepStress(dt)
            } else {
                stepPlay(dt)
            }
        }

        hudAccumSec += dt
        if (hudAccumSec >= 0.25f) {
            hudAccumSec = 0f
            emitHudNow()
        }

        invalidate()
        Choreographer.getInstance().postFrameCallback(this)
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                if (gameOver && !stressMode) {
                    resetPlayScene()
                    emitHudNow()
                    return true
                }
                dragging = true
                targetX = event.x
                targetY = event.y
                return true
            }
            MotionEvent.ACTION_POINTER_DOWN -> {
                if (!stressMode && !gameOver) {
                    triggerPulse()
                }
                return true
            }
            MotionEvent.ACTION_MOVE -> {
                if (dragging) {
                    targetX = event.x
                    targetY = event.y
                }
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                dragging = false
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    override fun onHoverEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_HOVER_ENTER, MotionEvent.ACTION_HOVER_MOVE -> {
                hoverActive = true
                hoverX = event.x
                hoverY = event.y
                hoverEvents++
                emitHudNow()
                invalidate()
                return true
            }
            MotionEvent.ACTION_HOVER_EXIT -> {
                hoverActive = false
                invalidate()
                return true
            }
        }
        return super.onHoverEvent(event)
    }

    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if (event.actionMasked == MotionEvent.ACTION_SCROLL) {
            val vscroll = event.getAxisValue(MotionEvent.AXIS_VSCROLL)
            targetY = (targetY - vscroll * 40f).coerceIn(28f, max(height.toFloat() - 28f, 28f))
            wheelTicks++
            emitHudNow()
            invalidate()
            return true
        }
        return super.onGenericMotionEvent(event)
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        if (handleKeyDown(keyCode)) {
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    fun handleKeyDown(keyCode: Int): Boolean {
        val w = max(width, 400).toFloat()
        val h = max(height, 600).toFloat()
        when (keyCode) {
            KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_A -> {
                targetX = (targetX - 48f).coerceIn(28f, w - 28f)
                keySteerCount++
                emitHudNow()
                invalidate()
                return true
            }
            KeyEvent.KEYCODE_DPAD_RIGHT, KeyEvent.KEYCODE_D -> {
                targetX = (targetX + 48f).coerceIn(28f, w - 28f)
                keySteerCount++
                emitHudNow()
                invalidate()
                return true
            }
            KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_W -> {
                targetY = (targetY - 48f).coerceIn(28f, h - 28f)
                keySteerCount++
                emitHudNow()
                invalidate()
                return true
            }
            KeyEvent.KEYCODE_DPAD_DOWN, KeyEvent.KEYCODE_S -> {
                targetY = (targetY + 48f).coerceIn(28f, h - 28f)
                keySteerCount++
                emitHudNow()
                invalidate()
                return true
            }
            KeyEvent.KEYCODE_SPACE -> {
                if (!stressMode && !gameOver) {
                    triggerPulse()
                    invalidate()
                }
                return true
            }
        }
        return false
    }

    override fun onDraw(canvas: Canvas) {
        val w = width.toFloat()
        val h = height.toFloat()
        if (w <= 0f || h <= 0f) {
            return
        }
        canvas.drawRect(0f, 0f, w, h, bgPaint)

        if (stressMode) {
            drawStress(canvas, w, h)
        } else {
            drawPlay(canvas, w, h)
        }
    }

    private fun resetPlayScene() {
        val w = max(width, 400).toFloat()
        val h = max(height, 600).toFloat()
        score = 0
        lives = 3
        gameOver = false
        invulnSec = 1.2f
        pulseRadius = 0f
        pulseAlpha = 0f
        playerX = w * 0.5f
        playerY = h * 0.72f
        targetX = playerX
        targetY = playerY
        trailHead = 0
        trailFilled = 0
        particles.clear()
        asteroids.clear()
        shards.clear()

        for (i in 0 until 7) {
            spawnAsteroid(w, h)
        }
        for (i in 0 until 5) {
            shards.add(Shard(random.nextFloat() * (w - 80f) + 40f, random.nextFloat() * (h - 80f) + 40f, i * 1.1f))
        }
    }

    private fun spawnAsteroid(w: Float, h: Float) {
        val speed = 130f + random.nextFloat() * 140f
        val angle = random.nextFloat() * (2f * PI.toFloat())
        val ax = random.nextFloat() * w
        val ay = random.nextFloat() * (h * 0.45f)
        asteroids.add(
            Asteroid(
                x = ax,
                y = ay,
                vx = cos(angle) * speed,
                vy = sin(angle) * speed,
                radius = 24f + random.nextFloat() * 14f,
                angle = random.nextFloat() * 360f,
                spin = (random.nextFloat() - 0.5f) * 220f
            )
        )
    }

    private fun triggerPulse() {
        pulseCount++
        pulseRadius = 24f
        pulseAlpha = 1f
        onSound(SoundEffect.PULSE)
        for (a in asteroids) {
            val dx = a.x - playerX
            val dy = a.y - playerY
            val dist = hypot(dx, dy).coerceAtLeast(1f)
            if (dist < 320f) {
                val push = 380f * (1f - dist / 320f)
                a.vx += (dx / dist) * push
                a.vy += (dy / dist) * push
            }
        }
        spawnBurst(playerX, playerY, Color.rgb(56, 189, 248), 16)
        emitHudNow()
    }

    private fun stepPlay(dt: Float) {
        val w = width.toFloat()
        val h = height.toFloat()

        if (!gameOver) {
            val follow = (dt * 12f).coerceAtMost(1f)
            playerX += (targetX.coerceIn(28f, w - 28f) - playerX) * follow
            playerY += (targetY.coerceIn(28f, h - 28f) - playerY) * follow
            trailX[trailHead] = playerX
            trailY[trailHead] = playerY
            trailHead = (trailHead + 1) % trailX.size
            trailFilled = min(trailFilled + 1, trailX.size)
        }

        if (invulnSec > 0f) {
            invulnSec = max(0f, invulnSec - dt)
        }
        if (pulseAlpha > 0f) {
            pulseRadius += dt * 760f
            pulseAlpha = max(0f, pulseAlpha - dt * 2.2f)
        }

        for (s in shards) {
            s.phase += dt * 4f
            if (!gameOver && hypot(s.x - playerX, s.y - playerY) < 42f) {
                score += 10
                if (score > bestScore) {
                    bestScore = score
                    onBestScoreChanged(bestScore)
                }
                spawnBurst(s.x, s.y, Color.rgb(250, 204, 21), 14)
                onSound(SoundEffect.COLLECT)
                s.x = random.nextFloat() * (w - 80f) + 40f
                s.y = random.nextFloat() * (h - 80f) + 40f
                if (asteroids.size < 14 && score % 50 == 0) {
                    spawnAsteroid(w, h)
                }
            }
        }

        for (a in asteroids) {
            a.x += a.vx * dt
            a.y += a.vy * dt
            a.angle = (a.angle + a.spin * dt) % 360f
            if (a.x < a.radius) {
                a.x = a.radius
                a.vx = kotlin.math.abs(a.vx)
            } else if (a.x > w - a.radius) {
                a.x = w - a.radius
                a.vx = -kotlin.math.abs(a.vx)
            }
            if (a.y < a.radius) {
                a.y = a.radius
                a.vy = kotlin.math.abs(a.vy)
            } else if (a.y > h - a.radius) {
                a.y = h - a.radius
                a.vy = -kotlin.math.abs(a.vy)
            }
            if (!gameOver && invulnSec <= 0f && hypot(a.x - playerX, a.y - playerY) < a.radius + 22f) {
                lives--
                invulnSec = 1.6f
                spawnBurst(playerX, playerY, Color.rgb(244, 63, 94), 22)
                onSound(SoundEffect.HIT)
                if (lives <= 0) {
                    gameOver = true
                }
            }
        }

        stepParticles(dt)
    }

    private fun spawnBurst(x: Float, y: Float, color: Int, count: Int) {
        for (i in 0 until count) {
            val ang = random.nextFloat() * (2f * PI.toFloat())
            val spd = 80f + random.nextFloat() * 240f
            particles.add(
                Particle(
                    x = x,
                    y = y,
                    vx = cos(ang) * spd,
                    vy = sin(ang) * spd,
                    life = 0.55f + random.nextFloat() * 0.35f,
                    color = color
                )
            )
        }
    }

    private fun stepParticles(dt: Float) {
        var i = particles.size - 1
        while (i >= 0) {
            val p = particles[i]
            p.x += p.vx * dt
            p.y += p.vy * dt
            p.vx *= 0.96f
            p.vy *= 0.96f
            p.life -= dt
            if (p.life <= 0f) {
                particles.removeAt(i)
            }
            i--
        }
    }

    private fun drawPlay(canvas: Canvas, w: Float, h: Float) {
        if (trailFilled > 1) {
            ribbonPath.reset()
            val start = (trailHead - trailFilled + trailX.size) % trailX.size
            for (i in 0 until trailFilled) {
                val idx = (start + i) % trailX.size
                if (i == 0) {
                    ribbonPath.moveTo(trailX[idx], trailY[idx])
                } else {
                    ribbonPath.lineTo(trailX[idx], trailY[idx])
                }
            }
            canvas.drawPath(ribbonPath, ribbonPaint)
        }

        if (pulseAlpha > 0f) {
            paint.style = Paint.Style.FILL
            paint.shader = RadialGradient(
                playerX,
                playerY,
                max(1f, pulseRadius),
                intArrayOf(
                    Color.argb(0, 56, 189, 248),
                    Color.argb((pulseAlpha * 160).toInt(), 56, 189, 248),
                    Color.argb(0, 56, 189, 248)
                ),
                floatArrayOf(0.55f, 0.85f, 1f),
                Shader.TileMode.CLAMP
            )
            canvas.drawCircle(playerX, playerY, pulseRadius, paint)
            paint.shader = null
        }

        if (hoverActive) {
            paint.style = Paint.Style.STROKE
            paint.strokeWidth = 2.5f
            paint.color = Color.argb(220, 56, 189, 248)
            canvas.drawCircle(hoverX, hoverY, 18f, paint)
            canvas.drawLine(hoverX - 24f, hoverY, hoverX + 24f, hoverY, paint)
            canvas.drawLine(hoverX, hoverY - 24f, hoverX, hoverY + 24f, paint)
        }

        for (s in shards) {
            val bob = sin(s.phase) * 5f
            canvas.save()
            canvas.translate(s.x, s.y + bob)
            canvas.rotate(s.phase * 25f)
            canvas.drawBitmap(shardSprite, -shardSprite.width / 2f, -shardSprite.height / 2f, paint)
            canvas.restore()
        }

        for (a in asteroids) {
            val scale = (a.radius * 2f) / asteroidSprite.width.toFloat()
            canvas.save()
            canvas.translate(a.x, a.y)
            canvas.rotate(a.angle)
            canvas.scale(scale, scale)
            canvas.drawBitmap(asteroidSprite, -asteroidSprite.width / 2f, -asteroidSprite.height / 2f, paint)
            canvas.restore()
        }

        for (p in particles) {
            paint.style = Paint.Style.FILL
            paint.color = Color.argb((p.life.coerceIn(0f, 1f) * 255).toInt(), Color.red(p.color), Color.green(p.color), Color.blue(p.color))
            canvas.drawCircle(p.x, p.y, 4.5f, paint)
        }

        val blinkHide = invulnSec > 0f && ((elapsedSec * 16f).toInt() % 2 == 0)
        if (!gameOver && !blinkHide) {
            canvas.drawBitmap(shipSprite, playerX - shipSprite.width / 2f, playerY - shipSprite.height / 2f, paint)
        }

        paint.color = Color.argb(150, 203, 213, 225)
        paint.textSize = 24f
        paint.textAlign = Paint.Align.CENTER
        canvas.drawText("Drag to steer  |  2nd finger = Pulse Wave", w * 0.5f, h - 22f, paint)

        if (gameOver) {
            paint.style = Paint.Style.FILL
            paint.color = Color.argb(175, 9, 13, 26)
            canvas.drawRect(0f, 0f, w, h, paint)
            textPaint.textSize = 52f
            canvas.drawText("GAME OVER", w * 0.5f, h * 0.44f, textPaint)
            textPaint.textSize = 32f
            canvas.drawText("Score: $score   Best: $bestScore", w * 0.5f, h * 0.52f, textPaint)
            textPaint.textSize = 26f
            canvas.drawText("Tap anywhere to play again", w * 0.5f, h * 0.60f, textPaint)
        }
    }

    private fun rebuildStressSprites() {
        val w = max(width, 400).toFloat()
        val h = max(height, 600).toFloat()
        stressSprites.clear()
        stressSprites.ensureCapacity(stressTargetCount)
        for (i in 0 until stressTargetCount) {
            val ang = random.nextFloat() * (2f * PI.toFloat())
            val spd = 90f + random.nextFloat() * 260f
            stressSprites.add(
                StressSprite(
                    x = random.nextFloat() * w,
                    y = random.nextFloat() * h,
                    vx = cos(ang) * spd,
                    vy = sin(ang) * spd,
                    angle = random.nextFloat() * 360f,
                    spin = (random.nextFloat() - 0.5f) * 320f,
                    scale = 0.6f + random.nextFloat() * 0.9f
                )
            )
        }
    }

    private fun stepStress(dt: Float) {
        val w = width.toFloat()
        val h = height.toFloat()
        for (s in stressSprites) {
            s.x += s.vx * dt
            s.y += s.vy * dt
            s.angle += s.spin * dt
            if (s.x < 0f) {
                s.x = 0f
                s.vx = kotlin.math.abs(s.vx)
            } else if (s.x > w) {
                s.x = w
                s.vx = -kotlin.math.abs(s.vx)
            }
            if (s.y < 0f) {
                s.y = 0f
                s.vy = kotlin.math.abs(s.vy)
            } else if (s.y > h) {
                s.y = h
                s.vy = -kotlin.math.abs(s.vy)
            }
        }
    }

    private fun drawStress(canvas: Canvas, w: Float, h: Float) {
        val halfW = stressSprite.width / 2f
        val halfH = stressSprite.height / 2f
        for (s in stressSprites) {
            canvas.save()
            canvas.translate(s.x, s.y)
            canvas.rotate(s.angle)
            canvas.scale(s.scale, s.scale)
            canvas.drawBitmap(stressSprite, -halfW, -halfH, paint)
            canvas.restore()
        }

        val cx = w * 0.5f
        val cy = h * 0.42f
        val portalR = min(w, h) * 0.22f
        portalPath.reset()
        portalPath.addCircle(cx, cy, portalR, Path.Direction.CW)
        canvas.save()
        canvas.clipPath(portalPath)
        paint.style = Paint.Style.FILL
        paint.color = Color.argb(180, 15, 23, 42)
        canvas.drawCircle(cx, cy, portalR, paint)
        ribbonPath.reset()
        val steps = 36
        for (i in 0..steps) {
            val px = cx - portalR + (2f * portalR * i / steps)
            val py = cy + sin(elapsedSec * 4f + i * 0.45f) * (portalR * 0.45f)
            if (i == 0) ribbonPath.moveTo(px, py) else ribbonPath.lineTo(px, py)
        }
        canvas.drawPath(ribbonPath, ribbonPaint)
        canvas.restore()

        paint.style = Paint.Style.STROKE
        paint.strokeWidth = 4f
        paint.color = Color.rgb(45, 212, 191)
        canvas.drawCircle(cx, cy, portalR, paint)

        drawFrameTimeGraph(canvas, 16f, h - 126f, 240f, 108f)
    }

    private fun drawFrameTimeGraph(canvas: Canvas, left: Float, top: Float, graphW: Float, graphH: Float) {
        clipRect.set(left, top, left + graphW, top + graphH)
        hudGraphPaint.style = Paint.Style.FILL
        hudGraphPaint.color = Color.argb(185, 15, 23, 42)
        canvas.drawRoundRect(clipRect, 12f, 12f, hudGraphPaint)

        val count = frameHistoryCount
        if (count > 0) {
            val barW = (graphW - 16f) / frameMsHistory.size.toFloat()
            val start = (frameHistoryIndex - count + frameMsHistory.size) % frameMsHistory.size
            for (i in 0 until count) {
                val ms = frameMsHistory[(start + i) % frameMsHistory.size]
                val norm = (ms / 33.3f).coerceIn(0.05f, 1f)
                val barH = norm * (graphH - 36f)
                hudGraphPaint.color = when {
                    ms <= 17.5f -> Color.rgb(34, 197, 94)
                    ms <= 26f -> Color.rgb(250, 204, 21)
                    else -> Color.rgb(244, 63, 94)
                }
                val bx = left + 8f + i * barW
                canvas.drawRect(bx, top + graphH - 8f - barH, bx + max(1.5f, barW - 1f), top + graphH - 8f, hudGraphPaint)
            }
        }
        hudGraphPaint.color = Color.WHITE
        hudGraphPaint.textSize = 20f
        hudGraphPaint.textAlign = Paint.Align.LEFT
        canvas.drawText("Frame ms (60f)", left + 10f, top + 24f, hudGraphPaint)
    }

    private fun emitHudNow() {
        var sum = 0f
        var worst = 0f
        val count = max(1, frameHistoryCount)
        for (i in 0 until frameHistoryCount) {
            val ms = frameMsHistory[i]
            sum += ms
            if (ms > worst) worst = ms
        }
        val avg = if (frameHistoryCount == 0) 16.6f else sum / count
        val fps = if (avg > 0.1f) 1000f / avg else 60f
        emitHud(fps, avg, worst)
    }

    private fun emitHud(fps: Float, avgMs: Float, worstMs: Float) {
        val status = if (stressMode) {
            "Stress | Sprites: ${stressSprites.size} | %.0f FPS | avg %.1fms | max %.1fms".format(fps, avgMs, worstMs)
        } else {
            "Play | Score: $score | Best: $bestScore | Lives: $lives | Pulse: $pulseCount | Steer: $keySteerCount | Hover: $hoverEvents | %.0f FPS".format(fps)
        }
        onHudUpdate(status)
    }

    private fun buildShipSprite(size: Int): Bitmap {
        val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        val half = size / 2f
        p.shader = RadialGradient(
            half,
            half,
            half,
            intArrayOf(Color.rgb(224, 242, 254), Color.rgb(56, 189, 248), Color.argb(0, 56, 189, 248)),
            floatArrayOf(0.15f, 0.55f, 1f),
            Shader.TileMode.CLAMP
        )
        c.drawCircle(half, half, half, p)
        p.shader = null
        p.color = Color.WHITE
        c.drawCircle(half, half, size * 0.2f, p)
        return bmp
    }

    private fun buildShardSprite(size: Int): Bitmap {
        val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        val half = size / 2f
        val path = Path().apply {
            moveTo(half, 3f)
            lineTo(size - 5f, half)
            lineTo(half, size - 3f)
            lineTo(5f, half)
            close()
        }
        p.color = Color.rgb(250, 204, 21)
        c.drawPath(path, p)
        p.style = Paint.Style.STROKE
        p.strokeWidth = 3f
        p.color = Color.rgb(254, 249, 195)
        c.drawPath(path, p)
        return bmp
    }

    private fun buildAsteroidSprite(size: Int): Bitmap {
        val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        val half = size / 2f
        val path = Path()
        val sides = 7
        for (i in 0 until sides) {
            val ang = (2.0 * PI * i / sides).toFloat()
            val rad = half * if (i % 2 == 0) 0.9f else 0.72f
            val x = half + cos(ang) * rad
            val y = half + sin(ang) * rad
            if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
        }
        path.close()
        p.color = Color.rgb(225, 29, 72)
        c.drawPath(path, p)
        p.style = Paint.Style.STROKE
        p.strokeWidth = 4f
        p.color = Color.rgb(253, 164, 175)
        c.drawPath(path, p)
        return bmp
    }

    private fun buildStressSprite(size: Int): Bitmap {
        val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        val half = size / 2f
        p.color = Color.argb(215, 45, 212, 191)
        c.drawRoundRect(RectF(4f, 4f, size - 4f, size - 4f), 8f, 8f, p)
        p.color = Color.rgb(250, 204, 21)
        c.drawCircle(half, half, size * 0.22f, p)
        return bmp
    }
}
