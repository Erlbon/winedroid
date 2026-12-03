package dev.winedroid.xmlkitchensink;

import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteOpenHelper;
import java.util.ArrayList;
import java.util.List;

public class NotesDbHelper extends SQLiteOpenHelper {
    private static final String DB_NAME = "kitchensink.db";
    private static final int DB_VERSION = 1;
    private static final String TABLE = "notes";

    public NotesDbHelper(Context context) {
        super(context, DB_NAME, null, DB_VERSION);
    }

    @Override
    public void onCreate(SQLiteDatabase db) {
        db.execSQL(
            "CREATE TABLE " + TABLE + " ("
                + "id INTEGER PRIMARY KEY AUTOINCREMENT,"
                + "body TEXT NOT NULL,"
                + "created_ms INTEGER NOT NULL"
                + ")"
        );
    }

    @Override
    public void onUpgrade(SQLiteDatabase db, int oldVersion, int newVersion) {
        db.execSQL("DROP TABLE IF EXISTS " + TABLE);
        onCreate(db);
    }

    public long insertNote(String body) {
        ContentValues values = new ContentValues();
        values.put("body", body);
        values.put("created_ms", System.currentTimeMillis());
        return getWritableDatabase().insert(TABLE, null, values);
    }

    public List<String> listLatest(int limit) {
        List<String> out = new ArrayList<>();
        try (Cursor cursor = getReadableDatabase().rawQuery(
            "SELECT id, body FROM " + TABLE + " ORDER BY id DESC LIMIT ?",
            new String[] { String.valueOf(limit) }
        )) {
            while (cursor.moveToNext()) {
                out.add("#" + cursor.getLong(0) + ": " + cursor.getString(1));
            }
        }
        return out;
    }

    public int countRows() {
        try (Cursor cursor = getReadableDatabase().rawQuery("SELECT COUNT(*) FROM " + TABLE, null)) {
            if (cursor.moveToFirst()) {
                return cursor.getInt(0);
            }
        }
        return 0;
    }

    public void clearAll() {
        getWritableDatabase().delete(TABLE, null, null);
    }
}
