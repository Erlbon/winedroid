package dev.winedroid.gles1cube;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.opengl.GLSurfaceView;
import android.opengl.GLU;
import android.opengl.GLUtils;
import android.os.Bundle;
import android.view.MotionEvent;
import android.view.View;
import android.widget.TextView;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.FloatBuffer;
import java.nio.ShortBuffer;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;
import javax.microedition.khronos.opengles.GL11;

public final class MainActivity extends Activity implements GLSurfaceView.Renderer {
    private GLSurfaceView glView;
    private TextView statusText;
    private int vboId;
    private int iboId;
    private int textureId;
    private volatile int tapCount;
    private volatile float angleY = 25.0f;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        statusText = findViewById(R.id.statusText);
        glView = findViewById(R.id.glSurface);
        glView.setEGLContextClientVersion(1);
        glView.setRenderer(this);
        glView.setOnTouchListener(new View.OnTouchListener() {
            @Override
            public boolean onTouch(View v, MotionEvent event) {
                if (event.getAction() == MotionEvent.ACTION_DOWN) {
                    tapCount++;
                    angleY += 35.0f;
                    statusText.setText("GLES1 Taps: " + tapCount);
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
        GL11 gl11 = (GL11) gl;
        gl.glClearColor(0.08f, 0.14f, 0.24f, 1.0f);
        gl.glClearDepthf(1.0f);
        gl.glEnable(GL10.GL_DEPTH_TEST);
        gl.glDepthFunc(GL10.GL_LEQUAL);
        gl.glEnable(GL10.GL_CULL_FACE);
        gl.glFrontFace(GL10.GL_CCW);
        gl.glCullFace(GL10.GL_BACK);
        gl.glEnable(GL10.GL_TEXTURE_2D);

        float[] verts = new float[] {
            -1.0f, -1.0f,  1.0f, 0.0f, 1.0f,
             1.0f, -1.0f,  1.0f, 1.0f, 1.0f,
             1.0f,  1.0f,  1.0f, 1.0f, 0.0f,
            -1.0f,  1.0f,  1.0f, 0.0f, 0.0f,

             1.0f, -1.0f, -1.0f, 0.0f, 1.0f,
            -1.0f, -1.0f, -1.0f, 1.0f, 1.0f,
            -1.0f,  1.0f, -1.0f, 1.0f, 0.0f,
             1.0f,  1.0f, -1.0f, 0.0f, 0.0f,

            -1.0f,  1.0f,  1.0f, 0.0f, 1.0f,
             1.0f,  1.0f,  1.0f, 1.0f, 1.0f,
             1.0f,  1.0f, -1.0f, 1.0f, 0.0f,
            -1.0f,  1.0f, -1.0f, 0.0f, 0.0f,

            -1.0f, -1.0f, -1.0f, 0.0f, 1.0f,
             1.0f, -1.0f, -1.0f, 1.0f, 1.0f,
             1.0f, -1.0f,  1.0f, 1.0f, 0.0f,
            -1.0f, -1.0f,  1.0f, 0.0f, 0.0f,

             1.0f, -1.0f,  1.0f, 0.0f, 1.0f,
             1.0f, -1.0f, -1.0f, 1.0f, 1.0f,
             1.0f,  1.0f, -1.0f, 1.0f, 0.0f,
             1.0f,  1.0f,  1.0f, 0.0f, 0.0f,

            -1.0f, -1.0f, -1.0f, 0.0f, 1.0f,
            -1.0f, -1.0f,  1.0f, 1.0f, 1.0f,
            -1.0f,  1.0f,  1.0f, 1.0f, 0.0f,
            -1.0f,  1.0f, -1.0f, 0.0f, 0.0f,
        };
        short[] indices = new short[] {
             0,  1,  2,  0,  2,  3,
             4,  5,  6,  4,  6,  7,
             8,  9, 10,  8, 10, 11,
            12, 13, 14, 12, 14, 15,
            16, 17, 18, 16, 18, 19,
            20, 21, 22, 20, 22, 23,
        };

        ByteBuffer vb = ByteBuffer.allocateDirect(verts.length * 4);
        vb.order(ByteOrder.nativeOrder());
        FloatBuffer fb = vb.asFloatBuffer();
        fb.put(verts);
        fb.position(0);

        ByteBuffer ib = ByteBuffer.allocateDirect(indices.length * 2);
        ib.order(ByteOrder.nativeOrder());
        ShortBuffer sb = ib.asShortBuffer();
        sb.put(indices);
        sb.position(0);

        int[] bufs = new int[2];
        gl11.glGenBuffers(2, bufs, 0);
        vboId = bufs[0];
        iboId = bufs[1];
        gl11.glBindBuffer(GL11.GL_ARRAY_BUFFER, vboId);
        gl11.glBufferData(GL11.GL_ARRAY_BUFFER, verts.length * 4, vb, GL11.GL_STATIC_DRAW);
        gl11.glBindBuffer(GL11.GL_ELEMENT_ARRAY_BUFFER, iboId);
        gl11.glBufferData(GL11.GL_ELEMENT_ARRAY_BUFFER, indices.length * 2, ib, GL11.GL_STATIC_DRAW);

        int[] tex = new int[1];
        gl.glGenTextures(1, tex, 0);
        textureId = tex[0];
        gl.glBindTexture(GL10.GL_TEXTURE_2D, textureId);
        gl.glTexParameterf(GL10.GL_TEXTURE_2D, GL10.GL_TEXTURE_MIN_FILTER, GL10.GL_NEAREST);
        gl.glTexParameterf(GL10.GL_TEXTURE_2D, GL10.GL_TEXTURE_MAG_FILTER, GL10.GL_NEAREST);
        try (InputStream is = getAssets().open("checker.png")) {
            Bitmap bmp = BitmapFactory.decodeStream(is);
            if (bmp != null) {
                GLUtils.texImage2D(GL10.GL_TEXTURE_2D, 0, bmp, 0);
                bmp.recycle();
            }
        } catch (IOException ignored) {
        }
    }

    @Override
    public void onSurfaceChanged(GL10 gl, int width, int height) {
        gl.glViewport(0, 0, width, height);
        gl.glMatrixMode(GL10.GL_PROJECTION);
        gl.glLoadIdentity();
        float aspect = height > 0 ? ((float) width / (float) height) : 1.0f;
        GLU.gluPerspective(gl, 45.0f, aspect, 0.5f, 100.0f);
        gl.glMatrixMode(GL10.GL_MODELVIEW);
        gl.glLoadIdentity();
    }

    @Override
    public void onDrawFrame(GL10 gl) {
        GL11 gl11 = (GL11) gl;
        gl.glClear(GL10.GL_COLOR_BUFFER_BIT | GL10.GL_DEPTH_BUFFER_BIT);
        gl.glMatrixMode(GL10.GL_MODELVIEW);
        gl.glLoadIdentity();
        GLU.gluLookAt(gl, 0.0f, 1.4f, 4.4f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f);

        gl.glPushMatrix();
        gl.glRotatef(angleY, 0.0f, 1.0f, 0.0f);
        gl.glRotatef(18.0f, 1.0f, 0.0f, 0.0f);
        gl.glColor4f(1.0f, 1.0f, 1.0f, 1.0f);
        gl.glBindTexture(GL10.GL_TEXTURE_2D, textureId);

        gl.glEnableClientState(GL10.GL_VERTEX_ARRAY);
        gl.glEnableClientState(GL10.GL_TEXTURE_COORD_ARRAY);
        gl11.glBindBuffer(GL11.GL_ARRAY_BUFFER, vboId);
        gl11.glVertexPointer(3, GL10.GL_FLOAT, 20, 0);
        gl11.glTexCoordPointer(2, GL10.GL_FLOAT, 20, 12);
        gl11.glBindBuffer(GL11.GL_ELEMENT_ARRAY_BUFFER, iboId);
        gl11.glDrawElements(GL10.GL_TRIANGLES, 36, GL10.GL_UNSIGNED_SHORT, 0);
        gl.glDisableClientState(GL10.GL_TEXTURE_COORD_ARRAY);
        gl.glDisableClientState(GL10.GL_VERTEX_ARRAY);
        gl.glPopMatrix();
    }
}
