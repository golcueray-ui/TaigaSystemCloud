part of 'main.dart';

class ScreenRoom extends StatefulWidget {
  final List peers;
  final String? viewer;
  const ScreenRoom(this.peers, this.viewer, {super.key});
  @override
  State<ScreenRoom> createState() => _ScreenRoomState();
}

class _ScreenRoomState extends State<ScreenRoom>
    with Operations<ScreenRoom>, WidgetsBindingObserver {
  static const channel = MethodChannel('taiga/platform');
  String? peer, watching;
  Uint8List? image;
  bool reading = false;
  Timer? timer;
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state != AppLifecycleState.resumed && watching != null) stop();
  }

  @override
  void didUpdateWidget(ScreenRoom old) {
    super.didUpdateWidget(old);
    if (peer != null && !widget.peers.any((p) => p['id'] == peer)) {
      peer = null;
      stop();
    }
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    timer?.cancel();
    super.dispose();
  }

  void stop() {
    timer?.cancel();
    setState(() {
      image = null;
      watching = null;
    });
  }

  void watch() {
    setState(() {
      watching = peer;
      error = null;
    });
    timer = Timer.periodic(const Duration(milliseconds: 600), (timer) async {
      if (reading || watching == null) return;
      reading = true;
      try {
        final data = await command('frame', {'peer': watching});
        if (!mounted || !timer.isActive) return;
        final pixels = base64Decode(data);
        setState(() {
          image = pixels;
          error = null;
        });
      } catch (_) {
        if (mounted && timer.isActive)
          setState(() {
            image = null;
            error =
                'Güncel görüntü yok. Karşı cihazdaki paylaşımı kontrol edin.';
          });
      } finally {
        reading = false;
      }
    });
  }

  void share() => run(() async {
    final target = peer;
    if (target == null ||
        !await details(
          context,
          'Ekranı paylaş?',
          Text(
            '$target\nBu cihaz ekranınızı ve görünen hassas bilgileri en fazla 5 dakika izleyebilir. Android bildiriminden paylaşımı durdurabilirsiniz.',
          ),
          accept: 'Sistem onayına git',
        ))
      return;
    final ok = await channel.invokeMethod<bool>('project', {'peer': target});
    if (ok != true) throw StateError('Ekran paylaşımı onaylanmadı.');
  });
  @override
  Widget build(BuildContext context) => ListView(
    padding: const EdgeInsets.all(16),
    children: [
      Text(
        'Uzaktan görüntüleme',
        style: Theme.of(context).textTheme.headlineSmall,
      ),
      const Text('Yalnızca görüntü · Android kaynak · En fazla 2 kare/sn'),
      if (widget.viewer != null)
        Card(
          child: ListTile(
            title: Text('İzleyen · ${short(widget.viewer!)}'),
            trailing: TextButton(
              onPressed: () => run(() async {
                await command('screenStop');
                await channel.invokeMethod<void>('stopProjection');
              }),
              child: const Text('Durdur'),
            ),
          ),
        ),
      choosePeer(widget.peers, peer, (v) {
        stop();
        setState(() => peer = v);
      }),
      if (peer != null)
        Wrap(
          spacing: 10,
          children: [
            if (Platform.isAndroid && widget.viewer == null)
              OutlinedButton(
                onPressed: busy ? null : share,
                child: const Text('Ekranımı paylaş'),
              ),
            FilledButton(
              onPressed: watching == null ? watch : stop,
              child: Text(watching == null ? 'İzle' : 'İzlemeyi bırak'),
            ),
          ],
        ),
      status,
      if (image != null)
        SizedBox(
          height: MediaQuery.sizeOf(context).height * 0.65,
          child: InteractiveViewer(
            maxScale: 5,
            child: Image.memory(
              image!,
              cacheWidth: 960,
              fit: BoxFit.contain,
              gaplessPlayback: true,
              errorBuilder: (_, e, s) => const Text('Kare açılamadı'),
            ),
          ),
        ),
    ],
  );
}
