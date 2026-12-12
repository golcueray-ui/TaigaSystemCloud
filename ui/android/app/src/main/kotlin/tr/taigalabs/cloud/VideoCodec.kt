package tr.taigalabs.cloud

import android.app.Activity
import android.app.Dialog
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.view.Surface
import android.view.View
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.widget.Button
import android.widget.LinearLayout
import android.widget.Toast
import java.nio.ByteBuffer

// Surface format adapted by TaigaLabs from scrcpy SurfaceEncoder.createFormat,
// 3d624f8bab1295f3e8afc104296024128f62189a, Apache-2.0.
// Copyright (C) 2018 Genymobile, 2018-2026 Romain Vimont.
// Uses the public projection surface and an explicit user-selected frame target.
private fun format(mime: String, width: Int, height: Int, fps: Int): MediaFormat {
    require(fps == 30 || fps == 60)
    return MediaFormat.createVideoFormat(mime, width, height).apply {
        setInteger(MediaFormat.KEY_BIT_RATE, (width * height * fps / 9).coerceIn(1_500_000, 18_000_000))
        setInteger(MediaFormat.KEY_FRAME_RATE, fps)
        setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface)
        setInteger(MediaFormat.KEY_COLOR_RANGE, MediaFormat.COLOR_RANGE_LIMITED)
        setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
        setLong(MediaFormat.KEY_REPEAT_PREVIOUS_FRAME_AFTER, 250_000L)
        setInteger(MediaFormat.KEY_PRIORITY, 0)
        setInteger(MediaFormat.KEY_LATENCY, 1)
        if (Build.VERSION.SDK_INT >= 29) {
            setFloat(MediaFormat.KEY_MAX_FPS_TO_ENCODER, fps.toFloat())
            setInteger(MediaFormat.KEY_MAX_B_FRAMES, 0)
        }
    }
}

class VideoEncoder(private val send: (ByteArray) -> Boolean, private val failed: () -> Unit) {
    private var codec: MediaCodec? = null
    private var surface: Surface? = null
    @Volatile private var closed = false
    private var ceiling = 0
    private var bitrate = 0
    private var stable = 0
    private var adaptive = true
    @Volatile private var listening = false

    // Main thread, once per active projection watchdog tick. No remote codec parameters.
    fun update(feedback: Int) {
        val joined = !listening && feedback > 0
        listening = feedback > 0
        if (!listening || closed) { stable = 0; return }
        val changes = Bundle()
        if (joined) changes.putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0)
        if (adaptive) {
            val next = when {
                feedback == 2 -> {
                    stable = 0
                    maxOf(750_000, bitrate * 3 / 4)
                }
                ++stable >= 5 -> {
                    stable = 0
                    minOf(ceiling, bitrate + ceiling / 10)
                }
                else -> bitrate
            }
            if (next != bitrate) {
                changes.putInt(MediaCodec.PARAMETER_KEY_VIDEO_BITRATE, next)
                bitrate = next
            }
        }
        if (!changes.isEmpty) runCatching { codec?.setParameters(changes) }
            .onFailure { adaptive = false }
    }
    fun start(width: Int, height: Int, fps: Int, hevc: Boolean, handler: Handler): Surface {
        val mime = if (hevc) MediaFormat.MIMETYPE_VIDEO_HEVC else MediaFormat.MIMETYPE_VIDEO_AVC
        val encoder = MediaCodec.createEncoderByType(mime)
        codec = encoder
        val caps = encoder.codecInfo.getCapabilitiesForType(mime).videoCapabilities!!
        require(caps.areSizeAndRateSupported(width, height, fps.toDouble()))
        encoder.setCallback(object : MediaCodec.Callback() {
            override fun onInputBufferAvailable(c: MediaCodec, index: Int) = Unit
            override fun onError(c: MediaCodec, e: MediaCodec.CodecException) { if (!closed) failed() }
            override fun onOutputFormatChanged(c: MediaCodec, f: MediaFormat) {
                if (closed) return
                runCatching {
                    val first = requireNotNull(f.getByteBuffer("csd-0")).duplicate()
                    val second = f.getByteBuffer("csd-1")?.duplicate()
                    val n = first.remaining()
                    val header = ByteBuffer.allocate(10 + n + (second?.remaining() ?: 0))
                    header.put(0).put(if (hevc) 2 else 1).putShort(width.toShort()).putShort(height.toShort())
                    header.putInt(n).put(first)
                    if (second != null) header.put(second)
                    check(send(header.array()))
                }.onFailure { failed() }
            }
            override fun onOutputBufferAvailable(c: MediaCodec, index: Int, info: MediaCodec.BufferInfo) {
                if (closed) return
                runCatching {
                    try {
                        if (listening && info.size > 0 && info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG == 0) {
                            require(info.size < 2 * 1024 * 1024)
                            val buffer = requireNotNull(c.getOutputBuffer(index))
                            val bytes = ByteArray(1 + info.size)
                            bytes[0] = if (info.flags and MediaCodec.BUFFER_FLAG_KEY_FRAME != 0) 1 else 2
                            buffer.get(bytes, 1, info.size)
                            check(send(bytes))
                        }
                    } finally { c.releaseOutputBuffer(index, false) }
                }.onFailure { failed() }
            }
        }, handler)
        val media = format(mime, width, height, fps)
        ceiling = media.getInteger(MediaFormat.KEY_BIT_RATE)
        bitrate = ceiling
        encoder.configure(media, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        val input = encoder.createInputSurface()
        surface = input
        encoder.start()
        return input
    }
    fun close() {
        closed = true
        runCatching { codec?.stop() }
        runCatching { codec?.release() }
        surface?.release()
    }
}

class VideoViewer(private val activity: Activity, private val peer: String, private val listen: Boolean,
                  private val input: (Map<String,Any>) -> Unit) {
    private val permit = java.util.concurrent.atomic.AtomicReference<String?>()
    private lateinit var write: Button
    private lateinit var status: android.widget.TextView
    @Volatile private var enabled = false
    private var start: Pair<Int,Int>? = null
    private fun send(action: Map<String,Any>) {
        if (closed || !dialog.window!!.decorView.hasWindowFocus()) return
        val ticket = permit.getAndSet(null)
        if (ticket == null) {
            Toast.makeText(activity,"Yeni görüntü karesini bekleyin",Toast.LENGTH_SHORT).show()
            return
        }
        input(action + mapOf("ticket" to ticket,"peer" to peer))
    }

    private val speaker = VideoSpeaker()
    private external fun receive(peer: String, listen: Boolean)
    private val dialog = Dialog(activity)
    @Volatile private var closed = false
    private var started = false
    private var surface: Surface? = null
    private var decoder: MediaCodec? = null

    fun show() {
        val layout = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
        layout.addView(Button(activity).apply {
            text = "İzlemeyi bırak · " + peer.take(12)
            setOnClickListener { close() }
        })
        status = android.widget.TextView(activity).apply { text = "Yalnız izleme" }
        layout.addView(status)
        write = Button(activity).apply {
            text = "Odaktaki metin alanına yaz"
            visibility = View.GONE
            setOnClickListener {
                val field = android.widget.EditText(activity).apply {
                    isSingleLine = true
                    filters = arrayOf(android.text.InputFilter.LengthFilter(100))
                }
                val prompt = android.app.AlertDialog.Builder(activity)
                    .setTitle("Standart Windows metin alanı").setView(field)
                    .setNegativeButton("Vazgeç",null)
                    .setPositiveButton("Gönder") { _, _ ->
                        val value=field.text.toString()
                        if (value.toByteArray().size in 1..256 && !closed) {
                            val ticket=permit.getAndSet(null)
                            if (ticket!=null) input(mapOf("ticket" to ticket,"peer" to peer,"kind" to "text","text" to value))
                        }
                    }.show()
                dialog.setOnDismissListener { closed=true; prompt.dismiss() }
            }
        }
        layout.addView(write)
        val view = SurfaceView(activity)
        view.setOnTouchListener { v, e ->
            if (!enabled || closed || v.width<1 || v.height<1) return@setOnTouchListener false
            val x=(10000*e.x/v.width).toInt()
            val y=(10000*e.y/v.height).toInt()
            if (x !in 300..9700 || y !in 300..9700 || e.pointerCount!=1) {
                start=null
                return@setOnTouchListener true
            }
            when(e.actionMasked) {
                android.view.MotionEvent.ACTION_DOWN -> start=x to y
                android.view.MotionEvent.ACTION_CANCEL -> start=null
                android.view.MotionEvent.ACTION_UP -> {
                    val from=start
                    start=null
                    if(from!=null)send(mapOf("kind" to "gesture","points" to listOf(from.first,from.second,x,y)))
                }
            }
            true
        }
        layout.addView(view, LinearLayout.LayoutParams(-1, 0, 1f))
        view.holder.addCallback(object : SurfaceHolder.Callback {
            override fun surfaceCreated(holder: SurfaceHolder) {
                if (closed || started) return
                started = true
                surface = holder.surface
                Thread({
                    try { receive(peer, listen) }
                    finally {
                        runCatching { speaker.close() }
                        runCatching { decoder?.release() }
                        activity.runOnUiThread {
                            if (!closed) {
                                Toast.makeText(activity, "Video sona erdi. İzni, bağlantıyı ve kodek desteğini kontrol edin.",Toast.LENGTH_LONG).show()
                                close()
                            }
                        }
                    }
                }, "TaigaDecoder").start()
            }
            override fun surfaceDestroyed(holder: SurfaceHolder) = close()
            override fun surfaceChanged(holder: SurfaceHolder, f: Int, w: Int, h: Int) = Unit
        })
        dialog.setContentView(layout)
        dialog.setOnDismissListener { closed = true }
        dialog.show()
        dialog.window?.setLayout(-1, -1)
    }
    fun close() {
        if (closed) return
        closed = true
        dialog.dismiss()
    }
    // Called synchronously by JNI on the decoder thread. No Dart per-frame copies.
    fun consume(bytes: ByteArray): Boolean = runCatching {
        check(!closed)
        if (bytes[0].toInt()==4) {
            check(listen)
            speaker.play(bytes)
            return@runCatching true
        }
        if (bytes[0].toInt()==3) {
            check(bytes.size==26)
            permit.set(bytes.drop(2).joinToString("") { "%02x".format(it) })
            if (!enabled) activity.runOnUiThread {
                if (!closed) {
                    enabled=true
                    status.text="Dokunma ve kaydırma izni açık"
                    if (bytes[1].toInt()==1) write.visibility=View.VISIBLE
                }
            }
            return@runCatching true
        }
        if (bytes[0].toInt() == 0) {
            permit.set(null)
            decoder?.release()
            decoder = null
            val b = ByteBuffer.wrap(bytes)
            b.get()
            val mime = if (b.get().toInt() == 2) MediaFormat.MIMETYPE_VIDEO_HEVC else MediaFormat.MIMETYPE_VIDEO_AVC
            val media = MediaFormat.createVideoFormat(mime, b.short.toInt(), b.short.toInt())
            val first = ByteArray(b.int)
            b.get(first)
            media.setByteBuffer("csd-0", ByteBuffer.wrap(first))
            if (b.hasRemaining()) media.setByteBuffer("csd-1", b.slice())
            val c = MediaCodec.createDecoderByType(mime)
            decoder = c
            c.configure(media, requireNotNull(surface), null, 0)
            c.start()
        } else {
            val c = requireNotNull(decoder)
            val info = MediaCodec.BufferInfo()
            fun drain() {
                while (!closed) {
                    val i = c.dequeueOutputBuffer(info, 0)
                    if (i == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) continue
                    if (i < 0) break
                    c.releaseOutputBuffer(i, !closed)
                }
            }
            drain()
            val index = c.dequeueInputBuffer(100_000L)
            check(index >= 0)
            requireNotNull(c.getInputBuffer(index)).put(bytes, 1, bytes.size - 1)
            c.queueInputBuffer(index, 0, bytes.size - 1, System.nanoTime()/1000L, 0)
            drain()
        }
        !closed
    }.getOrDefault(false)
}
