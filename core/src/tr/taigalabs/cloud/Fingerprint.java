package tr.taigalabs.cloud;

import java.io.IOException;
import java.io.InputStream;
import java.io.InterruptedIOException;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

/** Snapshot of the bytes read. The caller owns the stream. */
public final class Fingerprint {
    public final long bytes;
    public final String sha256;

    private Fingerprint(long bytes, byte[] digest) {
        this.bytes = bytes;
        StringBuilder hex = new StringBuilder(64);
        for (byte b : digest) {
            hex.append(Character.forDigit((b & 255) >>> 4, 16));
            hex.append(Character.forDigit(b & 15, 16));
        }
        sha256 = hex.toString();
    }

    public boolean matches(Fingerprint other) {
        return bytes == other.bytes && sha256.equals(other.sha256);
    }

    public static Fingerprint read(InputStream input) throws IOException {
        MessageDigest digest;
        try {
            digest = MessageDigest.getInstance("SHA-256");
        } catch (NoSuchAlgorithmException impossible) {
            throw new AssertionError(impossible);
        }
        byte[] buffer = new byte[128 * 1024];
        long size = 0;
        while (true) {
            if (Thread.currentThread().isInterrupted()) throw new InterruptedIOException();
            int n = input.read(buffer);
            if (n == -1) return new Fingerprint(size, digest.digest());
            if (n == 0) throw new IOException("Okuma ilerlemiyor");
            digest.update(buffer, 0, n);
            size += n;
        }
    }
}
