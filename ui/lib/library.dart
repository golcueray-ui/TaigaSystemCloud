part of 'main.dart';

String stamp(dynamic s) => s is int && s > 0
    ? DateTime.fromMillisecondsSinceEpoch(s * 1000).toString().substring(0, 16)
    : 'Henüz görülmedi';
String short(String id) => id.length > 16
    ? '${id.substring(0, 8)}…${id.substring(id.length - 6)}'
    : id;
Future<String?> ask(
  BuildContext context,
  String label, [
  String initial = '',
]) async {
  var value = initial;
  return showDialog<String>(
    context: context,
    builder: (c) => AlertDialog(
      title: Text(label),
      content: TextFormField(
        initialValue: value,
        autofocus: true,
        maxLines: 3,
        onChanged: (v) => value = v,
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(c),
          child: const Text('Vazgeç'),
        ),
        FilledButton(
          onPressed: () {
            if (value.trim().isNotEmpty) Navigator.pop(c, value.trim());
          },
          child: const Text('Uygula'),
        ),
      ],
    ),
  );
}

Future<bool> details(
  BuildContext context,
  String title,
  Widget child, {
  String? accept,
}) async =>
    await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        title: Text(title),
        content: SingleChildScrollView(child: child),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(c, false),
            child: Text(accept == null ? 'Kapat' : 'Vazgeç'),
          ),
          if (accept != null)
            FilledButton(
              onPressed: () => Navigator.pop(c, true),
              child: Text(accept),
            ),
        ],
      ),
    ) ??
    false;

mixin Operations<T extends StatefulWidget> on State<T> {
  bool busy = false;
  String? error;
  Future<void> run(Future<void> Function() body) async {
    if (busy || !mounted) return;
    setState(() {
      busy = true;
      error = null;
    });
    try {
      await body();
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  Widget get status => busy
      ? const LinearProgressIndicator()
      : error == null
      ? const SizedBox.shrink()
      : Text(
          error!,
          style: TextStyle(color: Theme.of(context).colorScheme.error),
        );
  void message(String text) {
    if (mounted)
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(text)));
  }
}

Widget choosePeer(
  List peers,
  String? id,
  ValueChanged<String?> select, {
  String? local,
}) => DropdownButton<String>(
  isExpanded: true,
  value: peers.any((p) => p['id'] == id)
      ? id
      : local == null
      ? null
      : '',
  hint: const Text('Cihaz seçin'),
  items: [
    if (local != null) DropdownMenuItem(value: '', child: Text(local)),
    for (final p in peers)
      DropdownMenuItem(
        value: p['id'] as String,
        child: Text(
          "${short(p['id'])} · ${p['online'] ? 'Çevrimiçi' : 'Yanıt yok'}",
        ),
      ),
  ],
  onChanged: select,
);

class Explorer extends StatefulWidget {
  final List peers;
  final String? peer;
  const Explorer(this.peers, this.peer, {super.key});
  @override
  State<Explorer> createState() => _ExplorerState();
}

class _ExplorerState extends State<Explorer> {
  late String? peer = widget.peer;
  @override
  Widget build(BuildContext context) {
    final id = widget.peers.any((p) => p['id'] == peer) ? peer : null;
    final panels = [
      DragTarget<(String, String, String)>(
        onAcceptWithDetails: (d) async {
          final messenger = ScaffoldMessenger.of(context);
          try {
            await command('enqueue', {
              'peer': d.data.$1,
              'path': d.data.$2,
              'epoch': d.data.$3,
            });
            messenger.showSnackBar(
              const SnackBar(content: Text('Gelenler için kuyruğa eklendi')),
            );
          } catch (e) {
            messenger.showSnackBar(SnackBar(content: Text('$e')));
          }
        },
        builder: (c, dragging, _) => dragging.isEmpty
            ? const FilePane(key: ValueKey('local'))
            : const Center(child: Text('Gelenler klasörüne indir')),
      ),
      Column(
        children: [
          choosePeer(widget.peers, id, (v) => setState(() => peer = v)),
          if (id != null)
            Expanded(
              child: FilePane(peer: id, key: ValueKey(id)),
            ),
        ],
      ),
    ];
    return Column(
      children: [
        Align(
          alignment: Alignment.centerRight,
          child: TextButton.icon(
            icon: const Icon(Icons.manage_search),
            label: const Text('Tüm paylaşımlarda ara'),
            onPressed: () => Navigator.push(
              context,
              MaterialPageRoute(builder: (_) => FindFiles(widget.peers)),
            ),
          ),
        ),
        Expanded(
          child: LayoutBuilder(
            builder: (c, b) => b.maxWidth > 720
                ? Row(
                    children: [
                      for (final panel in panels) Expanded(child: panel),
                    ],
                  )
                : DefaultTabController(
                    length: 2,
                    initialIndex: widget.peer == null ? 0 : 1,
                    child: Column(
                      children: [
                        const TabBar(
                          tabs: [
                            Tab(text: 'Bu cihaz'),
                            Tab(text: 'Uzak cihaz'),
                          ],
                        ),
                        Expanded(child: TabBarView(children: panels)),
                      ],
                    ),
                  ),
          ),
        ),
      ],
    );
  }
}

class FilePane extends StatefulWidget {
  final String? peer;
  const FilePane({this.peer, super.key});
  @override
  State<FilePane> createState() => _FilePaneState();
}

class _FilePaneState extends State<FilePane> with Operations<FilePane> {
  String area = 'workspace', path = '', filter = '';
  List rows = [];
  final marked = <String>{};
  bool editable = false;
  String? epoch;
  bool get remote => widget.peer != null;
  String join(String n) => path.isEmpty ? n : '$path/$n';
  @override
  void initState() {
    super.initState();
    run(load);
  }

  Future<dynamic> request(
    String action,
    String file, [
    Map<String, dynamic> extra = const {},
  ]) => command(
    remote
        ? (const ['list', 'browse', 'preview'].contains(action)
              ? action
              : 'edit')
        : 'local',
    {
      'area': area == 'trash' ? 'workspace' : area,
      'action': action,
      if (remote && action != 'browse') 'epoch': epoch,
      'path': file,
      'peer': widget.peer,
      ...extra,
    },
  );
  Future<dynamic> locations(String op, [bool? enabled, String? selected]) =>
      command('places', {
        'peer': widget.peer,
        'area': area,
        'path': selected ?? path,
        'action': op,
        'enabled': enabled,
      });
  void showLocations() => run(() async {
    final saved = await locations('list');
    if (!mounted) return;
    final List starred = saved['favorites'];
    final List recent = saved['recent'];
    final bool enabled = saved['history'];
    final choice = await showDialog<(String, String)>(
      context: context,
      builder: (c) => SimpleDialog(
        title: const Text('Konumlar'),
        children: [
          if (path.isNotEmpty)
            ListTile(
              leading: const Icon(Icons.star_border),
              title: Text(
                starred.contains(path)
                    ? 'Favorilerden çıkar'
                    : 'Bu klasörü favorilere ekle',
              ),
              onTap: () => Navigator.pop(c, ('toggle', path)),
            ),
          for (final entry in starred)
            ListTile(
              title: Text(entry),
              leading: const Icon(Icons.star),
              onTap: () => Navigator.pop(c, ('open', entry as String)),
              trailing: IconButton(
                onPressed: () => Navigator.pop(c, ('toggle', entry as String)),
                icon: const Icon(Icons.remove_circle_outline),
              ),
            ),
          SwitchListTile(
            title: const Text('Klasör geçmişi'),
            subtitle: const Text(
              'Bu alandaki son 12 konumu cihazda sakla. Kapatınca geçmiş temizlenir.',
            ),
            value: enabled,
            onChanged: (_) => Navigator.pop(c, ('history', '')),
          ),
          for (final entry in recent)
            ListTile(
              leading: const Icon(Icons.history),
              title: Text(entry),
              onTap: () => Navigator.pop(c, ('open', entry as String)),
            ),
        ],
      ),
    );
    if (choice == null || !mounted) return;
    if (choice.$1 == 'open') {
      path = choice.$2;
      await load();
    } else {
      await locations(choice.$1, !enabled, choice.$2);
    }
  });
  Future<void> load() async {
    await loadRows();
    if (area != 'trash' && path.isNotEmpty && mounted) await locations('visit');
  }

  Future<void> loadRows() async {
    marked.clear();
    rows = [];
    editable = false;
    epoch = null;
    if (remote) {
      try {
        final result = await request('browse', path);
        if (mounted)
          setState(() {
            rows = result['rows'];
            epoch = result['epoch'] as String?;
            editable = epoch != null && result['editable'] == true;
          });
        return;
      } catch (_) {
        // Older peers implement only list. Fall back to read-only browsing.
      }
    }
    final list = area == 'trash'
        ? await request('trashList', 'trash')
        : await request('list', path);
    if (mounted)
      setState(() {
        rows = list as List;
        editable = !remote && area == "workspace";
      });
  }

  void open(String next, [String? section]) => run(() async {
    path = next;
    area = section ?? area;
    await load();
  });
  Future<void> queue(String file, [String? name]) async {
    await command('enqueue', {
      'peer': widget.peer,
      'path': file,
      'name': name,
      'epoch': epoch,
    });
  }

  Stream<Uint8List> chunks(String path) async* {
    var offset = 0;
    int? expected;
    while (true) {
      final result = await request('chunk', path, {'offset': offset});
      expected ??= result['bytes'] as int;
      if (expected != result['bytes']) throw StateError('Dosya boyutu değişti');
      final data = base64Decode(result['data']);
      if (data.isNotEmpty) yield data;
      offset += data.length;
      if (offset == expected) return;
      if (data.isEmpty || offset > expected)
        throw StateError('Dosya okunamadı');
    }
  }

  Future<void> browseTree() async {
    bool more = false;
    int offset = 0;
    Future<dynamic> tree(String op, [int index = 0]) async {
      final result = await const MethodChannel(
        'taiga/platform',
      ).invokeMethod('tree', {'op': op, 'index': index});
      more = result is Map && result['more'] == true;
      offset = result is Map ? result['offset'] as int : 0;
      return result is Map ? result['items'] : result;
    }

    var depth = 0;
    List items = await tree('roots');
    while (mounted) {
      final selected = await showDialog<int>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(
            depth == 0
                ? 'Kalıcı okuma izinleri'
                : 'İçe aktar · ${offset + 1}–${offset + items.length}',
          ),
          content: SizedBox(
            width: 420,
            height: 360,
            child: items.isEmpty
                ? const Center(child: Text('Klasör veya dosya yok'))
                : ListView.builder(
                    itemCount: items.length,
                    itemBuilder: (_, i) => ListTile(
                      leading: Icon(
                        items[i]['folder'] ? Icons.folder : Icons.description,
                      ),
                      title: Text(items[i]['name']),
                      trailing: depth == 0
                          ? IconButton(
                              tooltip: 'İzni kaldır',
                              icon: const Icon(Icons.link_off),
                              onPressed: () => Navigator.pop(ctx, -3 - i),
                            )
                          : null,
                      onTap: () => Navigator.pop(ctx, i),
                    ),
                  ),
          ),
          actions: [
            if (depth > 0 && offset > 0)
              IconButton(
                tooltip: 'Önceki sayfa',
                icon: const Icon(Icons.chevron_left),
                onPressed: () => Navigator.pop(ctx, -2),
              ),
            if (depth > 0 && more)
              IconButton(
                tooltip: 'Sonraki sayfa',
                icon: const Icon(Icons.chevron_right),
                onPressed: () => Navigator.pop(ctx, -3),
              ),
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: const Text('Kapat'),
            ),
            TextButton(
              onPressed: () => Navigator.pop(ctx, -1),
              child: Text(depth == 0 ? 'Klasör ekle' : 'Üst dizin'),
            ),
          ],
        ),
      );
      if (!mounted || selected == null) return;
      if (depth > 0 && (selected == -2 || selected == -3)) {
        items = await tree(selected == -2 ? 'previous' : 'next');
      } else if (selected <= -3) {
        items = await tree('forget', -3 - selected);
      } else if (selected == -1) {
        if (depth == 0) {
          await tree('grant');
          items = await tree('roots');
        } else {
          items = await tree('up');
          depth--;
        }
      } else if (items[selected]['folder']) {
        items = await tree(depth == 0 ? 'open' : 'down', selected);
        depth++;
      } else {
        if (!await details(
              context,
              'Çalışma alanına kopyala?',
              Text(
                "${items[selected]['name']}\nÇalışma alanını paylaştığınız cihazlar bu kopyayı okuyabilir.",
              ),
              accept: 'İçe aktar',
            ) ||
            !mounted)
          return;
        await tree('copy', selected);
        message('Kopya doğrulandı.');
        return;
      }
    }
  }

  void action(String op, [String file = '']) => run(() async {
    if (op == 'zip' || op == 'unzip') {
      final initial = op == 'zip'
          ? '$file.zip'
          : file.substring(0, file.length - 4);
      final dest = await ask(
        context,
        op == 'zip' ? 'Yeni ZIP yolu' : 'Yeni klasör yolu',
        initial,
      );
      if (dest != null) {
        await request(op, file, {'dest': dest});
        await load();
      }
      return;
    }
    if (op == 'tree') {
      if (!await details(
        context,
        'Klasörü indir?',
        Text(
          'Alt klasörler dahil dosyalar Gelenler alanına kaydedilecek.\n$file',
        ),
        accept: 'Kuyruğa ekle',
      ))
        return;
      final n = await command('tree', {
        'peer': widget.peer,
        'path': file,
        'epoch': epoch,
      });
      message('$n dosya eklendi');
      return;
    }
    if (op == 'export') {
      if (Platform.isWindows) {
        final dir = await FilePicker.getDirectoryPath();
        if (dir != null) {
          await request('export', file, {'directory': dir});
          message('Kopya doğrulandı');
        }
      } else {
        final uri = await FilePicker.saveFileFromStream(
          fileName: file.split('/').last,
          data: chunks(file),
        );
        if (uri != null)
          message('Sistem kaydetme işlemi tamamlandı. Kaynak korundu.');
      }
      return;
    }
    if (op == 'preview') {
      final ext = file.split('.').last.toLowerCase();
      final kind = ext == 'pdf'
          ? 'pdf'
          : const ['jpeg', 'jpg', 'webp', 'png', 'heic'].contains(ext)
          ? 'image'
          : const [
              'mp4',
              'm4a',
              'mp3',
              'wav',
              'webm',
              'mkv',
              'ogg',
              'flac',
            ].contains(ext)
          ? 'player'
          : null;
      if ((Platform.isAndroid && kind != null) ||
          (Platform.isWindows && (kind == 'pdf' || kind == 'player'))) {
        final args = <String, dynamic>{
          'path': file,
          'peer': widget.peer,
          'area': area,
          'action': 'range',
          if (remote) 'epoch': epoch,
          'offset': 0,
          'count': 0,
        };
        final meta = await command(remote ? 'range' : 'local', args);
        if (!mounted) return;
        if (Platform.isWindows) {
          if (kind == 'player') {
            const types = {
              'mp4': 'video/mp4',
              'm4a': 'audio/mp4',
              'webm': 'video/webm',
              'mkv': 'video/x-matroska',
              'mp3': 'audio/mpeg',
              'wav': 'audio/wav',
              'ogg': 'audio/ogg',
              'flac': 'audio/flac',
            };
            final ok = await const MethodChannel('taiga/platform')
                .invokeMethod<bool>('playFile', {
                  'request': jsonEncode({
                    ...args,
                    'stamp': meta['stamp'],
                    'bytes': meta['bytes'],
                  }),
                  'bytes': meta['bytes'],
                  'type': types[ext],
                  'page': 0,
                });
            if (ok != true)
              throw StateError(
                'Oynatıcı açılamadı. Açık medya penceresini kapatıp yeniden deneyin.',
              );
            return;
          }
          await showDialog<void>(
            context: context,
            builder: (_) => _PdfReader(
              jsonEncode({
                ...args,
                'stamp': meta['stamp'],
                'bytes': meta['bytes'],
              }),
              meta['bytes'],
            ),
          );
          return;
        }
        final ok = await const MethodChannel('taiga/platform')
            .invokeMethod<bool>('media', {
              'request': jsonEncode({
                ...args,
                'kind': kind,
                'stamp': meta['stamp'],
                'bytes': meta['bytes'],
              }),
            });
        if (ok != true) throw StateError('Medya açılamadı');
        return;
      }
      final v = await request(op, file);
      if (mounted)
        await details(
          context,
          file,
          v['image'] == null
              ? SelectableText(v['text'])
              : Image.memory(base64Decode(v['image']), cacheWidth: 900),
        );
      return;
    }
    if (op == 'queue') {
      for (final f in marked.toList()) {
        await queue(f);
        marked.remove(f);
      }
      message('Aktarım kuyruğuna eklendi');
      return;
    }
    if (op == 'save') {
      final name = await ask(
        context,
        'Gelen kutusundaki ad',
        file.split('/').last,
      );
      if (name != null) {
        await queue(file, name);
        message('Kuyruğa eklendi');
      }
      return;
    }
    if (op == 'treeAccess') {
      await browseTree();
    } else if (op == 'import') {
      final files = await FilePicker.pickFiles(allowMultiple: true);
      for (final f in files) {
        if (f.path == null) throw StateError('Dosya okunamıyor');
        await request(op, '', {'source': f.path});
      }
    } else if (op == 'create' || op == 'mkdir') {
      final name = await ask(context, 'Yeni ad');
      if (name == null || !mounted) return;
      final text = op == 'create' ? await ask(context, 'Metin') : '';
      if (text != null) await request(op, join(name), {'text': text});
    } else if (op == 'trash') {
      if (await details(context, 'Çöpe taşı?', Text(file), accept: 'Taşı'))
        await request(op, file, {'confirm': true});
    } else {
      final dest = await ask(
        context,
        'Çalışma alanındaki hedef yol',
        op == 'restore' ? file.replaceFirst(RegExp(r'^\d+-'), '') : file,
      );
      if (dest != null) await request(op, file, {'dest': dest});
    }
    await load();
  });
  @override
  Widget build(BuildContext context) {
    final files = rows
        .where((r) => r['name'].toString().toLowerCase().contains(filter))
        .toList();
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          children: [
            if (!remote)
              DropdownButton<String>(
                value: area,
                isExpanded: true,
                onChanged: busy ? null : (v) => open('', v),
                items: const [
                  DropdownMenuItem(
                    value: 'workspace',
                    child: Text('Çalışma alanı'),
                  ),
                  DropdownMenuItem(
                    value: 'inbox',
                    child: Text('Gelenler · Çevrimdışı'),
                  ),
                  DropdownMenuItem(
                    value: 'mirrors',
                    child: Text('Eşitlenen sürümler'),
                  ),
                  DropdownMenuItem(value: 'trash', child: Text('Çöp kutusu')),
                ],
              ),
            Row(
              children: [
                if (path.isNotEmpty)
                  IconButton(
                    onPressed: () =>
                        open((path.split('/')..removeLast()).join('/')),
                    icon: const Icon(Icons.arrow_upward),
                  ),
                Expanded(
                  child: Text('/$path', overflow: TextOverflow.ellipsis),
                ),
                if (area != 'trash')
                  IconButton(
                    tooltip: 'Favoriler ve son konumlar',
                    onPressed: showLocations,
                    icon: const Icon(Icons.star_border),
                  ),
                IconButton(
                  tooltip: 'Yenile',
                  onPressed: () => open(path),
                  icon: const Icon(Icons.refresh),
                ),
                if (editable)
                  PopupMenuButton<String>(
                    onSelected: (op) => action(op),
                    itemBuilder: (_) => [
                      if (Platform.isAndroid &&
                          !remote &&
                          path.isEmpty &&
                          area == 'workspace')
                        const PopupMenuItem(
                          value: 'treeAccess',
                          child: Text('İzinli klasörler'),
                        ),
                      if (!remote && path.isEmpty)
                        const PopupMenuItem(
                          value: 'import',
                          child: Text('İçe aktar'),
                        ),
                      const PopupMenuItem(
                        value: 'mkdir',
                        child: Text('Yeni klasör'),
                      ),
                      const PopupMenuItem(
                        value: 'create',
                        child: Text('Yeni metin'),
                      ),
                    ],
                  ),
              ],
            ),
            TextField(
              onChanged: (v) => setState(() => filter = v.toLowerCase()),
              decoration: const InputDecoration(
                hintText: 'Klasörde ara',
                prefixIcon: Icon(Icons.search),
              ),
            ),
            status,
            if (marked.isNotEmpty)
              FilledButton(
                onPressed: () => action('queue'),
                child: Text('${marked.length} dosyayı indir'),
              ),
            if (!busy && files.isEmpty && error == null)
              const Text('Dosya yok'),
            Expanded(
              child: ListView.builder(
                itemCount: files.length,
                itemBuilder: (c, i) {
                  final r = files[i];
                  final String name = r['name'];
                  final file = join(name);
                  final bool folder = r['folder'];
                  final tile = ListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text(name),
                    subtitle: folder ? null : Text(size(r['bytes'])),
                    leading: remote && !folder
                        ? Checkbox(
                            value: marked.contains(file),
                            onChanged: busy
                                ? null
                                : (v) => setState(() {
                                    if (v == true) {
                                      marked.add(file);
                                    } else {
                                      marked.remove(file);
                                    }
                                  }),
                          )
                        : Icon(
                            folder
                                ? Icons.folder_outlined
                                : Icons.insert_drive_file_outlined,
                          ),
                    onTap: area == 'trash'
                        ? () => action('restore', file)
                        : folder
                        ? () => open(file)
                        : () => action('preview', file),
                    trailing: folder && !editable && !remote && area != 'trash'
                        ? null
                        : PopupMenuButton<String>(
                            onSelected: (op) => action(op, file),
                            itemBuilder: (_) => [
                              if (folder && remote)
                                const PopupMenuItem(
                                  value: 'tree',
                                  child: Text('Klasörü indir'),
                                ),
                              if (!folder &&
                                  !remote &&
                                  area != 'trash' &&
                                  (Platform.isWindows ||
                                      FilePicker.supportsSaveFileFromStream))
                                const PopupMenuItem(
                                  value: 'export',
                                  child: Text('Dışa aktar'),
                                ),
                              if (remote && !folder)
                                const PopupMenuItem(
                                  value: 'save',
                                  child: Text('Farklı indir'),
                                ),
                              if (area == 'trash')
                                const PopupMenuItem(
                                  value: 'restore',
                                  child: Text('Geri al'),
                                )
                              else if (!folder)
                                const PopupMenuItem(
                                  value: 'preview',
                                  child: Text('Önizle'),
                                ),
                              if (editable && !remote) ...[
                                const PopupMenuItem(
                                  value: 'zip',
                                  child: Text('ZIP oluştur'),
                                ),
                                if (!folder &&
                                    name.toLowerCase().endsWith('.zip'))
                                  const PopupMenuItem(
                                    value: 'unzip',
                                    child: Text('Yeni klasöre aç'),
                                  ),
                              ],
                              if (editable) ...const [
                                PopupMenuItem(
                                  value: 'copy',
                                  child: Text('Kopyala'),
                                ),
                                PopupMenuItem(
                                  value: 'move',
                                  child: Text('Taşı / yeniden adlandır'),
                                ),
                                PopupMenuItem(
                                  value: 'trash',
                                  child: Text('Çöpe taşı'),
                                ),
                              ],
                            ],
                          ),
                  );
                  if (remote && !folder && Platform.isWindows && epoch != null)
                    return Draggable<(String, String, String)>(
                      data: (widget.peer!, file, epoch!),
                      feedback: Material(child: Chip(label: Text(name))),
                      child: tile,
                    );
                  return tile;
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class FindFiles extends StatefulWidget {
  final List peers;
  const FindFiles(this.peers, {super.key});
  @override
  State<FindFiles> createState() => _FindState();
}

class _FindState extends State<FindFiles> with Operations<FindFiles> {
  final matches = <Map>[];
  final missing = <String>[];
  var largest = false;
  void search(String term) => run(() async {
    if (term.trim().isEmpty) return;
    matches.clear();
    missing.clear();
    final devices = <String?>[
      null,
      for (final p in widget.peers)
        if (p['online']) p['id'],
    ];
    for (final peer in devices) {
      if (!mounted) return;
      try {
        final rows =
            await command('search', {'term': term, 'peer': peer}) as List;
        for (final row in rows) {
          matches.add({...row as Map, 'peer': peer});
        }
      } catch (_) {
        missing.add(peer == null ? 'Çalışma alanı' : short(peer));
      }
      if (mounted) setState(() {});
    }
  });
  void open(Map row) => run(() async {
    if (row['peer'] != null) {
      final name = await ask(
        context,
        'Gelen kutusundaki ad',
        row['path'].toString().split('/').last,
      );
      if (name != null) {
        await command('enqueue', {
          'peer': row['peer'],
          'path': row['path'],
          'epoch': row['epoch'],
          'name': name,
        });
        message('Kuyruğa eklendi');
      }
    } else {
      final v = await command('local', {
        'area': 'workspace',
        'action': 'preview',
        'path': row['path'],
      });
      if (mounted)
        await details(
          context,
          row['path'],
          v['image'] == null
              ? SelectableText(v['text'])
              : Image.memory(base64Decode(v['image']), cacheWidth: 900),
        );
    }
  });
  @override
  Widget build(BuildContext context) {
    final list = matches.toList();
    if (largest) list.sort((a, b) => (b['bytes'] as int).compareTo(a['bytes']));
    return Scaffold(
      appBar: AppBar(title: const Text('Dosya ara')),
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Column(
            children: [
              TextField(
                autofocus: true,
                textInputAction: TextInputAction.search,
                onSubmitted: search,
                decoration: const InputDecoration(
                  hintText: 'Dosya adı veya uzantı',
                  prefixIcon: Icon(Icons.search),
                ),
              ),
              status,
              SwitchListTile(
                value: largest,
                onChanged: (v) => setState(() => largest = v),
                title: const Text('Büyük dosyalar önce'),
              ),
              Text(
                'Çalışma alanı ve çevrimiçi paylaşımlar · ${matches.length} sonuç',
              ),
              if (missing.isNotEmpty)
                Text("Taranamadı · ${missing.join(', ')}"),
              Expanded(
                child: ListView.builder(
                  itemCount: list.length,
                  itemBuilder: (_, i) {
                    final r = list[i];
                    return ListTile(
                      title: Text(r['path']),
                      subtitle: Text(
                        "${r['peer'] == null ? 'Bu cihaz' : short(r['peer'])} · ${size(r['bytes'])}",
                      ),
                      trailing: Icon(
                        r['peer'] == null ? Icons.visibility : Icons.download,
                      ),
                      onTap: () => open(r),
                    );
                  },
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

// Keep one page alive without putting document pixels in Flutter's image cache.
class _PdfReader extends StatefulWidget {
  final String request;
  final int bytes;
  const _PdfReader(this.request, this.bytes);
  @override
  State<_PdfReader> createState() => _PdfReaderState();
}

class _PdfReaderState extends State<_PdfReader> {
  static const platform = MethodChannel('taiga/platform');
  int index = 0, pages = 0;
  ui.Image? image;
  String? error;
  bool busy = false;
  @override
  void initState() {
    super.initState();
    load(0);
  }

  @override
  void dispose() {
    if (busy)
      unawaited(
        platform
            .invokeMethod<bool>('cancelPdf')
            .then<void>((_) {}, onError: (Object _) {}),
      );
    image?.dispose();
    super.dispose();
  }

  Future<void> load(int page) async {
    if (busy) return;
    setState(() {
      busy = true;
      index = page;
      error = null;
    });
    try {
      final data = await platform.invokeMapMethod<String, dynamic>('pdfPage', {
        'request': widget.request,
        'bytes': widget.bytes,
        'page': page,
      });
      if (!mounted) return;
      if (data == null ||
          data['image'] is! Uint8List ||
          data['pages'] is! int ||
          data['pages'] <= page)
        throw StateError('Geçersiz sayfa');
      final codec = await ui.instantiateImageCodec(data['image']);
      try {
        final frame = await codec.getNextFrame();
        if (!mounted) {
          frame.image.dispose();
          return;
        }
        image?.dispose();
        image = frame.image;
        pages = data['pages'];
      } finally {
        codec.dispose();
      }
    } catch (e) {
      if (mounted) {
        image?.dispose();
        image = null;
        error = e is PlatformException
            ? e.message ?? 'Belge açılamadı.'
            : 'PDF sayfası okunamadı.';
      }
    } finally {
      if (mounted)
        setState(() {
          busy = false;
        });
    }
  }

  @override
  Widget build(BuildContext context) => Dialog.fullscreen(
    child: SafeArea(
      child: Column(
        children: [
          Wrap(
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              IconButton(
                tooltip: 'Önceki sayfa',
                onPressed: busy || index == 0 ? null : () => load(index - 1),
                icon: const Icon(Icons.chevron_left),
              ),
              Text(pages == 0 ? 'PDF' : '${index + 1} / $pages'),
              IconButton(
                tooltip: 'Sonraki sayfa',
                onPressed: busy || index + 1 >= pages
                    ? null
                    : () => load(index + 1),
                icon: const Icon(Icons.chevron_right),
              ),
              const CloseButton(),
            ],
          ),
          Expanded(
            child: busy
                ? const Center(child: CircularProgressIndicator())
                : image == null
                ? Center(
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Text(error ?? 'PDF açılamadı'),
                        TextButton(
                          onPressed: () => load(index),
                          child: const Text('Tekrar dene'),
                        ),
                      ],
                    ),
                  )
                : InteractiveViewer(
                    key: ValueKey(index),
                    maxScale: 6,
                    child: Center(
                      child: RawImage(image: image, fit: BoxFit.contain),
                    ),
                  ),
          ),
        ],
      ),
    ),
  );
}
