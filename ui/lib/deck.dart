part of 'main.dart';

class MediaDeck extends StatefulWidget {
  final Map data;
  const MediaDeck(this.data, {super.key});
  @override
  State<MediaDeck> createState() => _MediaDeckState();
}

class _MediaDeckState extends State<MediaDeck> with Operations<MediaDeck> {
  static const platform = MethodChannel('taiga/platform');
  static const labels = {
    'up': 'Ses +',
    'down': 'Ses −',
    'previous': 'Önceki',
    'play': 'Oynat',
    'pause': 'Duraklat',
    'next': 'Sonraki',
    'if:muted': 'Ses kapalıysa',
    'if:!muted': 'Ses açıksa',
    'else': 'Aksi halde',
    'endif': 'Koşul sonu',
  };
  static const keys = {
    'previous': Icons.skip_previous,
    'play': Icons.play_arrow,
    'pause': Icons.pause,
    'next': Icons.skip_next,
    'down': Icons.volume_down,
    'up': Icons.volume_up,
  };
  String? peer;
  List profiles = [], mixer = [];
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted)
        run(() async {
          profiles = await command('profiles', {'action': 'list'});
        });
    });
  }

  Future<void> apply(String action) async {
    if (!mounted ||
        WidgetsBinding.instance.lifecycleState != AppLifecycleState.resumed ||
        !keys.containsKey(action))
      throw StateError('İşlem durduruldu');
    final volume = action == 'up' || action == 'down';
    final ok = volume
        ? await platform.invokeMethod<bool>('mediaVolume', {
            'direction': action == 'up' ? 1 : -1,
          })
        : await platform.invokeMethod<bool>('mediaKey', {'action': action});
    if (ok != true)
      throw StateError(
        'Medya işlemi uygulanamadı. Etkin oynatıcıyı ve ses çıkışını kontrol edin.',
      );
  }

  Future<void> refreshMixer() async {
    mixer = await platform.invokeMethod('audioMixer') as List;
  }

  void change(Map row, Map<String, dynamic> args) => run(() async {
    if (row['mic'] == true &&
        !await details(
          context,
          'Mikrofon durumu değişsin mi?',
          Text(
            args['mute'] == true
                ? 'Mikrofon sistem genelinde susturulacak.'
                : 'Mikrofonun sesi sistem genelinde açılacak. Diğer uygulamalar da ses alabilir.',
          ),
          accept: 'Uygula',
        ))
      return;
    if (!mounted) return;
    if (await platform.invokeMethod('audioSet', {'id': row['id'], ...args}) !=
        true)
      throw StateError('Ses oturumu kapandı veya işlem reddedildi.');
    await refreshMixer();
  });
  void edit() => run(() async {
    final name = await ask(context, 'Profil adı');
    if (name == null || !mounted) return;
    final steps = <String>[];
    final save = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, update) => AlertDialog(
          title: Text(name),
          content: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Text(
                  'En fazla 12 yerel medya adımı. Koşullar başlangıçtaki ses durumunu kullanır.',
                ),
                Wrap(
                  spacing: 6,
                  children: [
                    for (final e in labels.entries)
                      ActionChip(
                        label: Text(e.value),
                        onPressed: steps.length >= 12
                            ? null
                            : () => update(() => steps.add(e.key)),
                      ),
                  ],
                ),
                const Divider(),
                for (int i = 0; i < steps.length; i++)
                  ListTile(
                    title: Text('${i + 1}. ${labels[steps[i]]}'),
                    trailing: IconButton(
                      icon: const Icon(Icons.remove_circle_outline),
                      onPressed: () => update(() => steps.removeAt(i)),
                    ),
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
              onPressed: steps.isEmpty ? null : () => Navigator.pop(ctx, true),
              child: const Text('Kaydet'),
            ),
          ],
        ),
      ),
    );
    if (save == true && mounted)
      profiles = await command('profiles', {
        'action': 'add',
        'profile': {'name': name, 'steps': steps},
        'confirm': true,
      });
  });
  @override
  Widget build(BuildContext context) {
    final req = widget.data['media'];
    final peers = (widget.data['peers'] as List)
        .where((p) => p['support'] != true)
        .toList();
    final target = peers.any((p) => p['id'] == peer) ? peer : null;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(
          'Medya kontrolü',
          style: Theme.of(context).textTheme.headlineSmall,
        ),
        status,
        if (req != null)
          Card(
            child: ListTile(
              title: Text('İstek · ${labels[req["action"]]}'),
              subtitle: Text(req['peer']),
              trailing: Wrap(
                children: [
                  for (final allow in [false, true])
                    IconButton(
                      icon: Icon(allow ? Icons.check : Icons.close),
                      tooltip: allow ? 'Bir kez uygula' : 'Reddet',
                      onPressed: busy
                          ? null
                          : () => run(() async {
                              final action = await command('decideMedia', {
                                'nonce': req['nonce'],
                                'confirm': allow,
                              });
                              if (allow) await apply(action);
                            }),
                    ),
                ],
              ),
            ),
          ),
        choosePeer(peers, target, (v) {
          if (!busy) setState(() => peer = v);
        }, local: 'Bu cihaz'),
        if (target != null)
          const Text(
            'İstek 30 saniye geçerlidir. Hedefte medya izni ve işlem onayı gerekir.',
          ),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: [
            for (final key in keys.entries)
              FilledButton.tonalIcon(
                icon: Icon(key.value),
                label: Text(labels[key.key]!),
                onPressed: busy
                    ? null
                    : () => run(() async {
                        if (target == null) {
                          await apply(key.key);
                          message('İşlem sisteme iletildi');
                        } else {
                          await command('mediaRequest', {
                            'peer': target,
                            'action': key.key,
                          });
                          message('Hedefte onay bekliyor');
                        }
                      }),
              ),
          ],
        ),
        if (target == null) ...[
          const Divider(height: 32),
          ListTile(
            title: const Text('İşlem profilleri'),
            subtitle: const Text(
              'Adımlar sırayla çalışır. Hata olursa sonraki adımlar atlanır.',
            ),
            trailing: IconButton(
              icon: const Icon(Icons.add),
              tooltip: 'Profil ekle',
              onPressed: busy ? null : edit,
            ),
          ),
          for (final p in profiles)
            Card(
              child: ListTile(
                title: Text(p['name']),
                subtitle: Text(
                  (p['steps'] as List).map((s) => labels[s]).join(' · '),
                ),
                leading: const Icon(Icons.play_circle_outline),
                onTap: busy
                    ? null
                    : () => run(() async {
                        final muted = await platform.invokeMethod<bool>(
                          'mediaMuted',
                        );
                        final plan =
                            await command('profiles', {
                                  'action': 'play',
                                  'name': p['name'],
                                  'muted': muted,
                                })
                                as List;
                        for (final action in plan) {
                          await apply(action);
                        }
                        message('${plan.length} adım sisteme iletildi');
                      }),
                trailing: IconButton(
                  icon: const Icon(Icons.delete_outline),
                  tooltip: 'Sil',
                  onPressed: busy
                      ? null
                      : () => run(() async {
                          if (await details(
                            context,
                            'Profil silinsin mi?',
                            Text(p['name']),
                            accept: 'Sil',
                          ))
                            profiles = await command('profiles', {
                              'action': 'delete',
                              'name': p['name'],
                              'confirm': true,
                            });
                        }),
                ),
              ),
            ),
          if (Platform.isWindows) ...[
            const Divider(height: 32),
            OutlinedButton.icon(
              onPressed: busy ? null : () => run(refreshMixer),
              icon: const Icon(Icons.tune),
              label: const Text('Windows ses karıştırıcısını yenile'),
            ),
            for (final row in mixer)
              Card(
                child: ListTile(
                  title: Text(row['name']),
                  subtitle: Text(row['mute'] ? 'Sessiz' : '%${row["volume"]}'),
                  leading: IconButton(
                    icon: Icon(
                      row['mute'] ? Icons.volume_off : Icons.volume_up,
                    ),
                    tooltip: 'Sesi aç veya kapat',
                    onPressed: busy
                        ? null
                        : () => change(row, {'mute': !row['mute']}),
                  ),
                  trailing: row['mic'] == true
                      ? null
                      : Wrap(
                          children: [
                            for (final delta in [-5, 5])
                              IconButton(
                                icon: Icon(
                                  delta < 0 ? Icons.remove : Icons.add,
                                ),
                                onPressed: busy
                                    ? null
                                    : () => change(row, {
                                        'volume': (row['volume'] + delta).clamp(
                                          0,
                                          100,
                                        ),
                                      }),
                              ),
                          ],
                        ),
                ),
              ),
          ],
        ],
      ],
    );
  }
}
