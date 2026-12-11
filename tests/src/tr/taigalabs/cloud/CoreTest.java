package tr.taigalabs.cloud;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.Random;

public final class CoreTest {
    private static void check(boolean ok, String test) {
        if (!ok) throw new AssertionError(test);
        System.out.println("PASS " + test);
    }

    public static void main(String[] args) throws Exception {
        Fingerprint empty = Fingerprint.read(InputStream.nullInputStream());
        check(empty.bytes == 0 && empty.sha256.equals(
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"), "empty");
        byte[] abc = "abc".getBytes(StandardCharsets.UTF_8);
        Fingerprint a = Fingerprint.read(new ByteArrayInputStream(abc));
        check(a.bytes == 3 && a.sha256.equals(
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"), "abc");
        byte[] data = new byte[1024 * 1024 + 9];
        new Random(17).nextBytes(data);
        Fingerprint many = Fingerprint.read(new ByteArrayInputStream(data) {
            @Override public int read(byte[] buf, int off, int len) {
                return super.read(buf, off, Math.min(len, 97));
            }
        });
        check(many.bytes == data.length && many.sha256.equals(
                HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(data))), "short reads");
        Comparison c = new Comparison();
        c.set(0, a);
        c.set(1, Fingerprint.read(new ByteArrayInputStream(abc)));
        check(c.result().equals("İçerikler eşleşiyor."), "equal");
        abc[2]++;
        c.set(1, Fingerprint.read(new ByteArrayInputStream(abc)));
        check(c.result().equals("İçerikler farklı."), "one byte mutation");
        c.set(1, null);
        check(c.result().contains("seçin"), "invalidate stale result");
        check(Comparison.space(1L << 30, 3L << 30).equals("1,00 GiB boş  /  3,00 GiB"), "capacity");
        check(Comparison.space(0, 0).contains("bilinmiyor"), "unknown capacity");
        try {
            Fingerprint.read(new InputStream() {
                @Override public int read() throws IOException { throw new IOException("disk"); }
            });
            throw new AssertionError("read failure ignored");
        } catch (IOException expected) {
            check("disk".equals(expected.getMessage()), "read failure");
        }
        Thread.currentThread().interrupt();
        try {
            Fingerprint.read(new ByteArrayInputStream(data));
            throw new AssertionError("interrupt ignored");
        } catch (InterruptedIOException expected) {
            check(Thread.interrupted(), "cancellation");
        }
    }
}
