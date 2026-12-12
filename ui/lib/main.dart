import 'dart:ui' as ui;
import 'dart:typed_data';
import 'dart:async';
import 'dart:io';
import 'dart:convert';
import 'package:flutter/services.dart';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'engine.dart';
part 'library.dart';
part 'operations.dart';
part 'rules.dart';
part 'screen.dart';
part 'phase.dart';
part 'dashboard.dart';
part 'clipboard.dart';
part 'deck.dart';
part 'phone.dart';
part 'migration.dart';
part 'health.dart';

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
  final password = TextEditingController();
  final recoveryCode = TextEditingController();
  String mode = 'login';
  final relay = TextEditingController();
  bool loading = false, polling = false, foreground = true;
  int page = 0;
  DateTime lastPower = DateTime.fromMillisecondsSinceEpoch(0);
  int? networkId;
  String? lastMedia, lastPhone;
  Timer? timer;
  final invite = ValueNotifier<String?>(null);

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    const MethodChannel('taiga/video-input').setMethodCallHandler((call) async {
      if (call.method != 'input' || state == null || !mounted) return false;
      final args = Map<String, dynamic>.from(call.arguments as Map);
      try {
        await command('input', args);
        return true;
      } catch (_) {
        notify('Giriş reddedildi veya bağlantı kesildi.');
        return false;
      }
    });
  }

  void configurePolling() {
    timer?.cancel();
    timer = null;
    if (foreground && state != null) {
      timer = Timer.periodic(const Duration(seconds: 2), (_) => refresh());
    }
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState value) {
    foreground = value == AppLifecycleState.resumed;
    configurePolling();
    if (state != null && value != AppLifecycleState.inactive) {
      command('visibility', {
        'visible': foreground,
      }).catchError((Object _) => null);
    }
  }

  @override
  void dispose() {
    timer?.cancel();
    const MethodChannel('taiga/video-input').setMethodCallHandler(null);
    WidgetsBinding.instance.removeObserver(this);
    password.dispose();
    recoveryCode.dispose();
    relay.dispose();
    invite.dispose();
    super.dispose();
  }

  Future<void> toggleNetwork() async {
    final offline = state?['offline'] != true;
    if (offline &&
        !await confirm(
          'Ağı durdur?',
          'Aktif bağlantılar, davet ve paylaşım izinleri kapatılır. Güvenilir cihazlar korunur. Yerel yedekleme devam edebilir.',
        ))
      return;
    try {
      await command('network', {'offline': offline});
      if (offline && Platform.isAndroid)
        await const MethodChannel(
          'taiga/platform',
        ).invokeMethod<void>('silence');
      if (offline && (Platform.isAndroid || Platform.isWindows))
        await const MethodChannel(
          'taiga/platform',
        ).invokeMethod<void>('stopProjection');
      await refresh();
    } catch (e) {
      notify(e);
    }
  }

  void notify(Object e) {
    if (mounted)
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('$e')));
  }

  Future<void> refresh() async {
    if (polling) return;
    polling = true;
    try {
      if (Platform.isAndroid &&
          state?['needsPower'] == true &&
          DateTime.now().difference(lastPower).inSeconds >= 15) {
        lastPower = DateTime.now();
        final power = await const MethodChannel(
          'taiga/platform',
        ).invokeMapMethod<String, dynamic>('power', {'memory': false});
        if (power != null) {
          final nextId = power['networkId'] as int?;
          if (networkId != nextId) {
            networkId = nextId;
            await command('networkChange');
          }
          await command('power', power);
        }
      }
      final next = await command('state') as Map;
      if (Platform.isAndroid && next['ring'] != null && foreground && mounted) {
        const channel = MethodChannel('taiga/platform');
        final played = await channel.invokeMethod<bool>('ring') == true;
        try {
          await command('ringAck', {'peer': next['ring'], 'played': played});
        } catch (_) {
          await channel.invokeMethod<void>('silence');
        }
        if (played && mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              duration: const Duration(seconds: 12),
              content: Text("Çaldıran · ${short(next['ring'])}"),
              action: SnackBarAction(
                label: 'Durdur',
                onPressed: () => channel.invokeMethod<void>('silence'),
              ),
            ),
          );
        }
      }
      if (mounted) {
        setState(() {
          state = next;
          error = null;
        });
        if (timer == null && foreground) configurePolling();
        final phone = next['phoneDraft'];
        if (foreground &&
            phone != null &&
            phone['nonce'] != lastPhone &&
            page != 6) {
          lastPhone = phone['nonce'];
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text("Telefon isteği · ${short(phone['peer'])}"),
              action: SnackBarAction(
                label: 'İncele',
                onPressed: () {
                  if (mounted) setState(() => page = 6);
                },
              ),
            ),
          );
        }
        final request = next['media'];
        if (foreground &&
            request != null &&
            request['nonce'] != lastMedia &&
            page != 18) {
          lastMedia = request['nonce'];
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('Medya isteği · ${short(request["peer"])}'),
              action: SnackBarAction(
                label: 'İncele',
                onPressed: () {
                  if (mounted) setState(() => page = 18);
                },
              ),
            ),
          );
        }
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
      final code = await unlock(
        relay.text.trim(),
        mode,
        password.text,
        recoveryCode.text.trim(),
      );
      password.clear();
      recoveryCode.clear();
      if (!mounted) return;
      if (code != null) {
        setState(() {
          mode = 'login';
          error = null;
        });
        await details(
          context,
          'Çevrimdışı kurtarma kodu',
          SelectableText(
            'Bu kod yalnızca bu cihazdaki yönetici parolasını sıfırlar. Kasa dosyalarını açmaz. Ayrı ve güvenli bir yerde saklayın. Tekrar gösterilmez.\n\n$code',
          ),
        );
        return;
      }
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
      if (action == 'support' || action == 'standard') {
        if (await confirm(
          'Cihaz rolü değişsin mi?',
          '$id\nOturum izinleri, eşitleme kuralı ve bekleyen işler kaldırılır. Destek cihazları kişisel kaynaklara erişemez.',
        )) {
          await command('role', {...args, 'role': action, 'confirm': true});
        }
      } else if (action == 'diagnose') {
        final report = await command('diagnose', args);
        if (mounted)
          await details(
            context,
            'Bağlantı teşhisi',
            SelectableText(report['summary']),
          );
      } else if (grants.containsKey(action)) {
        final enabled =
            state!['peers'].firstWhere((d) => d['id'] == id)[action] != true;
        if (!enabled ||
            await confirm(
              'İzin ver?',
              '$id\n${grants[action]}\nİzin bu oturum için geçerlidir.',
            )) {
          await command('permission', {
            ...args,
            'kind': action,
            'enabled': enabled,
          });
        }
      } else if (action == 'workspace') {
        if (await confirm(
          'Çalışma alanını paylaş?',
          '$id\nBu cihaz tüm çalışma alanını okuyabilir, dosya ekleyebilir, taşıyabilir ve çöpe atabilir.',
        )) {
          await command('share', {...args, 'workspace': true, 'confirm': true});
        }
      } else if (action == 'draftSms' || action == 'draftDial') {
        final sms = action == 'draftSms';
        final number = await ask(context, 'Telefon numarası · 7–15 rakam');
        if (number == null || !mounted) return;
        final text = sms ? await ask(context, 'SMS taslağı · Tek satır') : '';
        if (text == null || !mounted) return;
        if (!await confirm(
          'Telefona istek gönder?',
          '$id\n$number\n$text\nHedef cihazda Bildirimler bölümünden onay gerekir.',
        ))
          return;
        await command('phoneDraft', {
          ...args,
          'number': number,
          'kind': sms ? 'sms' : 'dial',
          'text': text,
          'confirm': true,
        });
        notify('Taslak ulaştı. Telefonda 60 saniye içinde inceleyin.');
      } else if (action == 'ringNow') {
        await command('ring', args);
        notify('Cihaz zil sesini başlattı');
      } else if (action == 'note') {
        final text = await ask(context, 'Metin gönder');
        if (text != null) {
          await command('note', {...args, 'text': text});
          notify('İleti ulaştı');
        }
      } else if (action == 'infoView') {
        final m = await command('info', args);
        final h = m['health'];
        if (mounted)
          await details(
            context,
            'Cihaz bilgisi',
            SelectableText(
              [
                "${m['os']} · ${m['arch']} · ${m['threads']} iş parçacığı",
                "${size(m['free'])} boş / ${size(m['total'])}",
                if (h?['battery'] != null)
                  "Pil %${h['battery']} · ${h['charging'] == true ? 'Şarjda' : 'Şarjda değil'}",
                if (h?['wifi'] != null)
                  "Wi-Fi · ${h['wifi'] == true ? 'Bağlı' : 'Bağlı değil'}",
                if (h?['memory'] != null)
                  "RAM · ${size(h['available'])} boş / ${size(h['memory'])}",
                if (h?['cpu'] != null)
                  "CPU · %${h['cpu']} (son iki örnek arası)",
              ].join('\n'),
            ),
          );
      } else if (action == 'revoke') {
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

  String? selected;
  static const grants = {
    "web": "Onay bekleyen HTTPS indirme isteği gönderme",
    'mirror': 'Çalışma alanından eşitleme',
    'notes': 'İleti alımı',
    'phone': 'Arama ve SMS taslaklarını inceleme',
    'alerts': 'Bildirim sayısı özeti alımı',
    'media': 'Onay gerektiren medya istekleri',
    'ring': 'Uygulama öndeyken 12 saniyeye kadar çaldırma',
    'info': 'Sistem ve disk bilgisi paylaşımı',
    'cloud': 'Tüm Cloud sürümlerini okuma ve yükleme',
    'delegate': 'Cloud kopyasını diğer izinli cihazlara göndertme',
  };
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
        title: Text(
          "${id.substring(0, 8)}…${id.substring(56)} · ${device['support'] == true ? 'Destek' : 'Standart'}",
        ),
        subtitle: Text(
          "${online ? 'Çevrimiçi' : 'Yanıt yok'}${device['edit'] == true
              ? ' · Düzenleme'
              : device['sharing']
              ? ' · Okuma'
              : ''}\n${online && device['latency'] != null ? "${device['route'] == 'relay'
                    ? 'Relay'
                    : device['route'] == 'direct'
                    ? 'Doğrudan'
                    : 'QUIC'} · ${device['latency']} ms RTT" : stamp(device['last'])}",
        ),
        onTap: () => setState(() {
          if (device['support'] == true) {
            page = 12;
            return;
          }
          selected = id;
          page = 2;
        }),
        trailing: PopupMenuButton<String>(
          onSelected: (v) => peerAction(id, v),
          itemBuilder: (_) => [
            const PopupMenuItem(
              value: 'diagnose',
              child: Text('Bağlantıyı teşhis et'),
            ),
            PopupMenuItem(
              value: device['support'] == true ? 'standard' : 'support',
              child: Text(
                device['support'] == true
                    ? 'Standart cihaza geçir'
                    : 'Destek cihazı olarak ayır',
              ),
            ),
            if (device['support'] != true) ...[
              const PopupMenuItem(
                value: 'infoView',
                child: Text('Cihaz bilgisi al'),
              ),
              if (device['canPhone'] == true && online) ...[
                const PopupMenuItem(
                  value: 'draftDial',
                  child: Text('Telefona numara gönder'),
                ),
                const PopupMenuItem(
                  value: 'draftSms',
                  child: Text('SMS taslağı gönder'),
                ),
              ],
              if (device['canRing'] == true && online)
                const PopupMenuItem(
                  value: 'ringNow',
                  child: Text('Telefonu çaldır'),
                ),
              const PopupMenuItem(value: 'note', child: Text('Metin gönder')),
              const PopupMenuItem(
                value: 'workspace',
                child: Text('Çalışma alanını düzenlemeye aç'),
              ),
              for (final g in grants.entries)
                if ((!const {'ring', 'phone'}.contains(g.key) ||
                        Platform.isAndroid) &&
                    (g.key != 'delegate' || device['cloud'] == true))
                  CheckedPopupMenuItem(
                    value: g.key,
                    checked: device[g.key] == true,
                    child: Text(g.value),
                  ),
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
            ],
            const PopupMenuItem(
              value: 'revoke',
              child: Text('Güveni iptal et'),
            ),
          ],
        ),
      ),
    );
  }

  List<Widget> content(Map s) {
    final peers = (s['peers'] as List).cast<Map>();
    final Map? transfer = s['transfer'];
    final List nearby = s['nearby'];
    final int? total = transfer?['bytes'];
    final int done = transfer?['done'] ?? 0;
    return [
      if (page == 0) ...[
        HomeGrid(
          s,
          (index) => setState(() {
            page = index;
            selected = null;
          }),
        ),
        if (!s['offline'])
          SwitchListTile(
            title: const Text('Bu oturumda erişime hazır bekle'),
            subtitle: const Text(
              'Uygulama arka plandayken bağlantıyı açık tutar. Kapatılan uygulamaya erişilemez.',
            ),
            value: s['standby'] == true,
            onChanged: (v) async {
              if (v &&
                  !await confirm(
                    'Erişime hazır bekle?',
                    'Mevcut izinler ve bağlantılar arka planda da açık kalabilir. Pil tüketimi artabilir.',
                  ))
                return;
              try {
                await command('standby', {'enabled': v, 'confirm': v});
                await refresh();
              } catch (e) {
                notify(e);
              }
            },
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
                  Text(
                    '${size(done)} / ${size(total)} · ${size(transfer["speed"])}/sn · ${transfer["eta"] ?? "—"} sn',
                  ),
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
      if (s['offline'])
        ListTile(
          title: const Text('Ağ durduruldu'),
          trailing: FilledButton(
            onPressed: toggleNetwork,
            child: const Text('Bağlan'),
          ),
        )
      else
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
    Widget menu() => ListView(
      padding: const EdgeInsets.all(10),
      children: [
        for (var i = 0; i < tabs.length; i++)
          ListTile(
            leading: Icon(tabs[i].$2),
            title: Text(tabs[i].$1),
            selected: page == i,
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(14),
            ),
            selectedTileColor: theme.colorScheme.primaryContainer,
            enabled: state != null || i == 0,
            onTap: () {
              if (!wide) Navigator.pop(context);
              setState(() {
                page = i;
                selected = null;
              });
            },
          ),
      ],
    );
    return CallbackShortcuts(
      bindings: {
        const SingleActivator(LogicalKeyboardKey.digit1, control: true): () =>
            setState(() => page = 0),
        if (state != null)
          const SingleActivator(LogicalKeyboardKey.keyE, control: true): () =>
              setState(() => page = 2),
        if (state != null)
          const SingleActivator(LogicalKeyboardKey.keyJ, control: true): () =>
              setState(() => page = 3),
      },
      child: Focus(
        autofocus: true,
        child: Scaffold(
          drawer: wide ? null : Drawer(child: SafeArea(child: menu())),
          appBar: AppBar(
            title: const Text('TaigaSystemCloud'),
            actions: [
              if (state != null)
                IconButton(
                  tooltip: state!['offline'] ? 'Ağı başlat' : 'Ağı durdur',
                  onPressed: toggleNetwork,
                  icon: Icon(state!['offline'] ? Icons.wifi_off : Icons.wifi),
                ),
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
                if (wide) SizedBox(width: 238, child: menu()),
                if (page >= 2 && state != null)
                  Expanded(child: tools(page, state!, selected, widget.onTheme))
                else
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
                                  colors: [
                                    Color(0xff5637cd),
                                    Color(0xff244cb7),
                                  ],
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
                                    style: theme.textTheme.headlineMedium
                                        ?.copyWith(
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
                                style: TextStyle(
                                  color: theme.colorScheme.error,
                                ),
                              ),
                            if (state == null) ...[
                              DropdownButton<String>(
                                value: mode,
                                isExpanded: true,
                                items: const [
                                  DropdownMenuItem(
                                    value: 'login',
                                    child: Text('Yönetici girişi'),
                                  ),
                                  DropdownMenuItem(
                                    value: 'setup',
                                    child: Text('İlk yönetici kurulumu'),
                                  ),
                                  DropdownMenuItem(
                                    value: 'recover',
                                    child: Text('Parolayı sıfırla'),
                                  ),
                                ],
                                onChanged: loading
                                    ? null
                                    : (v) => setState(() => mode = v!),
                              ),
                              if (mode == 'recover')
                                TextField(
                                  controller: recoveryCode,
                                  obscureText: true,
                                  decoration: const InputDecoration(
                                    labelText: 'Kurtarma kodu',
                                  ),
                                ),
                              TextField(
                                controller: password,
                                obscureText: true,
                                autocorrect: false,
                                enableSuggestions: false,
                                decoration: InputDecoration(
                                  labelText: mode == 'login'
                                      ? 'Yönetici parolası'
                                      : 'Yeni parola · en az 16 karakter',
                                ),
                              ),
                              const SizedBox(height: 16),
                              const Text(
                                'Başlatınca bu cihazın açık kimliği yerel ağda duyurulur. Dosyalarınız yalnızca izin verdiğiniz cihazlara açılır.',
                              ),
                              const SizedBox(height: 16),
                              ExpansionTile(
                                title: const Text(
                                  'İsteğe bağlı internet bağlantısı',
                                ),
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
                                  loading
                                      ? 'Açılıyor…'
                                      : mode == 'login'
                                      ? 'Bağlantıyı başlat'
                                      : 'Parolayı kaydet',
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
        ),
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
