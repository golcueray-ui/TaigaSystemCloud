part of 'main.dart';

class PersonalVault extends StatefulWidget {
  const PersonalVault({super.key});
  @override
  State<PersonalVault> createState() => _PersonalVaultState();
}

class _PersonalVaultState extends State<PersonalVault>
    with Operations<PersonalVault> {
  final secret = TextEditingController();
  final repeat = TextEditingController();
  bool encrypt = true;

  @override
  void dispose() {
    secret.dispose();
    repeat.dispose();
    super.dispose();
  }

  void process() => run(() async {
    try {
      if (secret.text.trim().runes.length < 16)
        throw StateError('En az 16 karakter gerekli.');
      if (encrypt && repeat.text != secret.text)
        throw StateError('Parolalar eşleşmiyor.');
      final picked = await FilePicker.pickFiles();
      if (picked.isEmpty || !mounted) return;
      final source = picked.single.path;
      if (source == null) throw StateError('Dosya yolu alınamadı.');
      final folder = await FilePicker.getDirectoryPath();
      if (folder == null || !mounted) return;
      if (!encrypt &&
          !await details(
            context,
            'Açık kopya oluşturulsun mu?',
            Text(
              'Hedefi paylaşılmayan bir klasörden seçin. Açık dosya burada kalacak.\n$folder',
            ),
            accept: 'Çöz',
          ))
        return;
      if (!mounted) return;
      final job = command('vault', {
        'password': secret.text,
        'action': encrypt ? 'seal' : 'open',
        'source': source,
        'directory': folder,
        'confirm': true,
      });
      secret.clear();
      repeat.clear();
      final name = await job;
      message('Kaydedildi · $name');
    } finally {
      if (mounted) {
        secret.clear();
        repeat.clear();
      }
    }
  });
  @override
  Widget build(BuildContext context) => ListView(
    padding: const EdgeInsets.all(24),
    children: [
      Text('Taiga Vault', style: Theme.of(context).textTheme.headlineSmall),
      const SizedBox(height: 16),
      const Text(
        'Her dosya ayrı şifrelenir. Kaynak silinmez. Parolanızı kaybederseniz yönetici kodu dahil hiçbir yöntemle dosyayı kurtaramazsınız.',
      ),
      SwitchListTile(
        title: Text(encrypt ? 'Şifreli kopya oluştur' : 'Şifreli dosyayı çöz'),
        value: encrypt,
        onChanged: busy
            ? null
            : (v) => setState(() {
                encrypt = v;
                repeat.clear();
                secret.clear();
              }),
      ),
      for (final c in [secret, if (encrypt) repeat])
        TextField(
          controller: c,
          enabled: !busy,
          obscureText: true,
          enableSuggestions: false,
          autocorrect: false,
          decoration: InputDecoration(
            labelText: c == secret
                ? 'Kasa parolası · 16+ karakter'
                : 'Parolayı doğrula',
          ),
        ),
      const SizedBox(height: 16),
      FilledButton.icon(
        onPressed: busy ? null : process,
        icon: Icon(encrypt ? Icons.lock : Icons.lock_open),
        label: const Text('Dosya ve hedef seç'),
      ),
      status,
    ],
  );
}
