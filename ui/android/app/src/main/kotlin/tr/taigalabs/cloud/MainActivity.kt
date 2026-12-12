package tr.taigalabs.cloud

import android.content.Intent
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.BatteryManager
import android.net.wifi.WifiManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import java.util.concurrent.Executors
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class MainActivity : FlutterActivity() {
    private external fun prepare(home: String, key: ByteArray, create: Boolean): Boolean
    private val worker = Executors.newSingleThreadExecutor()
    private val vault = VaultDocuments(this, worker)
    private var multicast: WifiManager.MulticastLock? = null
    private var tone: android.media.Ringtone? = null
    private fun silence() {
        tone?.stop()
        tone = null
    }

    private val apps by lazy { AppCatalog(this) }
    private val trees by lazy { TreeAccess(applicationContext) }
    private var treeResult: MethodChannel.Result? = null
    private var viewer: VideoViewer? = null
    private var fps = 0
    private var limit = 720
    private var hevc = false
    private var sound = false
    private var pointer = false
    private var pendingViewer: String? = null
    private var pendingResult: MethodChannel.Result? = null
    private fun consent() {
        val manager = getSystemService(MediaProjectionManager::class.java)
        if (manager == null) { finishConsent(false); return }
        runCatching {
            val request = if (pointer && Build.VERSION.SDK_INT >= 34) {
                manager.createScreenCaptureIntent(android.media.projection.MediaProjectionConfig.createConfigForDefaultDisplay())
            } else manager.createScreenCaptureIntent()
            startActivityForResult(request, 4650)
        }
            .onFailure { finishConsent(false) }
    }
    private fun finishConsent(ok: Boolean) {
        pendingResult?.success(ok)
        pendingResult = null
        pendingViewer = null
    }
    override fun onRequestPermissionsResult(code: Int, names: Array<out String>, results: IntArray) {
        super.onRequestPermissionsResult(code, names, results)
        if (code == 4651 && pendingViewer != null) {
            if (results.isNotEmpty() && results.all { it == android.content.pm.PackageManager.PERMISSION_GRANTED }) consent()
            else finishConsent(false)
        }
    }
    override fun onActivityResult(code: Int, status: Int, data: Intent?) {
        super.onActivityResult(code, status, data)
        if (vault.selected(code, status, data)) return
        if (code == 4652) {
            val callback = treeResult ?: return
            treeResult = null
            val uri = data?.data
            if (status != RESULT_OK || uri == null) callback.success(false)
            else runCatching { trees.persist(uri) }
                .onSuccess { callback.success(true) }
                .onFailure { callback.error("tree", "Kalıcı okuma izni alınamadı", null) }
            return
        }
        if (code != 4650 || pendingViewer == null) return
        if (status != RESULT_OK || data == null) { finishConsent(false); return }
        val intent = Intent(this, ProjectionService::class.java)
            .putExtra("fps", fps).putExtra("limit", limit).putExtra("hevc", hevc)
            .putExtra("sound", sound).putExtra("pointer", pointer).putExtra("peer", pendingViewer).putExtra("consent", data)
        finishConsent(runCatching {
            if (Build.VERSION.SDK_INT >= 26) startForegroundService(intent) else startService(intent)
        }.isSuccess)
    }
    private var reader: MediaReader? = null
    private var started = false

    override fun configureFlutterEngine(engine: FlutterEngine) {
        super.configureFlutterEngine(engine)
        MethodChannel(engine.dartExecutor.binaryMessenger, "taiga/platform").setMethodCallHandler { call, result ->
            if (call.method == "phoneCompose" || call.method == "publicCounts" || call.method == "alertSettings") {
                if (started) phoneHandoff(call, result) else result.error("phone", "Oturum gerekli", null)
                return@setMethodCallHandler
            }
            if (call.method == "vaultDocument") {
                val pass = call.argument<ByteArray>("password") ?: byteArrayOf()
                val encrypt = call.argument<Boolean>("encrypt")
                if (!started || encrypt == null) {
                    pass.fill(0)
                    result.error("vault", "Yerel oturum gerekli", null)
                } else vault.start(encrypt, pass, result)
                return@setMethodCallHandler
            }
            if (call.method in setOf("apps", "appDetails", "appStore")) {
                if (!started || isFinishing || isDestroyed) {
                    result.error("apps", "Cihaz kapalı", null)
                } else if (call.method != "apps") {
                    result.success(runCatching { check(hasWindowFocus()); apps.details(requireNotNull(call.argument<String>("package")), call.method == "appStore") }.isSuccess)
                } else worker.execute {
                    val rows = runCatching { apps.list() }
                    runOnUiThread {
                        rows.fold({ result.success(it) }, { result.error("apps", "Liste alınamadı", null) })
                    }
                }
                return@setMethodCallHandler
            }
            if (call.method == "tree") {
                val op = call.argument<String>("op").orEmpty()
                val index = call.argument<Int>("index") ?: 0
                if (!started || Build.VERSION.SDK_INT < 26 || treeResult != null) {
                    result.error("tree", "Klasör seçimi kullanılamıyor", null)
                } else if (op == "grant") {
                    treeResult = result
                    runCatching {
                        startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(
                            Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
                        ), 4652)
                    }.onFailure {
                        treeResult = null
                        result.error("tree", "Klasör seçici açılamadı", null)
                    }
                } else worker.execute {
                    val value = runCatching { trees.execute(op, index) }
                    runOnUiThread {
                        value.fold({ result.success(it) }, {
                            result.error("tree", "Klasör, ad çakışması, izin veya boş alanı kontrol edin", null)
                        })
                    }
                }
                return@setMethodCallHandler
            }
            if (call.method == "media") {
                result.success(runCatching {
                    reader?.close()
                    val request = org.json.JSONObject(requireNotNull(call.argument<String>("request")))
                    val current = MediaReader(this, request)
                    reader = current
                    current.show(request.getString("kind"))
                }.onFailure { reader?.close() }.isSuccess)
                return@setMethodCallHandler
            }
            if (call.method == "silence") {
                silence()
                result.success(null)
                return@setMethodCallHandler
            }
            if (call.method == "ring") {
                val ok = runCatching {
                    check(hasWindowFocus() && !isFinishing && !isDestroyed)
                    val sound = getSystemService(android.media.AudioManager::class.java)!!
                    check(sound.ringerMode == android.media.AudioManager.RINGER_MODE_NORMAL)
                    check(sound.getStreamVolume(android.media.AudioManager.STREAM_RING) > 0)
                    val uri = android.media.RingtoneManager.getDefaultUri(android.media.RingtoneManager.TYPE_RINGTONE)
                    val ring = requireNotNull(android.media.RingtoneManager.getRingtone(this, uri))
                    silence()
                    tone = ring
                    ring.play()
                    window.decorView.postDelayed({ if (tone === ring) silence() }, 12000L)
                    ring.isPlaying
                }.getOrDefault(false)
                result.success(ok)
                return@setMethodCallHandler
            }
            if (call.method == "gestures") {
                result.success(GestureService.available())
                return@setMethodCallHandler
            }
            if (call.method == "gestureSettings") {
                result.success(runCatching {
                    startActivity(Intent(android.provider.Settings.ACTION_ACCESSIBILITY_SETTINGS))
                }.isSuccess)
                return@setMethodCallHandler
            }
            if (call.method == "viewVideo") {
                result.success(runCatching {
                    check(started && hasWindowFocus() && !isDestroyed)
                    viewer?.close()
                    val input = MethodChannel(engine.dartExecutor.binaryMessenger, "taiga/video-input")
                    viewer = VideoViewer(this, requireNotNull(call.argument<String>("peer")), call.argument<Boolean>("listen") == true) { event ->
                        input.invokeMethod("input",event)
                    }
                    viewer!!.show()
                }.isSuccess)
                return@setMethodCallHandler
            }
            if (call.method == "project") {
                if (!started || pendingViewer != null || Build.VERSION.SDK_INT < 24) {
                    result.success(false)
                    return@setMethodCallHandler
                }
                pointer = call.argument<Boolean>("pointer") == true
                fps = call.argument<Int>("fps") ?: 0
                limit = call.argument<Int>("resolution") ?: 720
                hevc = call.argument<Boolean>("hevc") == true
                if (pointer && !GestureService.available()) {
                    result.success(false)
                    return@setMethodCallHandler
                }
                pendingViewer = call.argument<String>("peer")
                pendingResult = result
                sound = fps != 0 && call.argument<Boolean>("sound") == true
                if (sound && Build.VERSION.SDK_INT < 29) {
                    finishConsent(false)
                    return@setMethodCallHandler
                }
                val required = mutableListOf<String>()
                if (Build.VERSION.SDK_INT >= 33) required.add(android.Manifest.permission.POST_NOTIFICATIONS)
                if (sound) required.add(android.Manifest.permission.RECORD_AUDIO)
                val missing = required.filter { checkSelfPermission(it) != android.content.pm.PackageManager.PERMISSION_GRANTED }
                if (missing.isNotEmpty()) {
                    requestPermissions(missing.toTypedArray(), 4651)
                } else consent()
                return@setMethodCallHandler
            }
            if (call.method == "stopProjection") {
                stopService(Intent(this, ProjectionService::class.java))
                result.success(null)
                return@setMethodCallHandler
            }
            if (call.method == "mediaKey" || call.method == "mediaMuted") {
                val audio = getSystemService(android.media.AudioManager::class.java)
                if (!hasWindowFocus() || !started || audio == null) {
                    result.error("media", "Ses denetimi kullanılamıyor", null)
                } else if (call.method == "mediaMuted") {
                    result.success(audio.isStreamMute(android.media.AudioManager.STREAM_MUSIC))
                } else result.success(runCatching {
                    val key = when (call.argument<String>("action")) {
                        "play" -> android.view.KeyEvent.KEYCODE_MEDIA_PLAY
                        "pause" -> android.view.KeyEvent.KEYCODE_MEDIA_PAUSE
                        "next" -> android.view.KeyEvent.KEYCODE_MEDIA_NEXT
                        "previous" -> android.view.KeyEvent.KEYCODE_MEDIA_PREVIOUS
                        else -> error("Geçersiz medya tuşu")
                    }
                    for (op in listOf(android.view.KeyEvent.ACTION_DOWN, android.view.KeyEvent.ACTION_UP)) {
                        audio.dispatchMediaKeyEvent(android.view.KeyEvent(op,key))
                    }
                }.isSuccess)
                return@setMethodCallHandler
            }
            if (call.method == "mediaVolume") {
                result.success(runCatching {
                    check(hasWindowFocus() && started)
                    val dir = requireNotNull(call.argument<Int>("direction"))
                    require(dir == -1 || dir == 1)
                    val audio = requireNotNull(getSystemService(android.media.AudioManager::class.java))
                    check(!audio.isVolumeFixed)
                    audio.adjustStreamVolume(android.media.AudioManager.STREAM_MUSIC, dir, android.media.AudioManager.FLAG_SHOW_UI)
                }.isSuccess)
                return@setMethodCallHandler
            }
            if (call.method == "power") {
                val status = runCatching {
                    val memory = android.app.ActivityManager.MemoryInfo()
                    if (call.argument<Boolean>("memory") == true) getSystemService(android.app.ActivityManager::class.java)?.getMemoryInfo(memory)
                    val battery = getSystemService(BatteryManager::class.java)
                    val power = getSystemService(android.os.PowerManager::class.java)
                    val temperature = registerReceiver(null, android.content.IntentFilter(Intent.ACTION_BATTERY_CHANGED))
                        ?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, Int.MIN_VALUE)?.takeIf { it in -500..1000 }
                    val network = getSystemService(ConnectivityManager::class.java)
                    val caps = network?.activeNetwork?.let { network.getNetworkCapabilities(it) }
                    mapOf(
                        "temperature" to temperature,
                        "thermal" to if (Build.VERSION.SDK_INT >= 29) power?.currentThermalStatus else null,
                        "networkId" to network?.activeNetwork?.networkHandle,
                        "memory" to memory.totalMem.takeIf { it > 0 },
                        "available" to memory.availMem.takeIf { memory.totalMem > 0 },
                        "charging" to (battery?.isCharging == true),
                        "battery" to battery?.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY),
                        "wifi" to (caps?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true)
                    )
                }.getOrNull()
                result.success(status)
                return@setMethodCallHandler
            }
            if (call.method != "unlock") {
                result.notImplemented()
                return@setMethodCallHandler
            }
            worker.execute {
                val ok = runCatching { System.loadLibrary("taiga_lan"); unlock() }.getOrDefault(false)
                runOnUiThread {
                    started = ok
                    if (ok && !isFinishing && !isDestroyed) enableDiscovery()
                    result.success(ok)
                }
            }
        }
    }

    private fun enableDiscovery() {
        if (!started || multicast?.isHeld == true) return
        runCatching {
            val wifi = applicationContext.getSystemService(WifiManager::class.java)
            multicast = wifi?.createMulticastLock("TaigaLabs.LAN")?.apply {
                setReferenceCounted(false)
                acquire()
            }
        }
    }

    override fun onResume() { super.onResume(); enableDiscovery() }
    override fun onPause() {
        PublicCounts.cancel()
        viewer?.close()
        viewer = null
        reader?.close()
        reader = null
        silence()
        if (multicast?.isHeld == true) multicast?.release()
        super.onPause()
    }
    override fun onDestroy() {
        vault.close()
        worker.shutdown()
        super.onDestroy()
    }

    private fun unlock(): Boolean {
        val alias = "tr.taigalabs.cloud.wrap.v1"
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val home = File(noBackupFilesDir, "taiga")
        check(home.isDirectory || home.mkdirs())
        val wrapped = AtomicFile(File(home, "device.key"))
        val create = !wrapped.baseFile.exists()
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        val secret = if (create) {
            check(!store.containsAlias(alias) && !File(home, "device.tsc").exists())
            val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
            generator.init(KeyGenParameterSpec.Builder(alias,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
            cipher.init(Cipher.ENCRYPT_MODE, generator.generateKey())
            val data = ByteArray(32).also { SecureRandom().nextBytes(it) }
            try {
                check(cipher.iv.size == 12)
                val blob = cipher.iv + cipher.doFinal(data)
                val stream = wrapped.startWrite()
                try {
                    stream.write(blob)
                    wrapped.finishWrite(stream)
                } catch (e: Exception) {
                    wrapped.failWrite(stream)
                    throw e
                }
                check(wrapped.readFully().contentEquals(blob))
                data
            } catch (e: Exception) {
                data.fill(0)
                throw e
            }
        } else {
            val blob = wrapped.readFully()
            check(blob.size == 60)
            val key = store.getKey(alias, null) as SecretKey
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, blob, 0, 12))
            cipher.doFinal(blob, 12, blob.size - 12)
        }
        return try { prepare(home.absolutePath, secret, create) } finally { secret.fill(0) }
    }
}
