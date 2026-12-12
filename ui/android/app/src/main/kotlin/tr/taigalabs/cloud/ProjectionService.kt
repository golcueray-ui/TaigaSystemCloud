package tr.taigalabs.cloud

import android.app.*
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.PixelFormat
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.ImageReader
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.*
import java.io.ByteArrayOutputStream
import kotlin.math.max

// Started only by a fresh system picker result. No persistent capture tokens.
class ProjectionService : Service() {
    private external fun begin(peer: String, pointer: Boolean): Boolean
    private external fun pollGesture(): String?
    private external fun frame(bytes: ByteArray): Boolean
    private external fun packet(bytes: ByteArray): Boolean
    private external fun feedback(): Int
    private var lastViewer = 0L
    private var lastFeedback = 0L
    private var encoder: VideoEncoder? = null
    private external fun soundBegin(peer: String): Long
    private external fun soundPcm(serial: Long, bytes: ByteArray?): Boolean
    private var serial = 0L
    private var playback: PlaybackSound? = null
    private external fun end()
    private var projection: MediaProjection? = null
    private var display: VirtualDisplay? = null
    private var reader: ImageReader? = null
    private val main = Handler(Looper.getMainLooper())
    private val thread = HandlerThread("TaigaProjection")
    private var last = 0L
    private var quality = 68
    private var granted = false
    private var pointer = false
    private var sizeConfirmed = false
    private var width = 0
    private var height = 0
    private val poll = object : Runnable {
        override fun run() {
            if (!granted) return
            encoder?.let {
                val now = SystemClock.elapsedRealtime()
                if (now - lastFeedback < 900) return@let
                lastFeedback = now
                val status = feedback()
                if (status > 0) lastViewer = now
                if (status < 0 || now - lastViewer >= 30_000L ||
                    getSystemService(KeyguardManager::class.java)?.isKeyguardLocked != false) {
                    finishSharing()
                    return
                }
                if (Build.VERSION.SDK_INT >= 29 && serial != 0L) {
                    if (status > 0 && soundPcm(serial, null)) {
                        if (playback?.active() != true) {
                            val key = serial
                            playback = PlaybackSound(requireNotNull(projection), { bytes -> soundPcm(key, bytes) }, {
                                main.post {
                                    if (granted && key == serial) {
                                        android.widget.Toast.makeText(this@ProjectionService,"Medya sesi açılamadı",android.widget.Toast.LENGTH_LONG).show()
                                        finishSharing()
                                    }
                                }
                            }).also { capture -> capture.start() }
                        }
                    } else {
                        playback?.close()
                        playback = null
                    }
                }
                it.update(status)
            }
            val event = pollGesture()
            if (event == "stop" || (pointer && (!GestureService.available() ||
                getSystemService(KeyguardManager::class.java)?.isKeyguardLocked != false))) {
                finishSharing()
                return
            }
            if (event != null && pointer && sizeConfirmed) {
                runCatching { GestureService.send(event, width, height) }
            }
            main.postDelayed(this, if (pointer) 100L else 1000L)
        }
    }
    override fun onConfigurationChanged(config: android.content.res.Configuration) {
        super.onConfigurationChanged(config)
        if (pointer || encoder != null) finishSharing()
    }
    private val callback = object : MediaProjection.Callback() {
        override fun onCapturedContentResize(w: Int, h: Int) {
            if (pointer) {
                sizeConfirmed = w == width && h == height
                if (!sizeConfirmed) finishSharing()
            }
        }
        override fun onStop() { finishSharing() }
    }

    override fun onBind(intent: Intent?) = null
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent == null || intent.action == "stop") {
            finishSharing()
            return START_NOT_STICKY
        }
        if (projection != null) return START_NOT_STICKY
        runCatching {
            val sound = intent.getBooleanExtra("sound", false)
            if (sound) check(Build.VERSION.SDK_INT >= 29 && intent.getIntExtra("fps",0) != 0 &&
                checkSelfPermission(android.Manifest.permission.RECORD_AUDIO) == android.content.pm.PackageManager.PERMISSION_GRANTED)
            pointer = intent.getBooleanExtra("pointer", false)
            val peer = requireNotNull(intent.getStringExtra("peer"))
            @Suppress("DEPRECATION")
            val consent = requireNotNull(intent.getParcelableExtra<Intent>("consent"))
            val notifications = getSystemService(NotificationManager::class.java)!!
            val channel = "taiga.display"
            check(notifications.areNotificationsEnabled())
            if (Build.VERSION.SDK_INT >= 26) {
                notifications.createNotificationChannel(NotificationChannel(channel, "Ekran paylaşımı", NotificationManager.IMPORTANCE_LOW))
                check(notifications.getNotificationChannel(channel).importance != NotificationManager.IMPORTANCE_NONE)
            }
            val stop = PendingIntent.getService(this, 41,
                Intent(this, ProjectionService::class.java).setAction("stop"),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            @Suppress("DEPRECATION")
            val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, channel) else Notification.Builder(this)
            val notification = builder.setContentTitle(if (pointer) "TaigaSystemCloud · Dokunma izni açık" else "TaigaSystemCloud · Ekran paylaşılıyor")
                .setContentText("İzleyen " + peer.take(12) + "… · En fazla 5 dakika" + if (sound) " · Medya sesi açık" else "")
                .setSmallIcon(android.R.drawable.ic_menu_view).setOngoing(true)
                .addAction(Notification.Action.Builder(null, "Durdur", stop).build()).build()
            if (Build.VERSION.SDK_INT >= 29) {
                startForeground(41, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION)
            } else startForeground(41, notification)
            val manager = getSystemService(MediaProjectionManager::class.java)!!
            val token = requireNotNull(manager.getMediaProjection(Activity.RESULT_OK, consent))
            projection = token
            token.registerCallback(callback, main)
            check(begin(peer, pointer))
            granted = true
            if (sound) {
                serial = soundBegin(peer)
                check(serial != 0L)
            }
            val metrics = android.util.DisplayMetrics()
            @Suppress("DEPRECATION")
            getSystemService(android.view.WindowManager::class.java)!!.defaultDisplay.getRealMetrics(metrics)
            width = metrics.widthPixels
            height = metrics.heightPixels
            sizeConfirmed = Build.VERSION.SDK_INT < 34
            main.post(poll)
            val factor = max(1.0, max(metrics.widthPixels, metrics.heightPixels) / 960.0)
            val w = (metrics.widthPixels / factor).toInt()
            val h = (metrics.heightPixels / factor).toInt()
            thread.start()
            val fps = intent.getIntExtra("fps", 0)
            if (fps != 0) {
                check(fps == 30 || fps == 60)
                val limit = intent.getIntExtra("limit", 720)
                check(limit in listOf(720, 1080, 1440))
                val ratio = maxOf(1.0, minOf(width, height).toDouble()/limit,
                    maxOf(width,height).toDouble()/(limit*16/9))
                val vw = (width/ratio).toInt()/16*16
                val vh = (height/ratio).toInt()/16*16
                val live = VideoEncoder(::packet) { main.post { finishSharing() } }
                lastViewer = SystemClock.elapsedRealtime()
                encoder = live
                val input = live.start(vw, vh, fps, intent.getBooleanExtra("hevc",false), Handler(thread.looper))
                display = requireNotNull(token.createVirtualDisplay("TaigaLabs Video", vw, vh, metrics.densityDpi,
                    DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, input, null, main))
                main.postDelayed({ finishSharing() }, 300_000L)
                return START_NOT_STICKY
            }
            val images = ImageReader.newInstance(w, h, PixelFormat.RGBA_8888, 2)
            reader = images
            images.setOnImageAvailableListener({ source ->
                runCatching {
                    source.acquireLatestImage()?.use { image ->
                        val now = SystemClock.elapsedRealtime()
                        if (now - last < 500) return@use
                        last = now
                        val plane = image.planes.first()
                        check(plane.pixelStride == 4)
                        val bitmap = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
                        try {
                            val pixels = java.nio.ByteBuffer.allocateDirect(w * h * 4)
                            val buffer = plane.buffer
                            for (y in 0 until h) {
                                val start = y * plane.rowStride
                                buffer.limit(start + w * 4)
                                buffer.position(start)
                                pixels.put(buffer)
                            }
                            pixels.rewind()
                            bitmap.copyPixelsFromBuffer(pixels)
                            val jpeg = ByteArrayOutputStream()
                            while (true) {
                                jpeg.reset()
                                check(bitmap.compress(Bitmap.CompressFormat.JPEG, quality, jpeg))
                                if (jpeg.size() <= 650_000 || quality <= 32) break
                                quality = max(32, quality - 18)
                            }
                            quality = when {
                                jpeg.size() > 180_000 -> max(32, quality - 8)
                                jpeg.size() < 90_000 -> minOf(76, quality + 2)
                                else -> quality
                            }
                            check(frame(jpeg.toByteArray()))
                        } finally { bitmap.recycle() }
                    }
                }.onFailure { main.post { finishSharing() } }
            }, Handler(thread.looper))
            display = requireNotNull(token.createVirtualDisplay("TaigaLabs", w, h, metrics.densityDpi,
                DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, images.surface, null, main))
            main.postDelayed({ finishSharing() }, 300_000L)
        }.onFailure { finishSharing() }
        return START_NOT_STICKY
    }
    private fun finishSharing() {
        if (granted) { end(); granted = false }
        stopSelf()
    }
    override fun onDestroy() {
        main.removeCallbacksAndMessages(null)
        if (granted) end()
        granted = false
        serial = 0L
        playback?.close()
        playback = null
        projection?.unregisterCallback(callback)
        display?.release()
        encoder?.close()
        encoder = null
        projection?.stop()
        reader?.setOnImageAvailableListener(null, null)
        if (thread.isAlive) {
            Handler(thread.looper).post { reader?.close() }
            thread.quitSafely()
        } else reader?.close()
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }
}
