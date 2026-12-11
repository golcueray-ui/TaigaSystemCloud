package tr.taigalabs.cloud;

import java.util.Locale;

/** Session only. No paths, file data or hashes are persisted. */
public final class Comparison {
    private final Fingerprint[] files = new Fingerprint[2];

    public void set(int slot, Fingerprint value) {
        files[slot] = value;
    }

    public String details(int slot) {
        Fingerprint file = files[slot];
        if (file == null) return "Dosya seçilmedi";
        return String.format(Locale.forLanguageTag("tr-TR"), "%,d bayt%n%s", file.bytes, file.sha256);
    }

    public String result() {
        if (files[0] == null || files[1] == null) return "Karşılaştırmak için iki dosya seçin.";
        return files[0].matches(files[1]) ? "İçerikler eşleşiyor." : "İçerikler farklı.";
    }

    public static String space(long free, long total) {
        if (total <= 0 || free < 0 || free > total) return "Kapasite bilinmiyor";
        return String.format(Locale.forLanguageTag("tr-TR"), "%.2f GiB boş  /  %.2f GiB",
                free / 1073741824.0, total / 1073741824.0);
    }
}
