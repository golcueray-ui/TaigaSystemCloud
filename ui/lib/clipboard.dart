part of 'main.dart';

class ClipRoom extends StatefulWidget {
  final List peers;
  const ClipRoom(this.peers, {super.key});
  @override
  State<ClipRoom> createState() => _ClipRoomState();
}

class _ClipRoomState extends State<ClipRoom>
    with Operations<ClipRoom>, WidgetsBindingObserver {
  String? peer;
  List? rows;
  int epoch = 0;
  bool confirming = false;
  bool get active =>
      mounted &&
      WidgetsBinding.instance.lifecycleState == AppLifecycleState.resumed;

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
    if (state == AppLifecycleState.resumed || !mounted) return;
    epoch++;
    setState(() => rows = null);
    if (confirming && ModalRoute.of(context)?.isCurrent == false) {
      confirming = false;
      Navigator.of(context).pop(false);
    }
  }

  Future<bool> review(String title, String body, String button) async {
    if (!active) return false;
    final started = epoch;
    confirming = true;
    try {
      return await details(context, title, Text(body), accept: button) &&
          active &&
          started == epoch;
    } finally {
      confirming = false;
    }
  }

  Future<void> history(
    String action, [
    Map<String, dynamic> args = const {},
  ]) async {
    final started = epoch;
    final result = await command('history', {'action': action, ...args});
    if (active && started == epoch) rows = result as List;
  }

  void readLocal(bool share) => run(() async {
    final target = peer;
    final started = epoch;
    final text = (await Clipboard.getData(Clipboard.kTextPlain))?.text;
    if (!active || started != epoch) return;
    if (text == null ||
        text.trim().isEmpty ||
        utf8.encode(text).length > 1024) {
      throw StateError('Yalnızca 1–1024 baytlık düz metin kullanılabilir.');
    }
    if (!await review(
      share ? 'Pano metnini paylaş?' : 'Şifreli geçmişe ekle?',
      '${share ? "$target\n60 saniye, tek kullanım\n" : ""}Parola veya özel bilgi paylaşmayın.\n\n$text',
      share ? 'Paylaş' : 'Kaydet',
    ))
      return;
    if (share) {
      await command('offerClip', {
        'peer': target,
        'confirm': true,
        'text': text,
      });
      message('Karşı cihaz 60 saniye içinde bir kez alabilir.');
    } else {
      await history('save', {'text': text, 'confirm': true});
    }
  });
  void receive() => run(() async {
    final target = peer;
    final started = epoch;
    final text = await command('clip', {'peer': target}) as String;
    if (!active || epoch != started) return;
    if (await review(
      'Yerel panonun üzerine kopyala?',
      '$target\n\n$text',
      'Kopyala',
    )) {
      await Clipboard.setData(ClipboardData(text: text));
      message('Panoya kopyalandı. Geçmişe kaydedilmedi.');
    }
  });
  @override
  Widget build(BuildContext context) {
    final chosen = widget.peers.any((p) => p['id'] == peer);
    return ListView(
      padding: const EdgeInsets.all(20),
      children: [
        Text('Ortak pano', style: Theme.of(context).textTheme.headlineSmall),
        const Text(
          'Yalnızca seçtiğiniz metin paylaşılır. Doğrulama kodu filtresi her sırrı tanıyamaz. Kopyalanan metin işletim sisteminin pano geçmişine girebilir.',
        ),
        choosePeer(widget.peers, peer, (id) {
          if (!busy) setState(() => peer = id);
        }),
        Wrap(
          spacing: 8,
          children: [
            FilledButton.icon(
              onPressed: busy || !chosen ? null : () => readLocal(true),
              icon: const Icon(Icons.share),
              label: const Text('Önizle ve paylaş'),
            ),
            OutlinedButton(
              onPressed: busy || !chosen ? null : receive,
              child: const Text('Paylaşılanı al'),
            ),
            TextButton(
              onPressed: busy || !chosen
                  ? null
                  : () => run(() async {
                      await command('offerClip', {
                        'peer': peer,
                        'cancel': true,
                      });
                      message('Bekleyen paylaşım kaldırıldı');
                    }),
              child: const Text('İzni kaldır'),
            ),
          ],
        ),
        status,
        const Divider(height: 32),
        Text(
          'Bu cihazdaki şifreli geçmiş',
          style: Theme.of(context).textTheme.titleLarge,
        ),
        const Text(
          'En fazla 50 kayıt. Sabitlenmeyen metinler 7 günden sonraki ilk açılışta silinir. Cihaz anahtarını kaybederseniz geçmişi açamazsınız.',
        ),
        Wrap(
          spacing: 8,
          children: [
            OutlinedButton(
              onPressed: busy ? null : () => readLocal(false),
              child: const Text('Panodan kaydet'),
            ),
            TextButton(
              onPressed: busy
                  ? null
                  : () => run(() async {
                      if (rows == null) {
                        await history('list');
                      } else {
                        rows = null;
                      }
                    }),
              child: Text(rows == null ? 'Geçmişi göster' : 'Gizle'),
            ),
            if (rows?.isNotEmpty == true)
              TextButton(
                onPressed: busy
                    ? null
                    : () => run(() async {
                        if (await review(
                          'Geçmişi temizle?',
                          'Sabitlenenler de silinecek.',
                          'Temizle',
                        ))
                          await history('clear', {'confirm': true});
                      }),
                child: const Text('Temizle'),
              ),
          ],
        ),
        if (rows?.isEmpty == true) const Text('Kaydedilmiş metin yok.'),
        for (final row in rows ?? [])
          Card(
            child: ListTile(
              title: Text(
                row['text'],
                maxLines: 3,
                overflow: TextOverflow.ellipsis,
              ),
              subtitle: Text(stamp(row['timestamp'])),
              onTap: busy
                  ? null
                  : () => run(() async {
                      if (await review(
                        'Panoya kopyala?',
                        row['text'],
                        'Kopyala',
                      ))
                        await Clipboard.setData(
                          ClipboardData(text: row['text']),
                        );
                    }),
              leading: IconButton(
                icon: Icon(
                  row['pinned'] ? Icons.push_pin : Icons.push_pin_outlined,
                ),
                tooltip: 'Sabitle veya bırak',
                onPressed: busy
                    ? null
                    : () => run(() => history('pin', {'id': row['id']})),
              ),
              trailing: IconButton(
                icon: const Icon(Icons.delete_outline),
                tooltip: 'Sil',
                onPressed: busy
                    ? null
                    : () => run(() async {
                        if (await review(
                          'Kayıt silinsin mi?',
                          row['text'],
                          'Sil',
                        ))
                          await history('delete', {
                            'id': row['id'],
                            'confirm': true,
                          });
                      }),
              ),
            ),
          ),
      ],
    );
  }
}
