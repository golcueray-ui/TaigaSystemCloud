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
      if (Platform.isAndroid) {
        if (!encrypt &&
            !await details(
              context,
              'Şifresiz kopya oluşturulsun mu?',
              const Text(
                'Dosya adı seçicide görünecek. Güvendiğiniz yerel bir klasör seçin. Paylaşılan veya çevrimiçi konumlara kaydetmeyin.',
              ),
              accept: 'Çöz',
            ))
          return;
        if (!mounted) return;
        final bytes = Uint8List.fromList(utf8.encode(secret.text));
        secret.clear();
        repeat.clear();
        try {
          final saved = await const MethodChannel('taiga/platform')
              .invokeMethod<bool>('vaultDocument', {
                'password': bytes,
                'encrypt': encrypt,
              });
          if (saved == true) message('Belge kaydedildi ve doğrulandı.');
        } finally {
          bytes.fillRange(0, bytes.length, 0);
        }
        return;
      }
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
      if (Platform.isAndroid)
        const Text(
          'Önce kaynak belgeyi seçin. İşlem için uygulama alanında bir kopyalık boş yer gerekir. Doğrulamadan sonra yeni hedefi iki dakika içinde seçin.',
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
  String? source;
  void readRelease() => run(() async {
    final id = source;
    if (id == null) return;
    final info = await command('peerUpdate', {'peer': id});
    if (!mounted ||
        !await details(
          context,
          'İmza geçerli · ${info["version"]}',
          SelectableText(
            'Kaynak · $id\nBoyut · ${size(info["bytes"])}\n\n${info["changes"]}\n\nOnaylarsanız paket Gelen kutusu klasörüne alınır. İndirme sonrasında içerik doğrulanır. Kurulum yapılmaz.',
          ),
          accept: 'İndirme kuyruğuna ekle',
        ) ||
        !mounted)
      return;
    final result = await command('peerUpdate', {
      'peer': id,
      'review': info['review'],
      'confirm': true,
    });
    message('Aktarımlar · #${result["job"]} kuyruğa alındı');
  });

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
      if (widget.data['updateKey'] == true) ...[
        FilledButton(
          onPressed: busy ? null : check,
          child: const Text('Yerel paketin imzasını doğrula'),
        ),
        const SizedBox(height: 20),
        Text(
          'Eş cihazdan güncelleme',
          style: Theme.of(context).textTheme.titleMedium,
        ),
        const Text(
          'Yalnızca seçtiğiniz cihazdaki izinli klasörün yayın bilgileri okunur. İndirmeye ayrıca onay verirsiniz.',
        ),
        choosePeer(
          (widget.data['peers'] as List)
              .where((p) => p['support'] != true)
              .toList(),
          source,
          (v) {
            if (!busy) setState(() => source = v);
          },
        ),
        OutlinedButton.icon(
          icon: const Icon(Icons.verified_outlined),
          onPressed:
              busy ||
                  source == null ||
                  !(widget.data['peers'] as List).any(
                    (p) => p['id'] == source && p['support'] != true,
                  )
              ? null
              : readRelease,
          label: const Text('Yayın bilgilerini doğrula'),
        ),
      ] else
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

class AppList extends StatefulWidget {
  final List peers;
  const AppList(this.peers, {super.key});
  @override
  State<AppList> createState() => _AppListState();
}

class _AppListState extends State<AppList> with Operations<AppList> {
  static const channel = MethodChannel('taiga/platform');
  String source = '', target = '', query = '';
  List rows = [];
  final selected = <int>{};
  void manage(String action, String label) => run(() async {
    final id = (await ask(
      context,
      'WinGet paket kimliği · Yayıncı.Uygulama',
    ))?.trim();
    if (id == null || !mounted) return;
    if (!await details(
          context,
          'Paket bilgisi alınsın mı?',
          Text('$id\nWindows, WinGet kaynağını internetten sorgulayacak.'),
          accept: 'İncele',
        ) ||
        !mounted)
      return;
    final report = await command('localPackage', {
      'package': id,
      'action': 'show',
      'confirm': true,
    });
    if (!mounted) return;
    final pass = TextEditingController();
    try {
      final confirmed = await showDialog<bool>(
        context: context,
        builder: (c) => AlertDialog(
          title: Text('$label · $id'),
          content: SizedBox(
            width: 540,
            child: SingleChildScrollView(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  SelectableText(report as String),
                  const Divider(),
                  Text(
                    action == 'uninstall'
                        ? 'Kaldırma sırasında uygulama verileri silinebilir. Yedeğinizi denetleyin.'
                        : 'Yayıncıyı ve lisansı kontrol edin. Kurulum cihazda değişiklik yapabilir.',
                  ),
                  const Text(
                    'Yalnız bu bilgisayarda çalışır. İki dakika içinde onaylayın. Windows ek onay isteyebilir.',
                  ),
                  TextField(
                    controller: pass,
                    obscureText: true,
                    enableSuggestions: false,
                    autocorrect: false,
                    decoration: const InputDecoration(
                      labelText: 'Taiga sahip parolası',
                    ),
                  ),
                ],
              ),
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(c, false),
              child: const Text('Vazgeç'),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(c, true),
              child: Text(label),
            ),
          ],
        ),
      );
      if (confirmed != true || !mounted) return;
      final change = command('localPackage', {
        'package': id,
        'action': action,
        'password': pass.text,
        'confirm': true,
      });
      pass.clear();
      await change;
      rows = [];
      selected.clear();
      message('WinGet işlemi tamamlandı. Güncel listeyi yenileyin.');
    } finally {
      pass.clear();
      pass.dispose();
    }
  });
  void checkUpdates() => run(() async {
    if (!await details(
          context,
          'WinGet güncellemelerini denetle?',
          const Text(
            'Bu bilgisayardaki Windows Uygulama Yükleyicisi internet üzerinden winget kaynağını sorgulayabilir. Sonuç yalnız burada gösterilir. Kurulum yapılmaz.',
          ),
          accept: 'Listele',
        ) ||
        !mounted)
      return;
    final report = await command('localUpdates', {'confirm': true});
    if (mounted)
      await details(
        context,
        'WinGet · kullanılabilir güncellemeler',
        SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: SelectableText(
            report,
            style: const TextStyle(fontFamily: 'monospace'),
          ),
        ),
      );
  });
  void refreshList() => run(() async {
    rows = [];
    selected.clear();
    final result = source.isNotEmpty
        ? await command('apps', {'peer': source})
        : Platform.isAndroid
        ? await channel.invokeMethod('apps')
        : await command('localApps');
    if (result is! List ||
        result.length > 4096 ||
        result.any((r) => r is! Map || r['DisplayName'] is! String))
      throw StateError('Liste okunamadı');
    rows = result;
  });
  void share(bool cancel) => run(() async {
    final list = [
      for (final i in selected)
        {
          'DisplayName': rows[i]['DisplayName'],
          'DisplayVersion': rows[i]['DisplayVersion'] ?? '',
        },
    ];
    if (!cancel &&
        !await details(
          context,
          'Tek kullanımlık uygulama listesi',
          Text(
            '$target\n90 saniye içinde yalnızca bir kez alabilir.\n\n${list.map((r) => r["DisplayName"]).join("\n")}',
          ),
          accept: 'İzin ver',
        ))
      return;
    await command('shareApps', {
      'peer': target,
      'confirm': true,
      'rows': list,
      'cancel': cancel,
    });
    message(
      cancel
          ? 'Bekleyen izin kaldırıldı'
          : 'Seçilen kayıtlar 90 saniye erişime açık',
    );
  });
  @override
  Widget build(BuildContext context) {
    final indices = [
      for (var i = 0; i < rows.length; i++)
        if (rows[i]['DisplayName'].toString().toLowerCase().contains(
          query.toLowerCase(),
        ))
          i,
    ];
    return Column(
      children: [
        Expanded(
          child: ListView.builder(
            padding: const EdgeInsets.all(16),
            itemCount: indices.length + 1,
            itemBuilder: (ctx, k) {
              if (k == 0)
                return Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Taiga Apps',
                      style: Theme.of(context).textTheme.headlineSmall,
                    ),
                    const Text(
                      'Yalnız isteğiniz üzerine listelenir. Uzak cihazın önce seçili kayıtları paylaşması gerekir.',
                    ),
                    choosePeer(widget.peers, source, (v) {
                      if (!busy)
                        setState(() {
                          source = v ?? '';
                          rows = [];
                          selected.clear();
                        });
                    }, local: 'Bu cihaz'),
                    FilledButton.icon(
                      onPressed: busy ? null : refreshList,
                      icon: const Icon(Icons.refresh),
                      label: Text(
                        source.isEmpty
                            ? 'Uygulamaları listele'
                            : 'İzinli listeyi al',
                      ),
                    ),
                    if (Platform.isWindows && source.isEmpty)
                      OutlinedButton.icon(
                        onPressed: busy ? null : checkUpdates,
                        icon: const Icon(Icons.update),
                        label: const Text('WinGet güncellemelerini denetle'),
                      ),
                    if (Platform.isWindows && source.isEmpty)
                      Wrap(
                        spacing: 8,
                        children: [
                          for (final op in const {
                            'install': 'Yükle',
                            'upgrade': 'Güncelle',
                            'uninstall': 'Kaldır',
                          }.entries)
                            OutlinedButton(
                              onPressed: busy
                                  ? null
                                  : () => manage(op.key, op.value),
                              child: Text(op.value),
                            ),
                        ],
                      ),
                    TextField(
                      decoration: const InputDecoration(
                        labelText: 'Uygulama ara',
                      ),
                      onChanged: (v) => setState(() => query = v),
                    ),
                    if (source.isEmpty && widget.peers.isNotEmpty) ...[
                      const Text('Seçili ad ve sürümleri paylaş · en fazla 20'),
                      choosePeer(widget.peers, target, (v) {
                        if (!busy) setState(() => target = v ?? '');
                      }),
                      Wrap(
                        children: [
                          TextButton(
                            onPressed:
                                busy || target.isEmpty || selected.isEmpty
                                ? null
                                : () => share(false),
                            child: Text('Paylaş (${selected.length})'),
                          ),
                          TextButton(
                            onPressed: busy || target.isEmpty
                                ? null
                                : () => share(true),
                            child: const Text('İzni kaldır'),
                          ),
                        ],
                      ),
                    ],
                    status,
                  ],
                );
              final i = indices[k - 1];
              final row = rows[i];
              return ListTile(
                title: Text(row['DisplayName']),
                subtitle: Text('${row["DisplayVersion"] ?? "—"}'),
                leading: source.isEmpty
                    ? Checkbox(
                        value: selected.contains(i),
                        onChanged: busy
                            ? null
                            : (v) => setState(() {
                                if (v == true && selected.length < 20) {
                                  selected.add(i);
                                } else {
                                  selected.remove(i);
                                }
                              }),
                      )
                    : null,
                trailing: source.isEmpty && Platform.isAndroid
                    ? PopupMenuButton<String>(
                        itemBuilder: (_) => const [
                          PopupMenuItem(
                            value: 'appDetails',
                            child: Text('Bilgi ve kaldırma ayarları'),
                          ),
                          PopupMenuItem(
                            value: 'appStore',
                            child: Text('Play Store’da aç'),
                          ),
                        ],
                        onSelected: (op) => run(() async {
                          if (await channel.invokeMethod(op, {
                                'package': row['package'],
                              }) !=
                              true)
                            throw StateError(
                              'Android ayarları veya mağaza açılamadı.',
                            );
                        }),
                      )
                    : null,
              );
            },
          ),
        ),
      ],
    );
  }
}
