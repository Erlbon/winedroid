package dev.winedroid.gles2quad;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.opengl.GLES20;
import android.opengl.GLSurfaceView;
import android.opengl.GLUtils;
import android.opengl.Matrix;
import android.os.Bundle;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.TextView;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.FloatBuffer;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

public final class MainActivity extends Activity implements GLSurfaceView.Renderer {
    private static final String VERTEX_SHADER =
        "uniform mat4 u_mvp;\n"
        + "attribute vec4 a_position;\n"
        + "attribute vec2 a_uv;\n"
        + "varying vec2 v_uv;\n"
        + "void main() {\n"
        + "  v_uv = a_uv;\n"
        + "  gl_Position = u_mvp * a_position;\n"
        + "}";

    private static final String FRAGMENT_SHADER =
        "precision mediump float;\n"
        + "uniform sampler2D u_tex;\n"
        + "uniform vec4 u_tint;\n"
        + "varying vec2 v_uv;\n"
        + "void main() {\n"
        + "  gl_FragColor = u_tint * texture2D(u_tex, v_uv);\n"
        + "}";

    private GLSurfaceView glView;
    private TextView statusText;
    private final float[] mvp = new float[16];
    private int programId;
    private int mvpLoc;
    private int texLoc;
    private int tintLoc;
    private int vboId;
    private int textureId;
    private volatile int tapCount;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        statusText = findViewById(R.id.statusText);
        glView = findViewById(R.id.glSurface);
        glView.setEGLContextClientVersion(2);
        glView.setRenderer(this);
        glView.setOnTouchListener(new View.OnTouchListener() {
            @Override
            public boolean onTouch(View v, MotionEvent event) {
                if (event.getAction() == MotionEvent.ACTION_DOWN) {
                    tapCount++;
                    statusText.setText("GLES2 Taps: " + tapCount);
                    glView.requestRender();
                    return true;
                }
                return false;
            }
        });
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (glView != null) {
            glView.onResume();
        }
    }

    @Override
    protected void onPause() {
        if (glView != null) {
            glView.onPause();
        }
        super.onPause();
    }

    @Override
    public void onSurfaceCreated(GL10 gl, EGLConfig config) {
        GLES20.glClearColor(0.12f, 0.18f, 0.28f, 1.0f);
        GLES20.glEnable(GLES20.GL_BLEND);
        GLES20.glBlendFunc(GLES20.GL_SRC_ALPHA, GLES20.GL_ONE_MINUS_SRC_ALPHA);

        int vs = compileShader(GLES20.GL_VERTEX_SHADER, VERTEX_SHADER);
        int fs = compileShader(GLES20.GL_FRAGMENT_SHADER, FRAGMENT_SHADER);
        programId = GLES20.glCreateProgram();
        GLES20.glAttachShader(programId, vs);
        GLES20.glAttachShader(programId, fs);
        GLES20.glBindAttribLocation(programId, 0, "a_position");
        GLES20.glBindAttribLocation(programId, 1, "a_uv");
        GLES20.glLinkProgram(programId);

        mvpLoc = GLES20.glGetUniformLocation(programId, "u_mvp");
        texLoc = GLES20.glGetUniformLocation(programId, "u_tex");
        tintLoc = GLES20.glGetUniformLocation(programId, "u_tint");

        float[] quad = new float[] {
            -0.75f, -0.55f, 0.0f, 1.0f,
             0.75f, -0.55f, 1.0f, 1.0f,
            -0.75f,  0.55f, 0.0f, 0.0f,
             0.75f,  0.55f, 1.0f, 0.0f,
        };
        ByteBuffer raw = ByteBuffer.allocateDirect(quad.length * 4);
        raw.order(ByteOrder.nativeOrder());
        FloatBuffer fb = raw.asFloatBuffer();
        fb.put(quad);
        fb.position(0);

        int[] buffers = new int[1];
        GLES20.glGenBuffers(1, buffers, 0);
        vboId = buffers[0];
        GLES20.glBindBuffer(GLES20.GL_ARRAY_BUFFER, vboId);
        GLES20.glBufferData(GLES20.GL_ARRAY_BUFFER, quad.length * 4, raw, GLES20.GL_STATIC_DRAW);

        int[] textures = new int[1];
        GLES20.glGenTextures(1, textures, 0);
        textureId = textures[0];
        GLES20.glActiveTexture(GLES20.GL_TEXTURE0);
        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, textureId);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_NEAREST);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_NEAREST);

        try (InputStream is = getAssets().open("checker.png")) {
            Bitmap bmp = BitmapFactory.decodeStream(is);
            if (bmp != null) {
                GLUtils.texImage2D(GLES20.GL_TEXTURE_2D, 0, bmp, 0);
                bmp.recycle();
            }
        } catch (IOException ignored) {
        }

        Matrix.setIdentityM(mvp, 0);
    }

    @Override
    public void onSurfaceChanged(GL10 gl, int width, int height) {
        GLES20.glViewport(0, 0, width, height);
        Matrix.orthoM(mvp, 0, -1.0f, 1.0f, -1.0f, 1.0f, -1.0f, 1.0f);
    }

    @Override
    public void onDrawFrame(GL10 gl) {
        GLES20.glClear(GLES20.GL_COLOR_BUFFER_BIT);
        GLES20.glUseProgram(programId);
        GLES20.glUniformMatrix4fv(mvpLoc, 1, false, mvp, 0);
        GLES20.glUniform1i(texLoc, 0);
        if ((tapCount & 1) == 1) {
            GLES20.glUniform4f(tintLoc, 0.7f, 1.0f, 0.8f, 1.0f);
        } else {
            GLES20.glUniform4f(tintLoc, 1.0f, 1.0f, 1.0f, 1.0f);
        }

        GLES20.glActiveTexture(GLES20.GL_TEXTURE0);
        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, textureId);
        GLES20.glBindBuffer(GLES20.GL_ARRAY_BUFFER, vboId);
        GLES20.glEnableVertexAttribArray(0);
        GLES20.glVertexAttribPointer(0, 2, GLES20.GL_FLOAT, false, 16, 0);
        GLES20.glEnableVertexAttribArray(1);
        GLES20.glVertexAttribPointer(1, 2, GLES20.GL_FLOAT, false, 16, 8);
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4);
    }

    private static int compileShader(int type, String source) {
        int shader = GLES20.glCreateShader(type);
        GLES20.glShaderSource(shader, source);
        GLES20.glCompileShader(shader);
        return shader;
    }
}
