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

class Downloads extends StatefulWidget {
  final List peers;
  const Downloads(this.peers, {super.key});
  @override
  State<Downloads> createState() => _DownloadsState();
}

class _DownloadsState extends State<Downloads> with Operations<Downloads> {
  final url = TextEditingController(),
      name = TextEditingController(),
      hash = TextEditingController();
  String? target;
  List jobs = [];
  Timer? timer;
  @override
  void initState() {
    super.initState();
    run(load);
  }

  @override
  void dispose() {
    timer?.cancel();
    url.dispose();
    name.dispose();
    hash.dispose();
    super.dispose();
  }

  Future<void> load() async {
    jobs = await command('webList');
    timer?.cancel();
    if (mounted && jobs.any((j) => j['status'] == 'running')) {
      timer = Timer(const Duration(seconds: 1), () {
        if (mounted &&
            WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed)
          run(load);
      });
    }
  }

  Future<void> submit() async {
    if (target != null &&
        target != '' &&
        !await details(
          context,
          'İndirme isteğini gönder?',
          Text(
            'URL, ad ve özet seçili cihaza gönderilir. Gizli bağlantı kullanmayın.\n$target',
          ),
          accept: 'Gönder',
        ))
      return;
    await command('webOffer', {
      'peer': target == '' ? null : target,
      'url': url.text.trim(),
      'name': name.text.trim(),
      'hash': hash.text.trim(),
    });
    url.clear();
    name.clear();
    hash.clear();
    message('Hedefte onay bekliyor');
    await load();
  }

  void control(Map j, String op) => run(() async {
    if (op == 'webRun') {
      if (!await details(
        context,
        'Gelen kutusuna indir?',
        SelectableText(
          "Gönderen · ${j['peer']}\n${j['url']}\n${j['name']}\nBLAKE3 · ${j['hash']}\nKaynağa güveniyorsanız onaylayın. Dosya otomatik açılmaz.",
        ),
        accept: 'İndir',
      ))
        return;
      unawaited(
        command(op, {'id': j['id'], 'confirm': true})
            .then<void>(
              (_) {
                message('Dosya doğrulandı');
              },
              onError: (Object e) {
                message('$e');
              },
            )
            .whenComplete(() {
              if (mounted) run(load);
            }),
      );
      await Future<void>.delayed(const Duration(milliseconds: 300));
    } else {
      await command(op, {'id': j['id']});
    }
    await load();
  });
  @override
  Widget build(BuildContext context) => ListView(
    padding: const EdgeInsets.all(20),
    children: [
      Text('Taiga Download', style: Theme.of(context).textTheme.headlineSmall),
      const Text(
        'Yalnızca doğrudan HTTPS bağlantıları. Bir indirme, en çok 4 MiB/sn hedefi. Kuyruk bu oturuma aittir.',
      ),
      choosePeer(
        widget.peers,
        target,
        (id) => setState(() => target = id),
        local: 'Bu cihaz',
      ),
      for (final item in [
        (url, 'HTTPS adresi'),
        (name, 'Dosya adı'),
        (hash, 'Beklenen BLAKE3 · 64 hane'),
      ])
        TextField(
          controller: item.$1,
          decoration: InputDecoration(labelText: item.$2),
          autocorrect: false,
        ),
      Wrap(
        children: [
          FilledButton(
            onPressed: busy ? null : () => run(submit),
            child: const Text('Onaya gönder'),
          ),
          TextButton(
            onPressed: busy ? null : () => run(load),
            child: const Text('Kuyruğu yenile'),
          ),
        ],
      ),
      status,
      for (final j in jobs)
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(j['name'], style: Theme.of(context).textTheme.titleMedium),
                Text(
                  "${short(j['peer'])} · ${const {'pending': 'Onay bekliyor', 'running': 'İndiriliyor', 'paused': 'Duraklatıldı', 'failed': 'Başarısız', 'done': 'Doğrulandı'}[j['status']]}",
                ),
                if (j['total'] > 0) ...[
                  LinearProgressIndicator(value: j['done'] / j['total']),
                  Text(
                    "${size(j['done'])} / ${size(j['total'])} · ${j['eta'] ?? '—'} sn",
                  ),
                ],
                if (j['error'] != null) Text(j['error']),
                Wrap(
                  children: [
                    if (j['status'] == 'running')
                      TextButton(
                        onPressed: () => control(j, 'webPause'),
                        child: const Text('Duraklat'),
                      )
                    else if (j['status'] != 'done')
                      TextButton(
                        onPressed: () => control(j, 'webRun'),
                        child: const Text('İncele ve başlat'),
                      ),
                    TextButton(
                      onPressed: () => control(j, 'webCancel'),
                      child: Text(
                        j['status'] == 'done' ? 'Kaydı kaldır' : 'İptal',
                      ),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
    ],
  );
}
