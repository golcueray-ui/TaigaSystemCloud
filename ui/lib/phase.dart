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

class UpdatePanel extends StatefulWidget {
  final Map data;
  const UpdatePanel(this.data, {super.key});
  @override
  State<UpdatePanel> createState() => _UpdatePanelState();
}

class _UpdatePanelState extends State<UpdatePanel>
    with Operations<UpdatePanel> {
  void check() => run(() async {
    final args = <String, dynamic>{};
    for (final item in [
      ('manifest', 'Manifest JSON'),
      ('signature', 'Ed25519 imzası'),
      ('package', 'Paket'),
    ]) {
      if (!mounted ||
          !await details(
            context,
            item.$2,
            const Text('Doğrulanacak dosyayı seçin. Kurulum yapılmaz.'),
            accept: 'Seç',
          ))
        return;
      final picked = await FilePicker.pickFiles();
      if (picked.isEmpty || picked.single.path == null) return;
      args[item.$1] = picked.single.path;
    }
    final result = await command('checkUpdate', args);
    if (mounted)
      await details(
        context,
        'Doğrulandı · ${result["version"]}',
        Text(result['changes']),
      );
  });
  @override
  Widget build(BuildContext context) => ListView(
    padding: const EdgeInsets.all(24),
    children: [
      Text('Taiga Update', style: Theme.of(context).textTheme.headlineSmall),
      ListTile(
        leading: const Icon(Icons.verified_user_outlined),
        title: Text('Mevcut sürüm · ${widget.data["version"]}'),
        subtitle: const Text(
          'Otomatik kontrol ve indirme kapalı. Eş sürümü için Cihazlarım menüsünden bağlantı teşhisini seçin.',
        ),
      ),
      if (widget.data['updateKey'] == true)
        FilledButton(
          onPressed: busy ? null : check,
          child: const Text('Yerel paketin imzasını doğrula'),
        )
      else
        const Text(
          'Bu geliştirme sürümünde yayın anahtarı yapılandırılmadı. Güncelleme kabul edilmez.',
        ),
      status,
    ],
  );
}
