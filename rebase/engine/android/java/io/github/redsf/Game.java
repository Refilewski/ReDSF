package io.github.redsf;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.Intent;
import android.os.Bundle;
import android.view.View;
import android.widget.Toast;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Arrays;

/** The window of the program on a phone. Everything else is in libredsf.so; here is only what Android does not let a library do: hide its bars, ask a question, leave. */
public class Game extends NativeActivity {
    private volatile boolean waits, yes;

    @Override public void onWindowFocusChanged(boolean on) {
        super.onWindowFocusChanged(on);
        if (on) getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    /** Called by system/android.rs from the thread of the game, which asks `waits` until there is an answer. */
    public boolean ask(final String text, final boolean question) {
        yes = false; waits = true;
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed()) { waits = false; return; }
            AlertDialog.Builder b = new AlertDialog.Builder(this).setTitle("ReDSF").setMessage(text).setPositiveButton(question ? android.R.string.yes : android.R.string.ok, (d, w) -> yes = true).setOnDismissListener(d -> waits = false);
            if (question) b.setNegativeButton(android.R.string.no, null); else b.setNeutralButton("Log", (d, w) -> share());
            b.show();
        });
        return true;
    }
    public boolean waits() { return waits; }
    public boolean said() { return yes; }

    /** The newest log as a text for another app. Android lets nobody else look into the folder of an app, except a computer on the cable. */
    private void share() {
        try {
            File[] all = new File(getExternalFilesDir(null), "logs").listFiles(); if (all == null || all.length == 0) return; Arrays.sort(all); byte[] b = Files.readAllBytes(all[all.length - 1].toPath()); int most = 200_000; String text = new String(b, Math.max(0, b.length - most), Math.min(b.length, most), StandardCharsets.UTF_8);
            startActivity(Intent.createChooser(new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text), null));
        } catch (IOException e) { Toast.makeText(this, e.toString(), Toast.LENGTH_LONG).show(); }
    }

    /** The last thing: the program ends itself right after it. */
    public boolean leave() { runOnUiThread(this::finishAndRemoveTask); return true; }

    /** A window that is made anew needs a program that starts anew: the engine opens the graphics card once. */
    @Override protected void onDestroy() { android.os.Process.killProcess(android.os.Process.myPid()); super.onDestroy(); }

    @Override protected void onCreate(Bundle b) { super.onCreate(null); }
}
