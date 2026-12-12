part of 'main.dart';

class Rules extends StatefulWidget {
  final List peers;
  final bool auto;
  const Rules(this.peers, this.auto, {super.key});
  @override
  State<Rules> createState() => _RulesState();
}

class _RulesState extends State<Rules> with Operations<Rules> {
  Map rules = {};
  Timer? timer;
  @override
  void initState() {
    super.initState();
    run(load);
    timer = Timer.periodic(const Duration(seconds: 15), (_) {
      if (WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed)
        run(load);
    });
  }

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  Future<void> load() async {
    rules = await command('rules');
  }

  void change(String id, String field, bool value) => run(() async {
    final Map old = rules[id] ?? {};
    final confirm = old['alert'] == true;
    final merge = field == 'merge' && value;
    if (merge &&
        !await details(
          context,
          'Çalışma alanına uygula?',
          Text(
            'Bu cihazın çalışma alanına yeni dosyalar eklenir. Önceden eşitlenmiş ve değişmemiş yerel kopyalar güncellenir. Bu dosyalar çalışma alanına erişebilen diğer eşlere de görünür.\n$id',
          ),
          accept: 'İzin ver',
        ))
      return;
    if (!mounted) return;
    if (confirm &&
        !await details(
          context,
          'Duraklatılmış eşitleme',
          const Text(
            'Çok sayıda değişiklik var. Kaynağı ve bağımsız yedeği kontrol ettikten sonra yeni listeyi kabul edin.',
          ),
          accept: 'Değişiklikleri kabul et',
        ))
      return;
    await command('rule', {
      'peer': id,
      'enabled': old['enabled'] == true,
      'wifi': old['wifi'] ?? Platform.isAndroid,
      'charging': old['charging'] == true,
      'media': old['media'] == true,
      'merge': old['merge'] == true,
      'confirmMerge': merge,
      field: value,
      'confirm': confirm,
    });
    await load();
  });
  void scan(String id) => run(() async {
    final v = await command('scan', {'peer': id});
    await load();
    message("${v['added']} dosya kuyruğa eklendi");
  });
  Widget rule(Map p) {
    final String id = p['id'];
    final Map r = rules[id] ?? {};
    final active = r['enabled'] == true;
    return Card(
      child: Column(
        children: [
          SwitchListTile(
            value: active,
            onChanged: (v) => change(id, 'enabled', v),
            title: Text(short(id)),
            subtitle: Text(
              r['alert'] == true
                  ? 'Toplu değişiklik nedeniyle durdu.'
                  : !active
                  ? 'Kapalı'
                  : r['allowed'] != true
                  ? 'Ağ veya pil koşulu bekleniyor'
                  : !p['online']
                  ? 'Cihaz bekleniyor'
                  : "Son tarama · ${stamp(r['last'])} · ${r['count']} dosya",
            ),
          ),
          if (active && widget.auto) ...[
            if (Platform.isAndroid) ...[
              for (final item in const [
                ('wifi', 'Yalnız Wi-Fi'),
                ('charging', 'Yalnız şarjda'),
              ])
                SwitchListTile(
                  title: Text(item.$2),
                  value: r[item.$1] == true,
                  onChanged: (v) => change(id, item.$1, v),
                ),
            ],
            SwitchListTile(
              title: const Text('Yalnız fotoğraf ve video'),
              value: r['media'] == true,
              onChanged: (v) => change(id, 'media', v),
            ),
          ],
          if (active && !widget.auto)
            SwitchListTile(
              title: const Text('Çalışma alanına uygula'),
              subtitle: const Text(
                'İki yön için iki cihazda da açın. Çakışan sürümler Aktarımlar bölümündedir.',
              ),
              value: r['merge'] == true,
              onChanged: (v) => change(id, 'merge', v),
            ),
          if (active && !widget.auto)
            TextButton.icon(
              onPressed: () => scan(id),
              icon: const Icon(Icons.sync),
              label: const Text('Şimdi tara'),
            ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) => ListView(
    padding: const EdgeInsets.all(20),
    children: [
      Text(
        widget.auto ? 'Otomasyon' : 'Senkronizasyon',
        style: Theme.of(context).textTheme.headlineSmall,
      ),
      Text(
        widget.auto
            ? 'Çevrimiçi çalışma alanları dakikada bir taranır. Kurallar yeni aktarımlara uygulanır. Android’de pil %20 altındayken ve şarj yokken eşitleme bekler.'
            : 'Varsayılan olarak yalnızca uzak sürümler alınır. Kaynakta Cihazlarım menüsünden eşitlemeye izin verin. Silmeler yayılmaz. Sürümler Dosyalar → Eşitlenen sürümler alanında saklanır. Ayrı yedek alın.',
      ),
      if (widget.auto)
        Card(
          child: ListTile(
            leading: const Icon(Icons.power_settings_new),
            title: const Text('Yerel ağdan uyandır'),
            subtitle: const Text('Wake-on-LAN açık bir ağ kartı gerekir.'),
            onTap: busy
                ? null
                : () => run(() async {
                    final mac = await ask(
                      context,
                      'Hedef MAC adresi (AA:BB:CC:DD:EE:FF)',
                    );
                    if (mac == null || !mounted) return;
                    if (!await details(
                      context,
                      'Uyandırma paketi gönderilsin mi?',
                      Text(
                        '$mac adresi yerel ağda yayınlanacak. Yalnızca kendi cihazınız için kullanın.',
                      ),
                      accept: 'Gönder',
                    ))
                      return;
                    await command('wakeLan', {
                      'mac': mac.trim(),
                      'confirm': true,
                    });
                    message('Paket gönderildi. Uyanma durumu doğrulanmadı.');
                  }),
          ),
        ),
      status,
      if (widget.peers.isEmpty) const Text('Önce bir cihaz eşleştirin.'),
      for (final p in widget.peers) rule(p),
    ],
  );
}
