part of 'main.dart';

class HomeGrid extends StatefulWidget {
  final Map data;
  final ValueChanged<int> open;
  const HomeGrid(this.data, this.open, {super.key});
  @override
  State<HomeGrid> createState() => _HomeGridState();
}

class _HomeGridState extends State<HomeGrid> with Operations<HomeGrid> {
  static const platform = MethodChannel('taiga/platform');
  static const actions = {
    'peers': 1,
    'files': 2,
    'transfer': 3,
    'backup': 5,
    'video': 12,
    'apps': 16,
    'audio': 18,
    'clipboard': 17,
    'health': 20,
    'migration': 19,
  };
  final labels = {
    'peers': 'Cihazlar',
    'space': 'Boş alan',
    'memory': 'Kullanılabilir RAM',
    if (Platform.isWindows) 'cpu': 'İşlemci',
    'battery': 'Pil',
    if (Platform.isAndroid) 'wifi': 'Ağ',
    'transfer': 'Aktarım',
    'files': 'Dosyalar',
    'apps': 'Uygulamalar',
    'backup': 'Yedek',
    'video': 'Ekran',
    'audio': 'Medya',
    'clipboard': 'Ortak pano',
    'health': 'Cihaz sağlığı',
    'migration': 'Veri taşıma',
  };
  static const icons = {
    'peers': Icons.devices,
    'space': Icons.storage,
    'memory': Icons.memory,
    'cpu': Icons.speed,
    'battery': Icons.battery_std,
    'wifi': Icons.wifi,
    'transfer': Icons.swap_vert,
    'files': Icons.folder_outlined,
    'apps': Icons.apps,
    'backup': Icons.restore,
    'video': Icons.screen_share_outlined,
    'audio': Icons.volume_up,
    'clipboard': Icons.content_paste,
    'health': Icons.monitor_heart_outlined,
    'migration': Icons.drive_file_move_outline,
  };
  Map grid = {};
  Size? viewport;
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final size = MediaQuery.sizeOf(context);
    if (viewport != size) {
      viewport = size;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) refresh();
      });
    }
  }

  void refresh([List<String>? keys]) => run(() async {
    final current = viewport!;
    final result =
        await command('panel', {
              'width': current.width,
              'height': current.height,
              if (keys != null) 'keys': keys,
            })
            as Map;
    final cards = List<String>.from(result['keys']);
    if (mounted &&
        Platform.isAndroid &&
        cards.any(['memory', 'battery', 'wifi'].contains)) {
      final power = await platform.invokeMapMethod<String, dynamic>('power', {
        'memory': cards.contains('memory'),
      });
      if (power != null) {
        result['health'] = power;
        await command('power', power);
      }
    }
    grid = result;
  });

  Future<void> edit() async {
    var keys = List<String>.from(grid['keys']);
    final save = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, update) => AlertDialog(
          title: const Text('Panel düzeni'),
          content: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Text('Kartları seçtiğiniz sırada yerleştirir.'),
                Wrap(
                  spacing: 6,
                  children: [
                    ActionChip(
                      label: const Text('Günlük'),
                      onPressed: () => update(
                        () => keys = [
                          'peers',
                          'space',
                          'files',
                          'apps',
                          'backup',
                          'video',
                        ],
                      ),
                    ),
                    ActionChip(
                      label: const Text('Medya'),
                      onPressed: () => update(
                        () => keys = [
                          'audio',
                          'video',
                          'clipboard',
                          'files',
                          'peers',
                          'transfer',
                        ],
                      ),
                    ),
                    ActionChip(
                      label: const Text('Sistem'),
                      onPressed: () => update(
                        () => keys = [
                          'memory',
                          'space',
                          'battery',
                          if (Platform.isWindows) 'cpu',
                          if (Platform.isAndroid) 'wifi',
                          'transfer',
                        ],
                      ),
                    ),
                  ],
                ),
                for (final item in labels.entries)
                  CheckboxListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text(item.value),
                    value: keys.contains(item.key),
                    onChanged: (v) => update(() {
                      if (v == true) {
                        keys.add(item.key);
                      } else {
                        keys.remove(item.key);
                      }
                    }),
                  ),
              ],
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('Vazgeç'),
            ),
            FilledButton(
              onPressed: keys.isEmpty ? null : () => Navigator.pop(ctx, true),
              child: const Text('Kaydet'),
            ),
          ],
        ),
      ),
    );
    if (mounted && save == true) refresh(keys);
  }

  Widget card(String key) {
    final h = grid['health'] ?? {};
    final List peers = widget.data['peers'];
    final value = switch (key) {
      'peers' =>
        "${peers.where((p) => p['online'] == true).length} / ${peers.length} çevrimiçi",
      'space' => size(grid['free']),
      'memory' => size(h['available']),
      'cpu' => h['cpu'] == null ? 'Yenileyin' : "%${h['cpu']}",
      'battery' =>
        h['battery'] == null
            ? 'Bilinmiyor'
            : "%${h['battery']}${h['charging'] == true ? ' · Şarjda' : ''}",
      'wifi' =>
        h['wifi'] == null
            ? 'Bilinmiyor'
            : h['wifi'] == true
            ? 'Wi-Fi'
            : 'Wi-Fi yok',
      'transfer' =>
        widget.data['transfer']?['name']?.toString() ?? 'Aktarım yok',
      _ => '',
    };
    final page = actions[key];
    return Card(
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: page == null ? null : () => widget.open(page),
        child: Padding(
          padding: const EdgeInsets.all(6),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(icons[key], color: Theme.of(context).colorScheme.primary),
              const SizedBox(height: 4),
              FittedBox(fit: BoxFit.scaleDown, child: Text(labels[key] ?? key)),
              if (value.isNotEmpty)
                Text(
                  value,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              if (key == 'audio')
                FittedBox(
                  fit: BoxFit.scaleDown,
                  child: Row(
                    children: [
                      for (final direction in [-1, 1])
                        IconButton(
                          icon: Icon(direction < 0 ? Icons.remove : Icons.add),
                          tooltip: direction < 0 ? 'Sesi azalt' : 'Sesi artır',
                          onPressed: () => run(() async {
                            if (await platform.invokeMethod('mediaVolume', {
                                  'direction': direction,
                                }) !=
                                true)
                              throw StateError('Ses değiştirilemedi');
                          }),
                        ),
                    ],
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => Column(
    children: [
      Row(
        children: [
          const Expanded(child: Text('Kontrol paneli')),
          IconButton(
            tooltip: 'Ölçümleri yenile',
            onPressed: busy ? null : () => refresh(),
            icon: const Icon(Icons.refresh),
          ),
          IconButton(
            tooltip: 'Kartları düzenle',
            onPressed: busy || grid.isEmpty ? null : edit,
            icon: const Icon(Icons.tune),
          ),
        ],
      ),
      status,
      if (grid.isNotEmpty)
        LayoutBuilder(
          builder: (context, box) {
            final unit = box.maxWidth / (grid['cols'] as int);
            final height = MediaQuery.textScalerOf(
              context,
            ).scale(60).clamp(60, 108).toDouble();
            return SizedBox(
              height: height * grid['rows'],
              child: Stack(
                children: [
                  for (final c in grid['cells'])
                    Positioned(
                      left: unit * c['x'],
                      top: height * c['y'],
                      width: unit * c['w'],
                      height: height * c['h'],
                      child: card(c['key']),
                    ),
                ],
              ),
            );
          },
        ),
      if (grid['total'] != null &&
          grid['free'] != null &&
          grid['free'] < grid['total'] * 0.1)
        const ListTile(
          leading: Icon(Icons.warning_amber),
          title: Text('Boş disk alanı %10 altına indi.'),
        ),
      if (grid['backup'] != null)
        ListTile(
          leading: const Icon(Icons.history),
          title: Text("Son yedek · ${stamp(grid['backup']['time'])}"),
          subtitle: const Text('Kurtarma testi ayrıca gerekli.'),
        ),
    ],
  );
}
