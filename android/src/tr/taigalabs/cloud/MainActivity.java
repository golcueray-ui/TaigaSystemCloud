package tr.taigalabs.cloud;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.StatFs;
import android.view.View;
import android.widget.*;
import java.io.IOException;
import java.io.InputStream;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import tr.taigalabs.cloud.debug.R;

public final class MainActivity extends Activity {
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private final Comparison comparison = new Comparison();
    private final Button[] pick = new Button[2];
    private final TextView[] details = new TextView[2];
    private TextView result;

    private int dp(int n) {
        return Math.round(n * getResources().getDisplayMetrics().density);
    }

    private TextView line(LinearLayout parent, String value, int size, boolean bold) {
        TextView text = new TextView(this);
        text.setText(value);
        text.setTextSize(size);
        text.setPadding(0, dp(5), 0, dp(5));
        if (bold) text.setTypeface(Typeface.DEFAULT_BOLD);
        parent.addView(text);
        return text;
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        ScrollView scroll = new ScrollView(this);
        scroll.setOnApplyWindowInsetsListener((view, insets) -> {
            view.setPadding(insets.getSystemWindowInsetLeft(), insets.getSystemWindowInsetTop(),
                    insets.getSystemWindowInsetRight(), insets.getSystemWindowInsetBottom());
            return insets;
        });
        LinearLayout body = new LinearLayout(this);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setPadding(dp(22), dp(24), dp(22), dp(24));
        scroll.addView(body);
        TextView brand = line(body, "TaigaSystemCloud", 18, true);
        brand.setCompoundDrawablesWithIntrinsicBounds(R.drawable.taiga, 0, 0, 0);
        brand.setCompoundDrawablePadding(dp(12));
        brand.setGravity(android.view.Gravity.CENTER_VERTICAL);
        line(body, "Dosya doğrulama", 28, true);
        line(body, "SHA-256  ·  Seçilen dosyalar yalnızca okunur.", 15, false);
        StatFs fs = new StatFs(getFilesDir().getAbsolutePath());
        line(body, Build.MODEL + "  /  Android " + Build.VERSION.RELEASE + "\nUygulama diski  ·  "
                + Comparison.space(fs.getAvailableBytes(), fs.getTotalBytes()), 14, false);
        card(body, 0);
        card(body, 1);
        result = line(body, comparison.result(), 16, true);
        result.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        Button about = new Button(this, null, android.R.attr.borderlessButtonStyle);
        about.setText("Hakkında");
        about.setOnClickListener(v -> new AlertDialog.Builder(this).setTitle("TaigaSystemCloud")
                .setMessage("Developed by TaigaLabs\nPersonal Device Ecosystem")
                .setPositiveButton("Kapat", null).show());
        body.addView(about);
        setContentView(scroll);
    }

    private void card(LinearLayout body, int slot) {
        LinearLayout panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(16), dp(12), dp(16), dp(12));
        GradientDrawable surface = new GradientDrawable();
        surface.setColor(getColor(R.color.surface));
        surface.setCornerRadius(dp(18));
        panel.setBackground(surface);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
        params.setMargins(0, dp(12), 0, dp(8));
        body.addView(panel, params);
        line(panel, slot == 0 ? "01   /   Kaynak" : "02   /   Kopya", 17, true)
                .setTextColor(getColor(R.color.accent));
        details[slot] = line(panel, comparison.details(slot), 14, false);
        details[slot].setTypeface(Typeface.MONOSPACE);
        details[slot].setTextIsSelectable(true);
        Button button = new Button(this);
        button.setText(slot == 0 ? "İlk dosyayı seç" : "İkinci dosyayı seç");
        button.setAllCaps(false);
        button.setOnClickListener(v -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*").putExtra(Intent.EXTRA_LOCAL_ONLY, true);
            try {
                startActivityForResult(intent, slot);
            } catch (android.content.ActivityNotFoundException ex) {
                result.setText("Sistem dosya seçicisi bulunamadı.");
            }
        });
        panel.addView(button);
        pick[slot] = button;
    }

    @Override protected void onActivityResult(int slot, int code, Intent data) {
        super.onActivityResult(slot, code, data);
        if (code != RESULT_OK || data == null || slot < 0 || slot > 1) return;
        Uri uri = data.getData();
        if (uri == null || !"content".equals(uri.getScheme())) return;
        for (Button button : pick) button.setEnabled(false);
        comparison.set(slot, null);
        details[slot].setText("SHA-256 hesaplanıyor…");
        result.setText("");
        worker.execute(() -> {
            try (InputStream input = getContentResolver().openInputStream(uri)) {
                if (input == null) throw new IOException();
                Fingerprint value = Fingerprint.read(input);
                runOnUiThread(() -> finishRead(slot, value));
            } catch (IOException | RuntimeException ex) {
                runOnUiThread(() -> finishRead(slot, null));
            }
        });
    }

    private void finishRead(int slot, Fingerprint value) {
        if (isDestroyed() || isFinishing()) return;
        comparison.set(slot, value);
        details[slot].setText(comparison.details(slot));
        result.setText(value == null ? "Dosya okunamadı. Erişim iznini kontrol edin." : comparison.result());
        for (Button button : pick) button.setEnabled(true);
    }

    @Override protected void onDestroy() {
        worker.shutdownNow();
        super.onDestroy();
    }
}
