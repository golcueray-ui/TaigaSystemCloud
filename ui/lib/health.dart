part of 'main.dart';

class HealthRoom extends StatefulWidget {
  final List peers;
  const HealthRoom(this.peers, {super.key});
  @override
  State<HealthRoom> createState() => _HealthRoomState();
}

class _HealthRoomState extends State<HealthRoom> with Operations<HealthRoom> {
  static const platform = MethodChannel('taiga/platform');
  static const flags = {
    'memory': 'Kullanılabilir RAM %10 altında',
    'disk': 'Diskte %10’dan az boş yer kaldı',
    'battery': 'Pil %20 altında, şarj bağlı değil',
    'warm': 'Pil sıcaklığı en az 40 °C. Eşitleme bekletilir.',
    'thermal': 'Android yüksek ısıl yük bildiriyor. Eşitleme bekletilir.',
  };
  String peer = '';
  Map? report, apps;
  List? gpus;
  String? network;
  DateTime? time;
  void clear() {
    report = null;
    apps = null;
    gpus = null;
    network = null;
    time = null;
  }

  void sample() => run(() async {
    report = null;
    if (peer.isEmpty && Platform.isAndroid) {
      final stats = await platform.invokeMapMethod<String, dynamic>('power', {
        'memory': true,
      });
      if (stats != null) await command('power', stats);
    }
    final current = await command('health', {
      if (peer.isNotEmpty) 'peer': peer,
    });
    if (current is! Map ||
        (current['health'] != null && current['health'] is! Map))
      throw StateError('Ölçüm bilgisi geçersiz');
    report = current;
    time = DateTime.now();
  });
  Widget number(String label, String text, IconData icon) => Card(
    child: ListTile(
      leading: Icon(icon),
      title: Text(label),
      subtitle: Text(text),
    ),
  );
  @override
  Widget build(BuildContext context) {
    final h = report?['health'] ?? {};
    final local = peer.isEmpty;
    final available = local || widget.peers.any((p) => p['id'] == peer);
    return ListView(
      padding: const EdgeInsets.all(20),
      children: [
        Text('Cihaz sağlığı', style: Theme.of(context).textTheme.headlineSmall),
        const Text(
          'Yalnız isteğinizle ölçülür. Uzak cihazda sistem bilgisi izni gerekir. Android verisi yoksa hedefte bu ekranı yenileyin.',
        ),
        choosePeer(widget.peers, peer, (v) {
          if (!busy)
            setState(() {
              peer = v ?? '';
              clear();
            });
        }, local: 'Bu cihaz'),
        Wrap(
          spacing: 10,
          runSpacing: 8,
          children: [
            FilledButton.icon(
              icon: const Icon(Icons.refresh),
              onPressed: busy || !available ? null : sample,
              label: const Text('Durumu al'),
            ),
            if (!local && available)
              OutlinedButton(
                onPressed: busy
                    ? null
                    : () => run(() async {
                        network = null;
                        final data = await command('diagnose', {'peer': peer});
                        network = data['summary'];
                      }),
                child: const Text('Bağlantıyı test et'),
              ),
            if (local && Platform.isWindows) ...[
              OutlinedButton(
                onPressed: busy
                    ? null
                    : () => run(() async {
                        gpus = null;
                        gpus = await platform.invokeListMethod('adapters');
                      }),
                child: const Text('Grafik belleği'),
              ),
              OutlinedButton(
                onPressed: busy
                    ? null
                    : () => run(() async {
                        apps = null;
                        apps = await platform.invokeMapMethod('runningApps');
                      }),
                child: const Text('Açık uygulamalar'),
              ),
            ],
          ],
        ),
        status,
        if (!available) const Text('Cihaz kaldırıldı. Yeniden seçim yapın.'),
        if (available && network != null)
          number('Bağlantı örneği', network!, Icons.network_check),
        if (available && report != null) ...[
          const SizedBox(height: 16),
          Text(
            "${report!['os']} · ${report!['arch']} · ${time.toString().substring(0, 19)}",
          ),
          for (final code in report!['warnings'])
            ListTile(
              leading: const Icon(Icons.warning_amber_rounded),
              title: Text(flags[code] ?? 'Ölçümü doğrulayın'),
            ),
          if (report!['total'] is int && report!['free'] is int)
            number(
              'Uygulama diski',
              "${size(report!['free'])} boş / ${size(report!['total'])}",
              Icons.storage,
            ),
          if (h['memory'] is int && h['available'] is int)
            number(
              'Bellek',
              "${size(h['available'])} kullanılabilir / ${size(h['memory'])}",
              Icons.memory,
            ),
          if (h['cpu'] is int)
            number('İşlemci · iki ölçüm arası', "%${h['cpu']}", Icons.speed)
          else if (report!['os'] == 'windows')
            const Text('İşlemci oranı için tekrar ölçün.'),
          if (h['battery'] is int)
            number(
              'Pil',
              "%${h['battery']} · ${h['charging'] == true ? 'Şarj oluyor' : 'Şarj olmuyor'}",
              Icons.battery_std,
            ),
          if (h['temperature'] is int)
            number(
              'Pil sıcaklığı',
              "${(h['temperature'] / 10).toStringAsFixed(1)} °C",
              Icons.thermostat,
            ),
          if (h['wifi'] is bool)
            number(
              'Kablosuz ağ',
              h['wifi'] ? 'Wi-Fi bağlı' : 'Wi-Fi kullanılmıyor',
              Icons.wifi,
            ),
        ],
        if (local && gpus != null) ...[
          if (gpus!.isEmpty) const Text('Uygun grafik aygıtı bulunamadı.'),
          for (final g in gpus!)
            number(
              g['name'],
              "Ayrılmış bellek · ${size(g['dedicated'])}${g['budget'] == null ? '' : '\\nTaiga kullanımı / bütçesi · ${size(g['process'])} / ${size(g['budget'])}'}",
              Icons.monitor,
            ),
        ],
        if (local && apps != null) ...[
          Text(
            apps!['complete'] == true
                ? 'Görünür penceresi olan uygulamalar'
                : 'Kısmi liste · ölçüm sınırı',
          ),
          if ((apps!['rows'] as List).isEmpty)
            const Text('Başka bir görünür uygulama yok.'),
          for (final row in apps!['rows'])
            number(
              row['name'],
              "${row['count']} süreç · ${size(row['memory'])}",
              Icons.apps,
            ),
        ],
      ],
    );
  }
}
