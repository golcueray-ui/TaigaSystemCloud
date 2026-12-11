package tr.taigalabs.cloud;

import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.*;
import java.nio.file.Files;
import java.util.concurrent.ExecutionException;
import javax.swing.*;

public final class DesktopApp {
    private final Comparison comparison = new Comparison();
    private final JButton[] pick = {new JButton("İlk dosyayı seç"), new JButton("İkinci dosyayı seç")};
    private final JTextArea[] details = {new JTextArea(), new JTextArea()};
    private final JLabel result = new JLabel(comparison.result());
    private final Color ink = new Color(0xEFF2FF);
    private final Color accent = new Color(0xAAB5FF);

    private JLabel label(String value, int size, Color color) {
        JLabel text = new JLabel(value);
        text.setFont(new Font(Font.SANS_SERIF, Font.BOLD, size));
        text.setForeground(color);
        return text;
    }

    private JPanel card(int slot) {
        JPanel panel = new JPanel(new BorderLayout(0, 14));
        panel.setBorder(BorderFactory.createEmptyBorder(22, 22, 22, 22));
        panel.setBackground(new Color(0x202535));
        JButton button = pick[slot];
        button.setMnemonic(slot == 0 ? '1' : '2');
        button.addActionListener(event -> choose(slot));
        button.setPreferredSize(new Dimension(180, 42));
        panel.add(button, BorderLayout.SOUTH);
        panel.add(label(slot == 0 ? "01   /   Kaynak" : "02   /   Kopya", 16, accent), BorderLayout.NORTH);
        JTextArea info = details[slot];
        info.setEditable(false);
        info.setLineWrap(true);
        info.setOpaque(false);
        info.setForeground(ink);
        info.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 14));
        info.setText(comparison.details(slot));
        panel.add(info);
        return panel;
    }

    private JPanel content() {
        JPanel root = new JPanel(new BorderLayout(0, 24));
        root.setBackground(new Color(0x11141F));
        root.setBorder(BorderFactory.createEmptyBorder(30, 32, 24, 32));
        JPanel header = new JPanel(new GridLayout(0, 1, 0, 8));
        header.setOpaque(false);
        header.add(label("▲   TaigaSystemCloud", 18, accent));
        header.add(label("Dosya doğrulama", 30, ink));
        header.add(label("SHA-256   ·   Seçilen dosyalar yalnızca okunur.", 14, ink));
        File home = new File(System.getProperty("user.home"));
        header.add(label(System.getProperty("os.name") + "   /   Kullanıcı diski   ·   "
                + Comparison.space(home.getUsableSpace(), home.getTotalSpace()), 14, accent));
        root.add(header, BorderLayout.NORTH);
        JPanel cards = new JPanel(new GridLayout(1, 2, 18, 0));
        cards.setOpaque(false);
        cards.add(card(0));
        cards.add(card(1));
        root.add(cards);
        JPanel bottom = new JPanel(new BorderLayout());
        bottom.setOpaque(false);
        result.setForeground(ink);
        bottom.add(result);
        JButton about = new JButton("Hakkında");
        about.addActionListener(event -> JOptionPane.showMessageDialog(root,
                "TaigaSystemCloud\nDeveloped by TaigaLabs\nPersonal Device Ecosystem"));
        bottom.add(about, BorderLayout.EAST);
        root.add(bottom, BorderLayout.SOUTH);
        return root;
    }

    private void choose(int slot) {
        JFileChooser dialog = new JFileChooser();
        if (dialog.showOpenDialog(pick[slot]) != JFileChooser.APPROVE_OPTION) return;
        File file = dialog.getSelectedFile();
        comparison.set(slot, null);
        for (JButton b : pick) b.setEnabled(false);
        details[slot].setText(file.getName());
        result.setText("SHA-256 hesaplanıyor…");
        new SwingWorker<Fingerprint, Void>() {
            @Override protected Fingerprint doInBackground() throws IOException {
                if (!file.isFile()) throw new IOException();
                try (InputStream input = Files.newInputStream(file.toPath())) {
                    return Fingerprint.read(input);
                }
            }
            @Override protected void done() {
                try {
                    comparison.set(slot, get());
                    details[slot].append("\n" + comparison.details(slot));
                    result.setText(comparison.result());
                } catch (ExecutionException | InterruptedException ex) {
                    result.setText("Dosya okunamadı. Erişim iznini kontrol edin.");
                } finally {
                    for (JButton b : pick) b.setEnabled(true);
                }
            }
        }.execute();
    }

    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            JPanel view = new DesktopApp().content();
            if (args.length == 1 && args[0].equals("--smoke")) {
                view.setSize(900, 540);
                view.addNotify();
                view.validate();
                Graphics2D g = new BufferedImage(900, 540, BufferedImage.TYPE_INT_RGB).createGraphics();
                view.printAll(g);
                g.dispose();
                view.removeNotify();
                System.out.println("PASS desktop render");
                return;
            }
            JFrame frame = new JFrame("TaigaSystemCloud");
            frame.setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
            frame.setContentPane(view);
            frame.setMinimumSize(new Dimension(800, 540));
            frame.setSize(960, 580);
            frame.setLocationRelativeTo(null);
            frame.setVisible(true);
        });
    }
}
