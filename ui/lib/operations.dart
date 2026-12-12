part of 'main.dart';

final tabs = [
  ('Ana sayfa', Icons.dashboard_rounded),
  ('Cihazlarım', Icons.devices),
  ('Dosyalar', Icons.folder_open),
  ('Aktarımlar', Icons.swap_vert),
  ('Kişisel Cloud', Icons.cloud_outlined),
  ('Yedek ve kurtarma', Icons.restore),
  ('Bildirimler', Icons.notifications_outlined),
  ('Güvenlik', Icons.shield_outlined),
  ('Ayarlar', Icons.tune),
  ('Hakkında', Icons.landscape_rounded),
  ('Senkronizasyon', Icons.sync),
  ('Otomasyon', Icons.schedule),
  ('Uzaktan erişim', Icons.screen_share_outlined),
  ('Taiga Vault', Icons.lock_outline),
  ('Taiga Update', Icons.system_update),
  ('Taiga Download', Icons.download_outlined),
  ('Taiga Apps', Icons.apps),
  ('Ortak pano', Icons.content_paste),
  ('Medya kontrolü', Icons.tune_rounded),
  ('Yeni cihaza taşı', Icons.drive_file_move_outline),
  ('Cihaz sağlığı', Icons.monitor_heart_outlined),
];
Widget tools(int i, Map state, String? peer, VoidCallback theme) {
  final List peers = state['peers'];
  final List notes = state['notes'];
  final transfer = state['transfer'];
  if (i == 20)
    return HealthRoom(peers.where((p) => p['support'] != true).toList());
  if (i == 19)
    return MigrationRoom(peers.where((p) => p['support'] != true).toList());
  if (i == 18) return MediaDeck(state);
  if (i == 17)
    return ClipRoom(peers.where((p) => p["support"] != true).toList());
  if (i == 16)
    return AppList(peers.where((p) => p['support'] != true).toList());
  if (i == 15)
    return Downloads(peers.where((p) => p["support"] != true).toList());
  if (i == 14) return UpdatePanel(state);
  if (i == 13) return const PersonalVault();
  if (i == 12) return ScreenRoom(peers, state["viewer"]);
  if (i == 10 || i == 11) return Rules(peers, i == 11);
  if (i == 2) return Explorer(peers, peer);
  if (i == 3) return Transfers(transfer);
  if (i == 4) return Cloud(peers.where((p) => p['support'] != true).toList());
  if (i == 5 && state['restic'] == true) return const Recovery();
  return ListView(
    padding: const EdgeInsets.all(20),
    children: [
      Text(
        tabs[i].$1,
        style: const TextStyle(fontSize: 24, fontWeight: FontWeight.bold),
      ),
      const SizedBox(height: 18),
      if (i == 5)
        const Text(
          'Bu kurulumda Restic motoru yok. Yedek alınmadı. Format öncesinde ayrı fiziksel depolama, çevrimdışı anahtar ve doğrulanmış geri yükleme gereklidir.',
        ),
      if (i == 6) ...[
        if (Platform.isAndroid)
          PhoneRoom(
            peers.where((p) => p['support'] != true).toList(),
            state['phoneDraft'],
          ),
        const Text(
          'İşlem sonuçları ve izinli Taiga iletileri. Sistem bildirim metinleri aktarılmaz. Son 50 kayıt oturum boyunca tutulur.',
        ),
        if (notes.isNotEmpty)
          Wrap(
            children: [
              TextButton(
                onPressed: () => command('readNotes'),
                child: const Text('Tümünü okundu işaretle'),
              ),
              Builder(
                builder: (ctx) => TextButton(
                  onPressed: () async {
                    if (await details(
                      ctx,
                      'Bildirimleri temizle?',
                      const Text('Bu oturumun bildirim geçmişi kaldırılır.'),
                      accept: 'Temizle',
                    ))
                      await command('clearNotes');
                  },
                  child: const Text('Temizle'),
                ),
              ),
            ],
          ),
        if (notes.isEmpty) const Text('Bu oturumda bildirim yok.'),
        for (final n in notes.reversed)
          Card(
            child: ListTile(
              leading: Icon(
                n['read'] == true
                    ? Icons.drafts_outlined
                    : Icons.mark_email_unread_outlined,
              ),
              title: SelectableText(n['text']),
              trailing: IconButton(
                tooltip: 'Panoya kopyala',
                icon: const Icon(Icons.copy),
                onPressed: () =>
                    Clipboard.setData(ClipboardData(text: n['text'])),
              ),
              subtitle: Text(
                "${n['kind']} · ${short(n['id'])} · ${stamp(n['at'])}",
              ),
            ),
          ),
      ],
      if (i == 7) ...[
        const Text(
          'İzinler bu oturumla sınırlı. Cihazlarım menüsünden değiştirebilir veya güveni iptal edebilirsiniz.',
        ),
        for (final p in peers)
          Card(
            child: ListTile(
              title: SelectableText(p['id']),
              subtitle: Text(
                [
                  if (p['edit']) 'Düzenleme' else if (p['sharing']) 'Okuma',
                  if (p['mirror']) 'Eşitleme',
                  if (p['cloud']) 'Cloud',
                  if (p['delegate'] == true) 'Kopya başlatma',
                  if (p['notes']) 'İleti',
                  if (p['phone'] == true) 'Telefon taslağı',
                  if (p['alerts'] == true) 'Bildirim özeti',
                  if (p['ring'] == true) 'Çaldırma',
                  if (p['info']) 'Sistem bilgisi',
                  'Şifreli bağlantı',
                ].join(' · '),
              ),
            ),
          ),
      ],
      if (i == 8) ...[
        if (Platform.isWindows)
          Builder(
            builder: (ctx) => ListTile(
              leading: const Icon(Icons.apps),
              title: const Text('Windows program listesini kaydet'),
              subtitle: const Text(
                'Kayıt defterindeki program adları, sürümler ve yayıncılar. Yedeklenecek bir klasör seçin.',
              ),
              onTap: () async {
                final messenger = ScaffoldMessenger.of(ctx);
                try {
                  if (!await details(
                    ctx,
                    'Program listesini dışa aktar?',
                    const Text(
                      'Seçilen klasöre şifrelenmemiş JSON kaydı yazılır. Programlar yeniden kurulmaz.',
                    ),
                    accept: 'Klasör seç',
                  ))
                    return;
                  final path = await FilePicker.getDirectoryPath();
                  if (path == null) return;
                  final v = await command('inventory', {
                    'directory': path,
                    'confirm': true,
                  });
                  messenger.showSnackBar(
                    SnackBar(content: Text("${v['count']} program kaydedildi")),
                  );
                } catch (e) {
                  messenger.showSnackBar(SnackBar(content: Text('$e')));
                }
              },
            ),
          ),

        ListTile(
          title: const Text('Açık / koyu tema'),
          trailing: const Icon(Icons.contrast),
          onTap: theme,
        ),
        ListTile(
          title: Text(
            state['relay'] ? 'Özel relay etkin' : 'Yalnızca yerel ağ',
          ),
          subtitle: const Text('Bağlantı türünü başlatırken seçebilirsiniz.'),
        ),
      ],
      if (i == 9)
        const Card(
          child: Padding(
            padding: EdgeInsets.all(24),
            child: SelectableText(
              'TaigaSystemCloud\nDeveloped by TaigaLabs\nPersonal Device Ecosystem\n\n0.6.1-dev',
            ),
          ),
        ),
    ],
  );
}

class Transfers extends StatefulWidget {
  final Map? transfer;
  const Transfers(this.transfer, {super.key});
  @override
  State<Transfers> createState() => _TransfersState();
}

class _TransfersState extends State<Transfers> with Operations<Transfers> {
  static const labels = {
    'waiting': 'Bekliyor',
    'running': 'İndiriliyor',
    'paused': 'Duraklatıldı',
    'done': 'Doğrulandı',
    'failed': 'Başarısız',
    'cancelled': 'İptal edildi',
  };
  List rows = [];
  Timer? timer;
  @override
  void initState() {
    super.initState();
    run(load);
    timer = Timer.periodic(const Duration(seconds: 3), (_) {
      if (WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed)
        run(load);
    });
  }

  Future<void> load() async {
    rows = await command('jobs');
  }

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final t = widget.transfer;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(
          'Aktarım kuyruğu',
          style: Theme.of(context).textTheme.headlineSmall,
        ),
        status,
        if (t != null) ...[
          Text(
            "${t['name']} · ${size(t['done'])} / ${size(t['bytes'])} · ${size(t['speed'])}/sn · ${t['eta'] ?? '—'} sn",
          ),
          const LinearProgressIndicator(),
        ],
        if (rows.isEmpty && !busy) const Text('Henüz aktarım yok.'),
        for (final j in rows.reversed)
          Card(
            child: ListTile(
              title: Text(j['name']),
              subtitle: Text(
                "${short(j['peer'])} · ${labels[j['status']]} · ${stamp(j['updated'])}\n${j['error'] ?? j['path']}",
              ),
              trailing: j['source'] == 'mirrorGet' && j['status'] == 'done'
                  ? IconButton(
                      tooltip: 'Sürümü farklı adla kaydet',
                      icon: Icon(
                        j['error'] == null
                            ? Icons.save_alt
                            : Icons.warning_amber,
                      ),
                      onPressed: () => run(() async {
                        final dest = await ask(
                          context,
                          'Çalışma alanındaki yeni yol',
                          j['path'],
                        );
                        if (dest == null) return;
                        await command('saveVersion', {
                          'id': j['id'],
                          'dest': dest,
                        });
                        message('Sürüm çalışma alanına kaydedildi');
                      }),
                    )
                  : ['done', 'cancelled'].contains(j['status'])
                  ? null
                  : PopupMenuButton<String>(
                      onSelected: (op) => run(() async {
                        await command(op, {'id': j['id']});
                        await load();
                      }),
                      itemBuilder: (_) => [
                        if (['paused', 'failed'].contains(j['status']))
                          const PopupMenuItem(
                            value: 'resume',
                            child: Text('Sürdür'),
                          )
                        else
                          const PopupMenuItem(
                            value: 'pause',
                            child: Text('Duraklat'),
                          ),
                        const PopupMenuItem(
                          value: 'cancel',
                          child: Text('İptal et'),
                        ),
                      ],
                    ),
            ),
          ),
      ],
    );
  }
}

class Cloud extends StatefulWidget {
  final List peers;
  const Cloud(this.peers, {super.key});
  @override
  State<Cloud> createState() => _CloudState();
}

class _CloudState extends State<Cloud> with Operations<Cloud> {
  String peer = '', query = '';
  Map? data;
  @override
  void initState() {
    super.initState();
    run(load);
  }

  String mode = 'all', applied = '';
  Future<void> load() async {
    data = null;
    applied = query.trim();
    await page(0);
  }

  Future<void> page(int offset) async {
    final result = await command('cloudList', {
      if (peer.isNotEmpty) 'peer': peer,
      'offset': offset,
      'mode': mode,
      'query': applied,
      if (data?['snapshot'] != null) 'snapshot': data!['snapshot'],
    });
    if (mode != 'all' && result['analysis'] == null)
      throw StateError('Bu filtre için hedef uygulamayı güncelleyin.');
    data = result;
  }

  void upload() => run(() async {
    final files = await FilePicker.pickFiles(allowMultiple: true);
    for (final f in files) {
      await command('cloudPut', {
        if (peer.isNotEmpty) 'peer': peer,
        'path': f.path,
      });
    }
    await load();
  });
  void download(Map r) => run(() async {
    final name = await ask(context, 'Gelen kutusundaki ad', r['name']);
    if (name == null) return;
    if (peer.isEmpty) {
      await command('cloudSave', {
        'hash': r['hash'],
        'name': r['name'],
        'dest': name,
      });
      message('Doğrulanan kopya Gelenler klasöründe');
      return;
    }
    await command('enqueue', {
      'cloud': true,
      'peer': peer,
      'path': r['hash'],
      'name': name,
    });
    message('Sürüm kuyruğa eklendi');
  });
  void replicate(Map row) => run(() async {
    final target = await showDialog<String>(
      context: context,
      builder: (c) => SimpleDialog(
        title: const Text('Kopya için hedef seçin'),
        children: [
          for (final p in widget.peers)
            if (p['id'] != peer && p['online'] == true)
              SimpleDialogOption(
                onPressed: () => Navigator.pop(c, p['id']),
                child: Text(short(p['id'])),
              ),
        ],
      ),
    );
    if (target == null || !mounted) return;
    if (!await details(
      context,
      'Sürümü doğrudan gönder?',
      Text(
        "${row['name']} · v${row['version']}\nKaynak · ${peer.isEmpty ? 'Bu cihaz' : peer}\nHedef · $target\nHedefin kaynak cihaza Cloud izni vermesi gerekir. Uzak kaynakta ayrıca kopya başlatma izni gerekir.",
      ),
      accept: 'Gönder',
    ))
      return;
    final result = await command('cloudCopy', {
      if (peer.isNotEmpty) 'peer': peer,
      'target': target,
      'name': row['name'],
      'hash': row['hash'],
    });
    if (result['hash'] != row['hash']) throw StateError('İçerik doğrulanamadı');
    message('Hedef cihaz kopyayı doğruladı');
  });
  @override
  Widget build(BuildContext context) {
    final List items = data?['items'] ?? [];
    final Map? summary = data?['analysis'];
    final int offset = data?['offset'] ?? 0, limit = data?['limit'] ?? 100;
    return ListView(
      padding: const EdgeInsets.all(18),
      children: [
        Text('Kişisel Cloud', style: Theme.of(context).textTheme.headlineSmall),
        choosePeer(
          widget.peers,
          peer,
          (v) => run(() async {
            peer = v!;
            await load();
          }),
          local: 'Bu cihazdaki depo',
        ),
        Row(
          children: [
            Expanded(
              child: Text(
                data == null
                    ? 'Depo bilgisi yok'
                    : "${size(data!['free'])} boş / ${size(data!['total'])}",
              ),
            ),
            IconButton(
              onPressed: () => run(load),
              icon: const Icon(Icons.refresh),
            ),
            if (data != null)
              IconButton(
                tooltip: 'Yükle',
                onPressed: upload,
                icon: const Icon(Icons.cloud_upload_outlined),
              ),
          ],
        ),
        status,
        TextField(
          enabled: !busy,
          maxLength: 200,
          textInputAction: TextInputAction.search,
          decoration: InputDecoration(
            labelText: 'Ad veya kategori ara',
            suffixIcon: IconButton(
              icon: const Icon(Icons.search),
              tooltip: 'Ara',
              onPressed: busy ? null : () => run(load),
            ),
          ),
          onChanged: (v) => query = v,
          onSubmitted: (_) => run(load),
        ),
        Wrap(
          spacing: 8,
          children: [
            for (final entry in const {
              'all': 'Tüm sürümler',
              'current': 'Güncel',
              'largest': 'En büyükler',
              'duplicates': 'Aynı içerikler',
            }.entries)
              ChoiceChip(
                label: Text(entry.value),
                selected: mode == entry.key,
                onSelected: busy
                    ? null
                    : (_) => run(() async {
                        mode = entry.key;
                        await load();
                      }),
              ),
          ],
        ),
        if (summary != null) ...[
          Card(
            child: ExpansionTile(
              title: Text(
                "${summary['files']} güncel dosya · ${size(summary['logical'])}",
              ),
              subtitle: Text(
                "Tekil içerik ${size(summary['unique'])} · Tasarruf ${size(summary['saved'])}",
              ),
              children: [
                ListTile(
                  title: const Text('Yalnız eski sürümlere ait'),
                  trailing: Text(size(summary['historic'])),
                ),
                for (final e in (summary['categories'] as Map).entries)
                  ListTile(title: Text(e.key), trailing: Text(size(e.value))),
                const Padding(
                  padding: EdgeInsets.all(16),
                  child: Text(
                    'Özet tüm Cloud dizinini kapsar. Kategoriler güncel adlara göredir. İçerik boyutları disk üzerindeki fiziksel alanla farklılık gösterebilir.',
                  ),
                ),
              ],
            ),
          ),
          Row(
            children: [
              IconButton(
                tooltip: 'Önceki sayfa',
                icon: const Icon(Icons.chevron_left),
                onPressed: busy || offset == 0
                    ? null
                    : () => run(() => page(offset - limit)),
              ),
              Expanded(
                child: Text(
                  items.isEmpty
                      ? 'Eşleşme yok'
                      : "${offset + 1}–${offset + items.length} / ${data!['matches']} sonuç",
                  textAlign: TextAlign.center,
                ),
              ),
              IconButton(
                tooltip: 'Sonraki sayfa',
                icon: const Icon(Icons.chevron_right),
                onPressed: busy || offset + items.length >= data!['matches']
                    ? null
                    : () => run(() => page(offset + limit)),
              ),
            ],
          ),
        ],
        for (final r in items)
          if (summary != null ||
              "${r['name']} ${r['category']}".toLowerCase().contains(
                applied.toLowerCase(),
              ))
            Card(
              child: ListTile(
                title: Text("${r['name']} · v${r['version']}"),
                subtitle: Text(
                  "${r['category']} · ${size(r['bytes'])} · ${stamp(r['at'])}${(r['copies'] ?? 0) > 1 && r['current'] == true ? ' · Aynı içerik ×${r['copies']}' : ''}",
                ),
                trailing: PopupMenuButton<String>(
                  onSelected: (op) => op == 'save' ? download(r) : replicate(r),
                  itemBuilder: (_) => [
                    const PopupMenuItem(
                      value: 'save',
                      child: Text('Gelenlere kaydet'),
                    ),
                    if (widget.peers.any(
                      (p) => p['id'] != peer && p['online'] == true,
                    ))
                      const PopupMenuItem(
                        value: 'copy',
                        child: Text('Başka depoya kopyala'),
                      ),
                  ],
                ),
              ),
            ),
      ],
    );
  }
}

class Recovery extends StatefulWidget {
  const Recovery({super.key});
  @override
  State<Recovery> createState() => _RecoveryState();
}

class _RecoveryState extends State<Recovery> with Operations<Recovery> {
  final fields = <String, String>{};

  String? selectedVersion;
  List versions = [], suggested = [];
  String result = '';
  @override
  void initState() {
    super.initState();
    run(() async {
      suggested = await command('suggested');
    });
  }

  Widget folder(String key, String title) => ListTile(
    title: Text(title),
    subtitle: Text(fields[key] ?? 'Klasör seçin'),
    trailing: const Icon(Icons.folder_open),
    onTap: () => run(() async {
      final v = await FilePicker.getDirectoryPath();
      if (v != null) {
        fields[key] = v;
        if (key != 'destination') {
          fields.remove('include');
          selectedVersion = null;
          versions = [];
        }
        result = '';
      }
    }),
  );
  void browse(String id) => run(() async {
    String path = '/';
    while (mounted) {
      final List rows = await command('recovery', {
        ...fields,
        'snapshot': id,
        'action': 'browse',
        'folder': path,
      });
      if (!mounted) return;
      final choice = await showDialog<Map>(
        context: context,
        builder: (c) => AlertDialog(
          title: Text(path),
          content: SizedBox(
            width: 500,
            height: 380,
            child: ListView.builder(
              itemCount: rows.length,
              itemBuilder: (_, i) {
                final row = rows[i];
                final folder = row['folder'] == true;
                return ListTile(
                  leading: Icon(
                    folder ? Icons.folder : Icons.description_outlined,
                  ),
                  title: Text(row['path'].toString().split('/').last),
                  subtitle: folder ? null : Text(size(row['bytes'])),
                  onTap: () => Navigator.pop(c, row),
                );
              },
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(c),
              child: const Text('Vazgeç'),
            ),
            if (path != '/')
              TextButton(
                onPressed: () => Navigator.pop(c, {
                  'folder': true,
                  'path': path.substring(0, path.lastIndexOf('/')),
                }),
                child: const Text('Üst klasör'),
              ),
            if (path != '/')
              FilledButton(
                onPressed: () =>
                    Navigator.pop(c, {'folder': false, 'path': path}),
                child: const Text('Bu klasörü seç'),
              ),
          ],
        ),
      );
      if (choice == null) return;
      path = choice['path'];
      if (path.isEmpty) path = '/';
      if (choice['folder'] != true) {
        fields['include'] = path;
        selectedVersion = id;
        return;
      }
    }
  });
  void execute(String op, [String? id]) => run(() async {
    if (op == 'backup') {
      final assessment = await command('recovery', {
        ...fields,
        'action': 'inspect',
      });
      if (!mounted) return;
      final bytes = assessment['fileBytes'] as int?;
      final free = assessment['free'] as int?;
      final space = bytes == null ? '' : '\nDosya · ${size(bytes)}';
      final risk = free != null && bytes != null && bytes > free
          ? '\nBoş alan dosyadan küçük. Sıkıştırma ve tekilleştirme yeterli olmayabilir.'
          : '';
      final warning = assessment['sameDisk'] == true
          ? 'Kaynak ile depo aynı fiziksel diskte. Disk kaybı halinde ikisi birlikte kaybolabilir.'
          : assessment['sameDisk'] == null
          ? 'Fiziksel diskler doğrulanamadı.'
          : 'Ayrı disk numaraları tespit edildi.';
      if (!await details(
        context,
        'Yedekleme ön kontrolü',
        Text(
          "$warning\nAnahtar · ${assessment['sameKeyDisk'] == true ? 'Kaynakla aynı diskte!' : 'Ayrı çevrimdışı kopyayı kontrol edin.'}\nDepoda boş alan · ${size(free)}$space$risk",
        ),
        accept: 'Yedek al',
      ))
        return;
    }
    if (!mounted) return;
    if (op == 'init' &&
        !await details(
          context,
          'Yeni şifreli depo',
          const Text(
            'Anahtar için ayrı, çevrimdışı saklayacağınız çıkarılabilir bir ortam seçin. Anahtarı kaybederseniz yedeği açamazsınız. Bu klasörü asla paylaşmayın.',
          ),
          accept: 'Anahtar oluştur',
        ))
      return;
    if (op == 'restore' &&
        !await details(
          context,
          'Boş hedefe geri yükle?',
          Text(
            "$id\n${fields['include'] ?? 'Tüm yedek'} → ${fields['destination']}",
          ),
          accept: 'Kurtar',
        ))
      return;
    result = '';
    final v = await command('recovery', {
      ...fields,
      'action': op,
      'snapshot': id,
      'confirm': op == 'init',
    });
    switch (op) {
      case 'init':
        result = 'Depo ve kurtarma anahtarı oluşturuldu.';
      case 'backup':
        versions = [];
        fields.remove('include');
        selectedVersion = null;
        result =
            "${v['files']} dosya · ${size(v['bytes'])}\n${v['sameDisk'] == true
                ? 'Dikkat! Aynı fiziksel disk. Disk kaybına karşı korumaz.'
                : v['sameDisk'] == null
                ? 'Fiziksel disk ayrımı doğrulanamadı.'
                : 'Diskler farklı.'} Yedeği kontrol edin ve kurtarma testi yapın.";
      case 'list':
        versions = v;
      case 'restore':
        result = 'Seçilen sürüm geri yüklendi ve doğrulandı.';
      case 'check':
        result =
            'Depo bütünlüğü kontrol edildi. Kurtarma testi ayrıca gereklidir.';
    }
  });
  @override
  Widget build(BuildContext context) => ListView(
    padding: const EdgeInsets.all(18),
    children: [
      Text(
        'Yedek ve kurtarma',
        style: Theme.of(context).textTheme.headlineSmall,
      ),
      const Text(
        'Aynı fiziksel diskteki iki bölüm birlikte kaybolabilir. Format öncesinde bağımsız disk, çevrimdışı anahtar ve gerçek kurtarma testi gerekir.',
      ),
      folder('repository', '1 · Restic deposu'),
      TextButton.icon(
        icon: const Icon(Icons.cloud_outlined),
        label: const Text('HTTPS Rest Server kullan'),
        onPressed: () => run(() async {
          final raw = await ask(
            context,
            'Kendi Rest Server adresiniz',
            'rest:https://',
          );
          if (raw == null) return;
          final address = Uri.tryParse(
            raw.startsWith('rest:') ? raw.substring(5) : raw,
          );
          if (address == null ||
              address.scheme != 'https' ||
              address.host.isEmpty ||
              address.userInfo.isNotEmpty ||
              address.hasQuery ||
              address.hasFragment)
            throw StateError('Kimlik bilgisi içermeyen HTTPS adresi gerekli.');
          fields['repository'] = 'rest:$address';
          selectedVersion = null;
          fields.remove('include');
          versions = [];
          result = '';
        }),
      ),
      folder('keys', '2 · Anahtar klasörü'),
      Wrap(
        spacing: 10,
        children: [
          OutlinedButton(
            onPressed: () => execute('init'),
            child: const Text('Yeni depo'),
          ),
          OutlinedButton(
            onPressed: () => execute('check'),
            child: const Text('Tüm veriyi kontrol et'),
          ),
        ],
      ),
      folder('source', '3 · Kaynak'),
      TextButton.icon(
        icon: const Icon(Icons.insert_drive_file_outlined),
        label: const Text('Tek dosya seç'),
        onPressed: busy
            ? null
            : () => run(() async {
                final files = await FilePicker.pickFiles();
                if (files.isEmpty || !mounted) return;
                final path = files.single.path;
                if (path == null) throw StateError('Dosya okunamıyor');
                setState(() => fields['source'] = path);
              }),
      ),
      Wrap(
        children: [
          for (final s in suggested)
            ActionChip(
              label: Text(s),
              onPressed: busy
                  ? null
                  : () => setState(() => fields['source'] = s),
            ),
        ],
      ),
      FilledButton(
        onPressed: () => execute('backup'),
        child: const Text('Şifreli yedek al'),
      ),
      status,
      SelectableText(result),
      folder('destination', '4 · Boş kurtarma hedefi'),
      ListTile(
        title: const Text('Geri yüklenecek içerik'),
        subtitle: Text(
          fields['include'] ?? 'Tüm yedek · Seçmek için sürüme dokunun',
        ),
        trailing: fields['include'] == null
            ? null
            : IconButton(
                onPressed: () => setState(() {
                  fields.remove('include');
                  selectedVersion = null;
                }),
                icon: const Icon(Icons.clear),
              ),
      ),
      OutlinedButton(
        onPressed: () => execute('list'),
        child: const Text('Sürümleri listele'),
      ),
      for (final s in versions.reversed)
        ListTile(
          selected: selectedVersion == s['id'],
          onTap: () => browse(s['id']),
          title: Text(s['time']),
          subtitle: Text("${s['paths']}"),
          trailing: IconButton(
            icon: const Icon(Icons.restore),
            onPressed: selectedVersion != null && selectedVersion != s['id']
                ? null
                : () => execute('restore', s['id']),
          ),
        ),
    ],
  );
}
