part of 'main.dart';

class PhoneRoom extends StatefulWidget {
  final List peers;
  final Map? draft;
  const PhoneRoom(this.peers, this.draft, {super.key});
  @override
  State<PhoneRoom> createState() => _PhoneRoomState();
}

class _PhoneRoomState extends State<PhoneRoom>
    with Operations<PhoneRoom>, WidgetsBindingObserver {
  static const platform = MethodChannel('taiga/platform');
  Map<String, int> counters = {};
  final selected = <String>{};
  String peer = '';
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused && mounted)
      setState(() {
        counters = {};
        selected.clear();
      });
  }

  void settings() => run(() async {
    if (await details(
      context,
      'Android bildirim erişimi',
      const Text(
        'Android bu izinle bildirim içeriklerine de erişim verebilir. Taiga yalnız isteğinizle herkese açık bildirimlerin uygulama kimliği ve sayısını alır. Sistem dinleyiciyi bağlayabilir. İstediğinizde aynı ayardan izni kaldırın.',
      ),
      accept: 'Ayarları aç',
    )) {
      await platform.invokeMethod<bool>('alertSettings');
    }
  });
  void read() => run(() async {
    counters = {};
    selected.clear();
    final result = await platform.invokeMapMethod<String, int>('publicCounts');
    if (!mounted ||
        WidgetsBinding.instance.lifecycleState != AppLifecycleState.resumed)
      return;
    counters = result ?? {};
    if (counters.isEmpty) message('Paylaşılabilir açık bildirim yok.');
  });
  void send() => run(() async {
    final target = peer;
    final rows = [
      for (final id in selected) {'app': id, 'count': counters[id]},
    ];
    if (!await details(
          context,
          'Seçili sayaçlar gönderilsin mi?',
          Text(
            '$target\n${selected.join("\n")}\nBu uygulamaları kullandığınız karşı cihazda görünür. Bildirim metni gönderilmez.',
          ),
          accept: 'Bu kez gönder',
        ) ||
        !mounted ||
        selected.isEmpty)
      return;
    await command('alertCounts', {
      'peer': target,
      'rows': rows,
      'confirm': true,
    });
    counters = {};
    selected.clear();
    message('Bildirim sayıları ulaştı.');
  });
  void decide(bool accept) => run(() async {
    final nonce = widget.draft?['nonce'];
    if (nonce == null) return;
    if (accept) {
      final data = await command('phoneDecision', {
        'nonce': nonce,
        'preview': true,
      });
      if (!mounted || widget.draft?['nonce'] != nonce) return;
      if (!await details(
        context,
        data['kind'] == 'sms'
            ? 'SMS taslağını aç?'
            : 'Numarayı çeviriciye aktar?',
        Text(
          "${widget.draft?['peer']}\n${data['number']}\n${data['text']}\nGönderim veya arama için Android üzerinde son onay gerekir. Operatör ücreti doğabilir.",
        ),
        accept: 'Android’de aç',
      ))
        return;
    }
    if (!mounted) return;
    final value = await command('phoneDecision', {
      'nonce': nonce,
      'confirm': accept,
    });
    if (accept && mounted && value is Map)
      await platform.invokeMethod<bool>('phoneCompose', value);
  });
  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      if (widget.draft != null)
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  "${widget.draft!['kind'] == 'sms' ? 'SMS taslağı' : 'Arama isteği'} · ${short(widget.draft!['peer'])}",
                ),
                const Text(
                  '60 saniye içinde inceleyin. Ekran paylaşımını önce durdurun.',
                ),
                Wrap(
                  children: [
                    TextButton(
                      onPressed: busy ? null : () => decide(false),
                      child: const Text('Reddet'),
                    ),
                    FilledButton(
                      onPressed: busy ? null : () => decide(true),
                      child: const Text('İncele'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ExpansionTile(
        title: const Text('Android bildirim sayaçları'),
        subtitle: const Text('İstek üzerine · Android 8.1 ve üzeri'),
        children: [
          Wrap(
            children: [
              TextButton(
                onPressed: busy ? null : settings,
                child: const Text('İzin ayarları'),
              ),
              OutlinedButton(
                onPressed: busy ? null : read,
                child: const Text('Bir kez oku'),
              ),
            ],
          ),
          if (counters.isNotEmpty) ...[
            for (final e in counters.entries)
              CheckboxListTile(
                title: Text(e.key),
                subtitle: Text('${e.value} bildirim'),
                value: selected.contains(e.key),
                onChanged: busy
                    ? null
                    : (v) => setState(() {
                        if (v == true && selected.length < 12) {
                          selected.add(e.key);
                        } else {
                          selected.remove(e.key);
                        }
                      }),
              ),
            const Text(
              'En çok 12 uygulama. Hedefte bildirim özeti izni gerekir.',
            ),
            choosePeer(widget.peers, peer, (id) {
              if (!busy) setState(() => peer = id ?? '');
            }),
            FilledButton(
              onPressed:
                  busy ||
                      selected.isEmpty ||
                      !widget.peers.any((p) => p['id'] == peer)
                  ? null
                  : send,
              child: const Text('Özeti gönder'),
            ),
          ],
        ],
      ),
      status,
    ],
  );
}
