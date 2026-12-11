import 'dart:async';
import 'dart:io';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'engine.dart';

void main() => runApp(const TaigaApp());

class TaigaApp extends StatefulWidget {
  const TaigaApp({super.key});
  @override
  State<TaigaApp> createState() => _TaigaAppState();
}

class _TaigaAppState extends State<TaigaApp> {
  bool dark = true;
  @override
  Widget build(BuildContext context) {
    final colors = ColorScheme.fromSeed(
      seedColor: const Color(0xff7652ff),
      brightness: dark ? Brightness.dark : Brightness.light,
      surface: dark ? const Color(0xff191b25) : Colors.white,
    );
    return MaterialApp(
      title: 'TaigaSystemCloud',
      debugShowCheckedModeBanner: false,
      locale: const Locale('tr'),
      supportedLocales: const [Locale('tr')],
      localizationsDelegates: GlobalMaterialLocalizations.delegates,
      theme: ThemeData(
        colorScheme: colors,
        useMaterial3: true,
        scaffoldBackgroundColor: dark
            ? const Color(0xff0c0e14)
            : const Color(0xfff3f5fc),
        cardTheme: CardThemeData(
          elevation: 0,
          margin: const EdgeInsets.only(bottom: 12),
          color: colors.surface,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(22),
          ),
        ),
      ),
      home: Dashboard(onTheme: () => setState(() => dark = !dark)),
    );
  }
}

String size(int? n) {
  if (n == null) return 'Bilinmiyor';
  var value = n.toDouble();
  var unit = 0;
  while (value >= 1024 && unit < 4) {
    value /= 1024;
    unit++;
  }
  return "${value.toStringAsFixed(unit == 0 ? 0 : 1).replaceAll('.', ',')} ${['B', 'KiB', 'MiB', 'GiB', 'TiB'][unit]}";
}

class Dashboard extends StatefulWidget {
  const Dashboard({super.key, required this.onTheme});
  final VoidCallback onTheme;
  @override
  State<Dashboard> createState() => _DashboardState();
}

class _DashboardState extends State<Dashboard> with WidgetsBindingObserver {
  Map? state;
  String? error;
  final relay = TextEditingController();
  bool loading = false, polling = false, foreground = true;
  int page = 0;
  Timer? timer;
  final invite = ValueNotifier<String?>(null);

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    timer = Timer.periodic(const Duration(seconds: 2), (_) {
      if (foreground && state != null) refresh();
    });
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState value) {
    foreground = value == AppLifecycleState.resumed;
    if (state != null && Platform.isAndroid) {
      command('visibility', {
        'visible': foreground,
      }).catchError((Object _) => null);
    }
  }

  @override
  void dispose() {
    timer?.cancel();
    WidgetsBinding.instance.removeObserver(this);
    relay.dispose();
    invite.dispose();
    super.dispose();
  }

  void notify(Object e) {
    if (mounted)
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('$e')));
  }

  Future<void> refresh() async {
    if (polling) return;
    polling = true;
    try {
      final next = await command('state') as Map;
      if (mounted) {
        setState(() {
          state = next;
          error = null;
        });
        if (next['pending'] != null) invite.value = next['pending'];
      }
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    } finally {
      polling = false;
    }
  }

  Future<void> start() async {
    setState(() => loading = true);
    try {
      await unlock(relay.text.trim());
      await refresh();
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  Future<bool> confirm(String title, String detail) async =>
      await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(title),
          content: SingleChildScrollView(child: SelectableText(detail)),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('Vazgeç'),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(ctx, true),
              child: const Text('Onayla'),
            ),
          ],
        ),
      ) ??
      false;

  Future<void> showInvite() async {
    Timer? expiry;
    try {
      invite.value = null;
      final code = await command('invite') as String;
      if (!mounted) return;
      final approved = await showDialog<String>(
        context: context,
        builder: (ctx) {
          expiry ??= Timer(const Duration(seconds: 90), () {
            if (ctx.mounted) Navigator.pop(ctx);
          });
          return ValueListenableBuilder<String?>(
            valueListenable: invite,
            builder: (_, id, child) => AlertDialog(
              title: Text(
                id == null ? 'Cihaz eşleştir' : 'Kimliği karşılaştır',
              ),
              content: SingleChildScrollView(
                child: id == null
                    ? Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          QrImageView(
                            data: code,
                            size: 236,
                            backgroundColor: Colors.white,
                          ),
                          const Text(
                            'Diğer cihazdan 90 saniye içinde tarayın. Kodu paylaşmayın.',
                          ),
                        ],
                      )
                    : SelectableText(
                        'Diğer cihazda bu kimliğin tamamını kontrol edin.\n\n$id',
                      ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: const Text('İptal'),
                ),
                if (id != null)
                  FilledButton(
                    onPressed: () => Navigator.pop(ctx, id),
                    child: const Text('Kimlik eşleşiyor'),
                  ),
              ],
            ),
          );
        },
      );
      expiry?.cancel();
      if (approved == null) {
        await command('cancelInvite');
      } else {
        await command('approve', {'peer': approved});
      }
    } catch (e) {
      notify(e);
    } finally {
      expiry?.cancel();
    }
  }

  Future<void> scan() async {
    final code = await Navigator.push<String>(
      context,
      MaterialPageRoute(builder: (_) => const Scanner()),
    );
    if (code == null || !mounted) return;
    final parts = code.split('|');
    if (parts.length != 6 || parts.first != 'taiga-pair-v1') {
      notify('Geçersiz QR kodu');
      return;
    }
    if (!await confirm(
      'Bu cihazla eşleş?',
      'Yalnızca kendi cihazınızın ekranını tarayın.\n\n${parts[1]}',
    ))
      return;
    if (!mounted) return;
    setState(() => page = 1);
    notify('Aşağıdaki kimliğinizi diğer cihazdan doğrulayın.');
    try {
      await command('pair', {'invite': code});
      await refresh();
    } catch (_) {
      notify('Eşleşme tamamlanamadı. Daveti ve yerel ağı kontrol edin.');
    }
  }

  Future<void> peerAction(String id, String action) async {
    try {
      final args = <String, dynamic>{'peer': id};
      if (action == 'revoke') {
        if (await confirm('Güveni iptal et?', id))
          await command('revoke', args);
      } else if (action == 'stop') {
        await command('share', args);
      } else {
        String? path;
        if (action == 'folder') {
          path = await FilePicker.getDirectoryPath();
        } else {
          final files = await FilePicker.pickFiles();
          if (files.isNotEmpty) path = files.first.path;
          args['file'] = true;
        }
        if (path == null || !mounted) return;
        if (await confirm(
          'Okuma izni ver?',
          'Bu cihaz seçimi oturum boyunca okuyabilir. Klasör seçerseniz alt klasörler de açılır.\n\n$id\n\n$path',
        )) {
          await command('share', {...args, 'path': path});
        }
      }
      await refresh();
    } catch (e) {
      notify(e);
    }
  }

  Widget peerCard(Map device) {
    final String id = device['id'];
    final bool online = device['online'];
    return Card(
      child: ListTile(
        contentPadding: const EdgeInsets.symmetric(horizontal: 18, vertical: 8),
        leading: Icon(
          Icons.devices_rounded,
          color: online ? const Color(0xff35bf99) : null,
        ),
        title: Text('${id.substring(0, 8)}…${id.substring(56)}'),
        subtitle: Text(
          "${online ? 'Çevrimiçi' : 'Yanıt yok'}${device['sharing'] ? ' · Okuma izni var' : ''}",
        ),
        onTap: () => Navigator.push(
          context,
          MaterialPageRoute(builder: (_) => Browser(peer: id)),
        ),
        trailing: PopupMenuButton<String>(
          onSelected: (v) => peerAction(id, v),
          itemBuilder: (_) => [
            const PopupMenuItem(value: 'file', child: Text('Dosya paylaş')),
            if (Platform.isWindows)
              const PopupMenuItem(
                value: 'folder',
                child: Text('Klasör paylaş'),
              ),
            if (device['sharing'])
              const PopupMenuItem(
                value: 'stop',
                child: Text('Paylaşımı durdur'),
              ),
            const PopupMenuItem(
              value: 'revoke',
              child: Text('Güveni iptal et'),
            ),
          ],
        ),
      ),
    );
  }

  Widget panel(String title, String value, IconData icon) => Card(
    child: Padding(
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, color: Theme.of(context).colorScheme.primary),
          const SizedBox(height: 12),
          Text(title),
          Text(value, style: Theme.of(context).textTheme.titleLarge),
        ],
      ),
    ),
  );

  List<Widget> content(Map s) {
    final peers = (s['peers'] as List).cast<Map>();
    final Map? transfer = s['transfer'];
    final List nearby = s['nearby'];
    final int? total = transfer?['bytes'];
    final int done = transfer?['done'] ?? 0;
    return [
      if (page == 0) ...[
        Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Expanded(
              child: panel(
                'Çevrimiçi',
                '${peers.where((p) => p['online']).length} / ${peers.length}',
                Icons.devices,
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: panel('Boş alan', size(s['free']), Icons.storage_rounded),
            ),
          ],
        ),
        if (transfer != null)
          Card(
            child: Padding(
              padding: const EdgeInsets.all(18),
              child: Column(
                children: [
                  Text(transfer['name']),
                  const SizedBox(height: 12),
                  LinearProgressIndicator(
                    value: total == null || total == 0 ? null : done / total,
                  ),
                  Text('${size(done)} / ${size(total)}'),
                ],
              ),
            ),
          ),
      ],
      if (page == 1)
        Card(
          child: Padding(
            padding: const EdgeInsets.all(18),
            child: SelectableText("Bu cihazın kimliği\n${s['id']}"),
          ),
        ),
      Wrap(
        spacing: 12,
        runSpacing: 8,
        children: [
          FilledButton.icon(
            onPressed: showInvite,
            icon: const Icon(Icons.qr_code),
            label: const Text('QR göster'),
          ),
          if (Platform.isAndroid)
            OutlinedButton.icon(
              onPressed: scan,
              icon: const Icon(Icons.qr_code_scanner),
              label: const Text('QR tara'),
            ),
        ],
      ),
      const SizedBox(height: 24),
      Text('Güvenilir cihazlar', style: Theme.of(context).textTheme.titleLarge),
      const SizedBox(height: 12),
      if (peers.isEmpty) const Text('Henüz eşleşmiş cihaz yok.'),
      ...peers.map(peerCard),
      if (page == 1) ...[
        const SizedBox(height: 20),
        Text(
          s['discovery']
              ? 'Yakında · ${nearby.length}'
              : 'Yerel keşif kullanılamıyor',
        ),
        for (final id in nearby)
          ListTile(
            leading: const Icon(Icons.radar),
            title: Text(id),
            subtitle: const Text('Güven verilmedi'),
          ),
      ],
    ];
  }

  @override
  Widget build(BuildContext context) {
    final wide = MediaQuery.sizeOf(context).width >= 820;
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(
        title: const Text('TaigaSystemCloud'),
        actions: [
          IconButton(
            tooltip: 'Tema değiştir',
            onPressed: widget.onTheme,
            icon: Icon(
              theme.brightness == Brightness.dark
                  ? Icons.light_mode_outlined
                  : Icons.dark_mode_outlined,
            ),
          ),
        ],
      ),
      body: SafeArea(
        child: Row(
          children: [
            if (wide)
              NavigationRail(
                extended: true,
                selectedIndex: page,
                onDestinationSelected: (i) => setState(() => page = i),
                destinations: const [
                  NavigationRailDestination(
                    icon: Icon(Icons.dashboard_rounded),
                    label: Text('Ana sayfa'),
                  ),
                  NavigationRailDestination(
                    icon: Icon(Icons.devices),
                    label: Text('Cihazlar'),
                  ),
                ],
              ),
            Expanded(
              child: Center(
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 920),
                  child: ListView(
                    padding: EdgeInsets.all(wide ? 32 : 18),
                    children: [
                      Container(
                        padding: const EdgeInsets.all(24),
                        decoration: BoxDecoration(
                          borderRadius: BorderRadius.circular(26),
                          gradient: const LinearGradient(
                            colors: [Color(0xff5637cd), Color(0xff244cb7)],
                          ),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            const Icon(
                              Icons.landscape_rounded,
                              color: Colors.white,
                              size: 36,
                            ),
                            const SizedBox(height: 18),
                            Text(
                              page == 0 ? 'Kişisel ağım' : 'Cihazlarım',
                              style: theme.textTheme.headlineMedium?.copyWith(
                                color: Colors.white,
                                fontWeight: FontWeight.bold,
                              ),
                            ),
                            const Text(
                              'Developed by TaigaLabs',
                              style: TextStyle(color: Colors.white70),
                            ),
                          ],
                        ),
                      ),
                      const SizedBox(height: 20),
                      if (error != null)
                        Text(
                          error!,
                          style: TextStyle(color: theme.colorScheme.error),
                        ),
                      if (state == null) ...[
                        const Text(
                          'Başlatınca bu cihazın açık kimliği yerel ağda duyurulur. Dosyalarınız yalnızca izin verdiğiniz cihazlara açılır.',
                        ),
                        const SizedBox(height: 16),
                        ExpansionTile(
                          title: const Text('İsteğe bağlı internet bağlantısı'),
                          children: [
                            const Text(
                              'İki cihazda da kendi Iroh relay sunucunuzun HTTPS adresini kullanın. Boş bırakırsanız yalnızca yerel ağ kullanılır. Relay, bağlantı adreslerini ve trafik miktarını görebilir. İlk eşleştirmeyi yerel ağda yapın.',
                            ),
                            TextField(
                              controller: relay,
                              enabled: !loading,
                              decoration: const InputDecoration(
                                labelText: 'Relay adresi',
                              ),
                            ),
                          ],
                        ),
                        FilledButton(
                          onPressed: loading ? null : start,
                          child: Text(
                            loading ? 'Açılıyor…' : 'Bağlantıyı başlat',
                          ),
                        ),
                      ] else
                        ...content(state!),
                    ],
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
      bottomNavigationBar: wide
          ? null
          : NavigationBar(
              selectedIndex: page,
              onDestinationSelected: (i) => setState(() => page = i),
              destinations: const [
                NavigationDestination(
                  icon: Icon(Icons.dashboard_rounded),
                  label: 'Ana sayfa',
                ),
                NavigationDestination(
                  icon: Icon(Icons.devices),
                  label: 'Cihazlar',
                ),
              ],
            ),
    );
  }
}

class Scanner extends StatefulWidget {
  const Scanner({super.key});
  @override
  State<Scanner> createState() => _ScannerState();
}

class _ScannerState extends State<Scanner> {
  bool finished = false;
  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('QR tara')),
    body: MobileScanner(
      onDetect: (capture) {
        for (final item in capture.barcodes) {
          final raw = item.rawValue;
          if (!finished &&
              raw != null &&
              raw.startsWith('taiga-pair-v1|') &&
              raw.length <= 384) {
            finished = true;
            Navigator.pop(context, raw);
          }
        }
      },
    ),
  );
}

class Browser extends StatefulWidget {
  const Browser({super.key, required this.peer});
  final String peer;
  @override
  State<Browser> createState() => _BrowserState();
}

class _BrowserState extends State<Browser> {
  String path = '';
  bool downloading = false;
  late Future<dynamic> rows;
  Future<dynamic> load() =>
      command('list', {'peer': widget.peer, 'path': path});
  @override
  void initState() {
    super.initState();
    rows = load();
  }

  void open(String next) => setState(() {
    path = next;
    rows = load();
  });
  Future<void> get(String file) async {
    if (downloading) return;
    setState(() => downloading = true);
    final messenger = ScaffoldMessenger.of(context);
    try {
      final result = await command('get', {'peer': widget.peer, 'path': file});
      messenger.showSnackBar(
        SnackBar(content: Text("Doğrulandı · ${result['destination']}")),
      );
    } catch (e) {
      messenger.showSnackBar(SnackBar(content: Text('$e')));
    } finally {
      if (mounted) setState(() => downloading = false);
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: Text(path.isEmpty ? 'Paylaşılanlar' : path),
      actions: [
        if (path.isNotEmpty)
          IconButton(
            icon: const Icon(Icons.arrow_upward),
            onPressed: () => open((path.split('/')..removeLast()).join('/')),
          ),
        IconButton(
          icon: const Icon(Icons.refresh),
          onPressed: () => open(path),
        ),
      ],
    ),
    bottomNavigationBar: downloading
        ? const SafeArea(
            child: Padding(
              padding: EdgeInsets.all(16),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  LinearProgressIndicator(),
                  SizedBox(height: 8),
                  Text('İndiriliyor ve doğrulanıyor · Ayrıntılar ana sayfada'),
                ],
              ),
            ),
          )
        : null,
    body: FutureBuilder<dynamic>(
      future: rows,
      builder: (_, snap) {
        if (snap.hasError)
          return const Center(
            child: Text('Cihaza erişilemedi. Paylaşım iznini kontrol edin.'),
          );
        if (!snap.hasData)
          return const Center(child: CircularProgressIndicator());
        final data = snap.data as List;
        if (data.isEmpty) return const Center(child: Text('Klasör boş'));
        return ListView.builder(
          itemCount: data.length,
          itemBuilder: (_, i) {
            final row = data[i];
            final String name = row['name'];
            final next = path.isEmpty ? name : '$path/$name';
            final bool folder = row['folder'];
            return ListTile(
              leading: Icon(
                folder ? Icons.folder_rounded : Icons.description_outlined,
              ),
              title: Text(name),
              subtitle: folder ? null : Text(size(row['bytes'])),
              trailing: Icon(folder ? Icons.chevron_right : Icons.download),
              onTap: () {
                if (folder) {
                  open(next);
                } else {
                  get(next);
                }
              },
            );
          },
        );
      },
    ),
  );
}
