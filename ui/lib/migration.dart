part of 'main.dart';

class MigrationRoom extends StatefulWidget {
  final List peers;
  const MigrationRoom(this.peers, {super.key});
  @override
  State<MigrationRoom> createState() => _MigrationRoomState();
}

class _MigrationRoomState extends State<MigrationRoom>
    with Operations<MigrationRoom> {
  String peer = '', path = '';
  Map? review;
  List batches = [];
  @override
  void initState() {
    super.initState();
    run(refresh);
  }

  Future<void> refresh() async {
    batches = await command('migrationStatus') as List;
  }

  void inspect() => run(() async {
    review = null;
    review = await command('migration', {'peer': peer, 'path': path});
  });
  void begin() => run(() async {
    final check = review!;
    if (!await details(
          context,
          'Kopyalamayı başlat?',
          Text(
            "${check['total']} dosya · ${size(check['bytes'])}\nKaynak · $peer\nKlasör · ${path.isEmpty ? 'Paylaşım kökü' : path}\nHedef · Bu cihazın Gelenler klasörü\nKaynak dosyalar silinmez.",
          ),
          accept: 'Tekrar denetle ve kopyala',
        ) ||
        !mounted)
      return;
    review = null;
    final job = await command('migration', {
      'peer': peer,
      'path': path,
      'digest': check['digest'],
      'confirm': true,
    });
    message("Aktarim-${job['batch']} · ${job['count']} dosya kuyruğa eklendi.");
    await refresh();
  });
  @override
  Widget build(BuildContext context) {
    final valid = widget.peers.any((p) => p['id'] == peer);
    final plan = valid ? review : null;
    return ListView(
      padding: const EdgeInsets.all(20),
      children: [
        Text(
          'Yeni cihaza kopyala',
          style: Theme.of(context).textTheme.headlineSmall,
        ),
        const SizedBox(height: 12),
        const Text(
          'Yeni cihazda bu ekranı açın. Eski cihazda yalnız taşımak istediğiniz klasörü bu cihazla paylaşın. Kimlik ve uygulama ayarları taşınmaz. Bu işlem bağımsız yedek oluşturmaz.',
        ),
        choosePeer(widget.peers, peer, (v) {
          if (!busy)
            setState(() {
              peer = v ?? '';
              review = null;
            });
        }),
        TextField(
          enabled: !busy,
          decoration: const InputDecoration(
            labelText: 'Alt klasör · tüm paylaşım için boş bırakın',
            hintText: 'Belgeler/Projeler',
          ),
          onChanged: (v) => setState(() {
            path = v.trim();
            review = null;
          }),
        ),
        const SizedBox(height: 12),
        OutlinedButton.icon(
          onPressed: busy || !valid ? null : inspect,
          icon: const Icon(Icons.folder_open),
          label: const Text('Dosyaları ve boş alanı incele'),
        ),
        status,
        if (plan != null)
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    "${plan['total']} dosya · ${size(plan['bytes'])}",
                    style: Theme.of(context).textTheme.titleLarge,
                  ),
                  Text(
                    "Önbellek dahil alan tahmini · ${size(plan['required'])}\nBoş alan · ${size(plan['free'])}",
                  ),
                  const Divider(),
                  for (final item in plan['sample'])
                    Text(item, overflow: TextOverflow.ellipsis),
                  if (plan['total'] > 8)
                    Text("ve ${plan['total'] - 8} dosya daha"),
                  const SizedBox(height: 12),
                  if (plan['required'] > plan['free'])
                    const Text(
                      'Yetersiz boş alan. Daha küçük bir alt klasör seçin.',
                    )
                  else
                    FilledButton(
                      onPressed: busy ? null : begin,
                      child: const Text('Kopyayı incele ve onayla'),
                    ),
                ],
              ),
            ),
          ),
        ListTile(
          title: const Text('Son taşıma işlemleri'),
          subtitle: const Text(
            'Duraklatma, iptal ve hatalar için Aktarımlar bölümünü açın.',
          ),
          trailing: IconButton(
            onPressed: busy ? null : () => run(refresh),
            tooltip: 'Yenile',
            icon: const Icon(Icons.refresh),
          ),
        ),
        for (final b in batches)
          Card(
            child: ListTile(
              leading: Icon(
                b['done'] == b['total']
                    ? Icons.verified_outlined
                    : Icons.folder_copy_outlined,
              ),
              title: Text("Aktarim-${b['id']} · ${short(b['peer'])}"),
              subtitle: Text(
                "${b['done']} / ${b['total']} doğrulandı · ${b['failed']} başarısız · ${b['cancelled']} iptal",
              ),
            ),
          ),
      ],
    );
  }
}
