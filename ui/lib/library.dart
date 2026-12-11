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
      const FilePane(key: ValueKey('local')),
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
    return LayoutBuilder(
      builder: (c, b) => b.maxWidth > 720
          ? Row(children: [for (final panel in panels) Expanded(child: panel)])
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
        ? (const ['list', 'preview'].contains(action) ? action : 'edit')
        : 'local',
    {
      'area': area == 'trash' ? 'workspace' : area,
      'action': action,
      'path': file,
      'peer': widget.peer,
      ...extra,
    },
  );
  Future<void> load() async {
    marked.clear();
    rows = [];
    final list = area == 'trash'
        ? await request('trashList', 'trash')
        : await request('list', path);
    if (mounted) setState(() => rows = list as List);
  }

  void open(String next, [String? section]) => run(() async {
    path = next;
    area = section ?? area;
    await load();
  });
  Future<void> queue(String file, [String? name]) async {
    await command('enqueue', {'peer': widget.peer, 'path': file, 'name': name});
  }

  void action(String op, [String file = '']) => run(() async {
    if (op == 'preview') {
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
    if (op == 'import') {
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
                IconButton(
                  tooltip: 'Yenile',
                  onPressed: () => open(path),
                  icon: const Icon(Icons.refresh),
                ),
                if (area == 'workspace')
                  PopupMenuButton<String>(
                    onSelected: (op) => action(op),
                    itemBuilder: (_) => [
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
                  return ListTile(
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
                    onTap: folder
                        ? () => open(file)
                        : () => action(
                            area == 'trash' ? 'restore' : 'preview',
                            file,
                          ),
                    trailing: folder
                        ? null
                        : PopupMenuButton<String>(
                            onSelected: (op) => action(op, file),
                            itemBuilder: (_) => [
                              if (remote)
                                const PopupMenuItem(
                                  value: 'save',
                                  child: Text('Farklı indir'),
                                ),
                              if (area == 'trash')
                                const PopupMenuItem(
                                  value: 'restore',
                                  child: Text('Geri al'),
                                )
                              else
                                const PopupMenuItem(
                                  value: 'preview',
                                  child: Text('Önizle'),
                                ),
                              if (area == 'workspace') ...const [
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
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}
