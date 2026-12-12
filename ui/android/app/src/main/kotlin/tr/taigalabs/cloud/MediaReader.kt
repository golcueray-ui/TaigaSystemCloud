package tr.taigalabs.cloud

import android.app.Activity
import android.app.Dialog
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.pdf.PdfRenderer
import android.media.MediaPlayer
import android.os.*
import android.os.storage.StorageManager
import android.system.OsConstants
import android.system.ErrnoException
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.widget.*
import org.json.JSONObject
import java.util.concurrent.Executors

/** Seekable OS file descriptor. Reads never open a local web server. */
class MediaReader(private val activity: Activity, private val request: JSONObject) : ProxyFileDescriptorCallback() {
    private external fun readRange(request: String): ByteArray?
    private val length = request.getLong("bytes")
    private val io = HandlerThread("TaigaRange")
    private val render = Executors.newSingleThreadExecutor()
    private val dialog = Dialog(activity)
    private var fd: ParcelFileDescriptor? = null
    private var pdf: PdfRenderer? = null
    private var player: MediaPlayer? = null
    private var start = -1L
    private var chunk = ByteArray(0)
    @Volatile private var closed = false
    override fun onGetSize() = length
    override fun onRelease() { io.quitSafely() }
    override fun onRead(offset: Long, size: Int, data: ByteArray): Int {
        if (offset >= length) return 0
        if (closed || offset < 0) throw ErrnoException("read", OsConstants.EIO)
        if (offset < start || offset >= start + chunk.size || start < 0) {
            val bytes = readRange(request.put("offset", offset).put("count", 262144).toString())
            if (bytes == null || bytes.size.toLong() != minOf(262144L, length-offset)) throw ErrnoException("read", OsConstants.EIO)
            chunk = bytes
            start = offset
        }
        val pos = (offset-start).toInt()
        val n = minOf(size, data.size, chunk.size-pos)
        chunk.copyInto(data,0,pos,pos+n)
        return n
    }
    fun close() {
        if (closed) return
        closed = true
        dialog.dismiss()
        player?.release()
        render.execute {
            runCatching { pdf?.close() }
            runCatching { fd?.close() }
            io.quitSafely()
        }
        render.shutdown()
    }
    private fun fail() = activity.runOnUiThread {
        if (!closed) {
            Toast.makeText(activity,"İçerik açılamadı. İzni ve bağlantıyı kontrol edin.",Toast.LENGTH_LONG).show()
            close()
        }
    }
    fun show(kind:String) {
        io.start()
        val descriptor = activity.getSystemService(StorageManager::class.java)!!.openProxyFileDescriptor(
            ParcelFileDescriptor.MODE_READ_ONLY,this,Handler(io.looper))
        fd = descriptor
        val layout = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
        val bar = LinearLayout(activity)
        fun button(label:String, action:()->Unit) = Button(activity).also {
            it.text=label
            it.setOnClickListener { action() }
            bar.addView(it,LinearLayout.LayoutParams(0,-2,1f))
        }
        fun content(view:android.view.View) = layout.addView(view,LinearLayout.LayoutParams(-1,0,1f))
        button("Kapat"){ close() }
        if (kind=="pdf" || kind=="image") {
            val image=ImageView(activity)
            content(image)
            var page=0
            val status=TextView(activity).apply { text="Açılıyor…" }
            layout.addView(status)
            var busy=false
            fun draw(delta:Int) {
                if (busy || closed) return
                busy=true
                render.execute {
                    runCatching {
                        var label=""
                        val bitmap=if (kind=="pdf") {
                            val document=pdf ?: PdfRenderer(descriptor).also { pdf=it }
                            page=(page+delta).coerceIn(0,document.pageCount-1)
                            label="${page+1} / ${document.pageCount}"
                            document.openPage(page).use { p ->
                                val scale=1800.0/maxOf(p.width,p.height)
                                Bitmap.createBitmap(maxOf(1,(p.width*scale).toInt()),maxOf(1,(p.height*scale).toInt()),Bitmap.Config.ARGB_8888).also {
                                    it.eraseColor(android.graphics.Color.WHITE)
                                    p.render(it,null,null,PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                                }
                            }
                        } else {
                            val options=BitmapFactory.Options().apply { inJustDecodeBounds=true }
                            BitmapFactory.decodeFileDescriptor(descriptor.fileDescriptor,null,options)
                            require(options.outWidth>0 && options.outHeight>0)
                            options.inSampleSize=1
                            while(maxOf(options.outWidth,options.outHeight)/options.inSampleSize>2048) options.inSampleSize*=2
                            options.inJustDecodeBounds=false
                            requireNotNull(BitmapFactory.decodeFileDescriptor(descriptor.fileDescriptor,null,options))
                        }
                        activity.runOnUiThread {
                            if (!closed) { image.setImageBitmap(bitmap); status.text=label }
                            busy=false
                        }
                    }.onFailure { fail() }
                }
            }
            if (kind=="pdf") { button("Önceki"){draw(-1)}; button("Sonraki"){draw(1)} }
            draw(0)
        } else {
            val surface=SurfaceView(activity)
            content(surface)
            val media=MediaPlayer()
            player=media
            val play=button("Yükleniyor"){ }
            play.isEnabled=false
            play.setOnClickListener {
                if(media.isPlaying){media.pause();play.text="Oynat"}else{media.start();play.text="Duraklat"}
            }
            var seekable = true
            fun jump(delta: Long) {
                if (closed || !seekable) return
                runCatching {
                    val duration = media.duration.toLong()
                    if (duration > 0) media.seekTo(
                        (media.currentPosition + delta).coerceIn(0L,duration - 1),
                        MediaPlayer.SEEK_CLOSEST_SYNC
                    )
                }.onFailure { fail() }
            }
            val back = button("−10 sn") { jump(-10000) }
            val forward = button("+10 sn") { jump(10000) }
            back.isEnabled = false
            forward.isEnabled = false
            media.setOnInfoListener { _, what, _ ->
                if (what == MediaPlayer.MEDIA_INFO_NOT_SEEKABLE) {
                    seekable = false
                    back.isEnabled = false
                    forward.isEnabled = false
                }
                false
            }
            media.setOnPreparedListener {
                if (!closed) runCatching {
                    play.text="Duraklat"
                    play.isEnabled=true
                    back.isEnabled=seekable && it.duration>0
                    forward.isEnabled=back.isEnabled
                    it.start()
                }.onFailure { fail() }
            }
            media.setOnCompletionListener { play.text="Oynat" }
            media.setOnErrorListener { _,_,_->fail();true }
            surface.holder.addCallback(object:SurfaceHolder.Callback {
                override fun surfaceCreated(h:SurfaceHolder){ if(!closed) media.setDisplay(h) }
                override fun surfaceChanged(h:SurfaceHolder,f:Int,w:Int,y:Int) = Unit
                override fun surfaceDestroyed(h:SurfaceHolder){ if(!closed) media.setDisplay(null) }
            })
            media.setDataSource(descriptor.fileDescriptor)
            media.prepareAsync()
        }
        layout.addView(bar)
        dialog.setOnDismissListener { close() }
        dialog.setContentView(layout)
        dialog.show()
        dialog.window?.setLayout(-1,-1)
    }
}
