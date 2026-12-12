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
  int fps = 30, resolution = 720;
  bool hevc = false, monitor = false;
  bool sound = false, listen = false;
  bool videoAvailable = Platform.isAndroid;

  Future<void> checkVideo() async {
    try {
      final enabled = await channel.invokeMethod<bool>('videoAvailable');
      if (mounted) setState(() => videoAvailable = enabled == true);
    } on PlatformException {
      if (mounted) setState(() => error = 'Video bileşeni denetlenemedi');
    } on MissingPluginException {
      if (mounted) setState(() => error = 'Windows köprüsü bulunamadı');
    }
  }

  Uint8List? image;
  bool reading = false, interactive = false;
  String? ticket;
  bool keyboard = false;
  Offset? origin;
  Offset last = Offset.zero;
  double aspect = 1;
  Timer? timer;
  bool expanded = false;
  int interval = 600;
  int lastBytes = 0;
  @override
  void initState() {
    super.initState();
    if (Platform.isWindows) checkVideo();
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
      ticket = null;
      interactive = false;
      origin = null;
      watching = null;
      keyboard = false;
      expanded = false;
      interval = 600;
    });
  }

  void watch() {
    setState(() {
      watching = peer;
      error = null;
    });
    final clock = Stopwatch()..start();
    int next = 0;
    int failures = 0;
    timer = Timer.periodic(const Duration(milliseconds: 200), (timer) async {
      if (clock.elapsedMilliseconds < next) return;
      if (reading || watching == null || origin != null || busy) return;
      reading = true;
      final started = clock.elapsedMilliseconds;
      try {
        final data = await command('view', {'peer': watching});
        if (!mounted || !timer.isActive) return;
        final pixels = base64Decode(data['image']);
        if (pixels.length < 3 ||
            pixels.length > 650000 ||
            pixels[0] != 255 ||
            pixels[1] != 216 ||
            pixels[2] != 255) {
          throw StateError('Geçersiz JPEG');
        }
        final buffer = await ui.ImmutableBuffer.fromUint8List(pixels);
        late double ratio;
        try {
          final descriptor = await ui.ImageDescriptor.encoded(buffer);
          try {
            if (descriptor.width < 1 ||
                descriptor.height < 1 ||
                descriptor.width > 1152 ||
                descriptor.height > 1152) {
              throw StateError('Kare boyutu desteklenmiyor');
            }
            ratio = descriptor.width / descriptor.height;
          } finally {
            descriptor.dispose();
          }
        } finally {
          buffer.dispose();
        }
        if (!mounted || !timer.isActive) return;
        setState(() {
          failures = 0;
          lastBytes = pixels.length;
          // Bound request frequency on a slow path. Never queue overlapping views.
          interval = ((clock.elapsedMilliseconds - started) * 2)
              .clamp(600, 3000)
              .toInt();
          next = started + interval;
          if (aspect != ratio) {
            origin = null;
            interactive = false;
          }
          image = pixels;
          ticket = data['ticket'];
          keyboard = data['keyboard'] == true;
          aspect = ratio;
          error = null;
        });
      } catch (_) {
        if (!mounted || !timer.isActive) return;
        next = clock.elapsedMilliseconds + 1000;
        if (++failures >= 3) {
          stop();
          setState(
            () => error =
                'İzleme durdu. Paylaşımı kontrol edip yeniden bağlanın.',
          );
          return;
        }
        setState(() {
          keyboard = false;
          interactive = false;
          expanded = false;
          image = null;
          ticket = null;
          origin = null;
          error = 'Güncel görüntü yok. Karşı cihazdaki paylaşımı kontrol edin.';
        });
      } finally {
        reading = false;
      }
    });
  }

  Future<void> grant([bool video = false]) async {
    if (Platform.isAndroid &&
        await channel.invokeMethod<bool>('gestures') != true) {
      if (mounted &&
          await details(
            context,
            'Dokunma izni',
            const Text(
              'Bu hizmet açık uygulamalarda dokunma ve kaydırma yapabilir. Android ayarlarında yalnızca TaigaSystemCloud · Dokunma hizmetini kendiniz etkinleştirin. Geri dönünce paylaşımı tekrar başlatın.',
            ),
            accept: 'Sistem ayarları',
          )) {
        await channel.invokeMethod<bool>('gestureSettings');
      }
      return;
    }
    if (mounted) share(true, video);
  }

  void gesture(Offset end, Size surface) {
    final first = origin;
    origin = null;
    final nonce = ticket;
    if (first == null || nonce == null || watching == null) return;
    List<int> scale(Offset p) => [
      (p.dx / surface.width * 10000).round(),
      (p.dy / surface.height * 10000).round(),
    ];
    final points = [
      ...scale(first),
      ...scale((first - end).distance < 5 ? first : end),
    ];
    if (points.any((p) => p < 300 || p > 9700)) {
      message('Sistem kenarlarında giriş kapalı');
      return;
    }
    final target = watching;
    ticket = null;
    run(() async {
      await command('input', {
        'peer': target,
        'ticket': nonce,
        'kind': 'gesture',
        'points': points,
      });
    });
  }

  Widget picture() {
    final content = Image.memory(
      image!,

      fit: BoxFit.contain,
      gaplessPlayback: true,
      errorBuilder: (_, e, s) => const Text('Kare açılamadı'),
    );
    if (!interactive) return InteractiveViewer(maxScale: 5, child: content);
    return Center(
      child: AspectRatio(
        aspectRatio: aspect,
        child: LayoutBuilder(
          builder: (context, box) => GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTapUp: (d) {
              origin = d.localPosition;
              gesture(d.localPosition, box.biggest);
            },
            onPanStart: (d) {
              origin = d.localPosition;
              last = d.localPosition;
            },
            onPanUpdate: (d) => last = d.localPosition,
            onPanCancel: () => origin = null,
            onPanEnd: (_) => gesture(last, box.biggest),
            child: content,
          ),
        ),
      ),
    );
  }

  void share([bool pointer = false, bool video = false]) => run(() async {
    final target = peer;
    if (target == null ||
        !await details(
          context,
          pointer ? 'Ekran ve dokunma izni ver?' : 'Ekranı paylaş?',
          Text(
            Platform.isWindows
                ? (pointer
                      ? '$target\nSeçeceğiniz pencereyi 5 dakika görebilir. Yalnızca pencere öndeyken tıklama ve standart metin alanına yazma izni verilir. Hassas pencere seçmeyin. Üstteki DURDUR düğmesini kullanın.'
                      : video && monitor
                      ? '$target\nSeçeceğiniz monitörün tamamı ve özel bilgiler dahil görünen her şey en fazla 5 dakika paylaşılır. DURDUR düğmesinden kapatın.'
                      : '$target\nSeçilen pencere 5 dakika paylaşılır. DURDUR düğmesinden kapatın.')
                : pointer
                ? '$target\nBu cihaz 5 dakika boyunca tüm ekranınızı görebilir, açık uygulamalarda dokunma ve kaydırma yapabilir. Hassas uygulamaları kapatın. Bildirimden durdurabilirsiniz.'
                : '$target\nBu cihaz ekranınızı ve görünen hassas bilgileri en fazla 5 dakika izleyebilir. Android bildiriminden paylaşımı durdurabilirsiniz.',
          ),
          accept: 'Sistem onayına git',
        ))
      return;
    final withSound = video && sound;
    if (withSound &&
        (!mounted ||
            !await details(
              context,
              'Sistem sesi de paylaşılsın mı?',
              Text(
                Platform.isWindows
                    ? 'Varsayılan çıkıştaki tüm uygulamalar ve özel konuşmalar duyulabilir. Seçili pencereyle sınırlanmaz. Mikrofon açılmaz.'
                    : 'Android 10+ üzerinde kayıt izni ve ekran onayı gerekir. Diğer uygulamaların izin verdiği medya sesleri de duyulabilir. Mikrofon açılmaz.',
              ),
              accept: 'Ses paylaşımına izin ver',
            )))
      return;
    if (!mounted) return;
    setState(() => sound = false);
    final ok = await channel.invokeMethod<bool>('project', {
      'sound': withSound,
      'peer': target,
      'pointer': pointer,
      'fps': video ? fps : 0,
      'resolution': resolution,
      'hevc': hevc,
      'monitor': video && monitor,
    });
    if (ok != true) throw StateError('Ekran paylaşımı onaylanmadı.');
  });
  @override
  Widget build(BuildContext context) => expanded && image != null
      ? SafeArea(
          child: Stack(
            fit: StackFit.expand,
            children: [
              picture(),
              Positioned(
                top: 8,
                right: 8,
                child: Material(
                  borderRadius: BorderRadius.circular(16),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      IconButton(
                        tooltip: 'Küçült',
                        icon: const Icon(Icons.fullscreen_exit),
                        onPressed: () => setState(() => expanded = false),
                      ),
                      IconButton(
                        tooltip: 'İzlemeyi bırak',
                        icon: const Icon(Icons.stop),
                        onPressed: stop,
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        )
      : ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(
              'Uzaktan erişim',
              style: Theme.of(context).textTheme.headlineSmall,
            ),
            const Text(
              'Video · Varsayılan yalnız izleme. JPEG uyumluluk modu en fazla 2 kare/sn. Giriş ayrı onay gerektirir.',
            ),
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
            if (Platform.isWindows && !videoAvailable)
              const Text('Bu oturumda Windows video bileşeni kullanılamıyor.'),
            if (videoAvailable &&
                peer != null &&
                widget.viewer == null &&
                watching == null)
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text('Canlı video · H.264 / H.265'),
                      if (Platform.isWindows)
                        SwitchListTile(
                          title: const Text('Monitörün tamamını paylaş'),
                          subtitle: Text(
                            monitor
                                ? 'Seçilen monitördeki tüm içerikler görünür.'
                                : 'Yalnızca seçilen pencere.',
                          ),
                          value: monitor,
                          onChanged: busy
                              ? null
                              : (v) => setState(() => monitor = v),
                        ),
                      const Text(
                        'Çözünürlük üst sınırdır. Gerçek kare hızı kodek ve ağa bağlıdır. İzleyici 30 saniye boyunca bağlı değilse paylaşım kapanır. Yön değişiminde yeniden izin verin.',
                      ),
                      Wrap(
                        spacing: 16,
                        children: [
                          DropdownButton<int>(
                            value: fps,
                            items: [
                              for (final v in [30, 60])
                                DropdownMenuItem(
                                  value: v,
                                  child: Text('$v FPS hedef'),
                                ),
                            ],
                            onChanged: (v) => setState(() => fps = v!),
                          ),
                          DropdownButton<int>(
                            value: resolution,
                            items: [
                              for (final v in [720, 1080, 1440])
                                DropdownMenuItem(
                                  value: v,
                                  child: Text('${v}p'),
                                ),
                            ],
                            onChanged: (v) => setState(() => resolution = v!),
                          ),
                          DropdownButton<bool>(
                            value: hevc,
                            items: const [
                              DropdownMenuItem(
                                value: false,
                                child: Text('H.264'),
                              ),
                              DropdownMenuItem(
                                value: true,
                                child: Text('H.265'),
                              ),
                            ],
                            onChanged: (v) => setState(() => hevc = v!),
                          ),
                        ],
                      ),
                      SwitchListTile(
                        title: const Text('Paylaşırken sistem sesini ekle'),
                        subtitle: const Text(
                          'Yalnız bu paylaşım için · Mono PCM yaklaşık 768 kbit/sn ek veri',
                        ),
                        value: sound,
                        onChanged: busy
                            ? null
                            : (v) => setState(() => sound = v),
                      ),
                      SwitchListTile(
                        title: const Text(
                          'İzlerken karşı cihazın sesini oynat',
                        ),
                        subtitle: const Text(
                          'Karşı tarafta ayrı ses onayı gerekir. Yankı için kulaklık kullanın.',
                        ),
                        value: listen,
                        onChanged: busy
                            ? null
                            : (v) => setState(() => listen = v),
                      ),
                      Wrap(
                        spacing: 12,
                        children: [
                          FilledButton(
                            onPressed: busy ? null : () => share(false, true),
                            child: Text(
                              sound
                                  ? 'Video ve ses paylaş'
                                  : 'Yalnız video paylaş',
                            ),
                          ),
                          if (!monitor)
                            OutlinedButton(
                              onPressed: busy ? null : () => grant(true),
                              child: Text(
                                Platform.isWindows
                                    ? 'Video, tıklama ve metin izni'
                                    : 'Video ve dokunma izni',
                              ),
                            ),
                          OutlinedButton(
                            onPressed: busy
                                ? null
                                : () => run(() async {
                                    if (await channel.invokeMethod<bool>(
                                          'viewVideo',
                                          {'peer': peer, 'listen': listen},
                                        ) !=
                                        true)
                                      throw StateError('İzleyici açılamadı');
                                  }),
                            child: const Text('Video izle'),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
              ),
            if (peer != null)
              Wrap(
                spacing: 10,
                children: [
                  if ((Platform.isAndroid || Platform.isWindows) &&
                      widget.viewer == null)
                    OutlinedButton(
                      onPressed: busy ? null : share,
                      child: const Text('JPEG paylaş'),
                    ),
                  if ((Platform.isAndroid || Platform.isWindows) &&
                      widget.viewer == null)
                    OutlinedButton(
                      onPressed: busy ? null : grant,
                      child: Text(
                        Platform.isWindows
                            ? 'Tıklama ve metne izin ver'
                            : 'Dokunma izniyle paylaş',
                      ),
                    ),
                  FilledButton(
                    onPressed: watching == null ? watch : stop,
                    child: Text(
                      watching == null ? 'JPEG izle' : 'İzlemeyi bırak',
                    ),
                  ),
                ],
              ),
            if (keyboard && ticket != null && watching != null)
              OutlinedButton.icon(
                icon: const Icon(Icons.keyboard),
                label: const Text('Odaktaki alana yaz'),
                onPressed: () async {
                  final target = watching;
                  final value = await ask(
                    context,
                    'Standart Windows metin alanı',
                  );
                  if (value == null || !mounted || target != watching) return;
                  final nonce = ticket;
                  if (nonce == null) {
                    message('Güncel görüntü yok');
                    return;
                  }
                  ticket = null;
                  run(() async {
                    await command('input', {
                      'peer': target,
                      'ticket': nonce,
                      'kind': 'text',
                      'text': value,
                    });
                  });
                },
              ),
            if (ticket != null || interactive)
              SwitchListTile(
                value: interactive,
                onChanged: (v) => setState(() {
                  interactive = v;
                  origin = null;
                }),
                title: const Text('Tıklama ve kaydırmayı gönder'),
              ),
            if (image != null)
              TextButton.icon(
                onPressed: () => setState(() => expanded = true),
                icon: const Icon(Icons.fullscreen),
                label: Text(
                  'Genişlet · ${size(lastBytes)} / kare · $interval ms hedef',
                ),
              ),
            status,
            if (image != null)
              SizedBox(
                height: MediaQuery.sizeOf(context).height * 0.65,
                child: picture(),
              ),
          ],
        );
}
