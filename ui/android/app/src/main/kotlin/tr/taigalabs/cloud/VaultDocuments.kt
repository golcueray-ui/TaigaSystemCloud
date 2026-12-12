package tr.taigalabs.cloud

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import io.flutter.plugin.common.MethodChannel
import java.util.UUID
import java.util.concurrent.Executor

/** Single local SAF transaction. No persistable grants, paths or file bytes in Dart. */
class VaultDocuments(private val activity: Activity, private val worker: Executor) {
    private external fun stage(ticket: String, fd: Int, name: String, pass: ByteArray, encrypt: Boolean): String?
    private external fun finish(ticket: String, fd: Int): Boolean

    private class Job(val encrypt: Boolean, val pass: ByteArray, val result: MethodChannel.Result) {
        val ticket = UUID.randomUUID().toString()
        var request = 0
        var source: Uri? = null
    }
    private var active: Job? = null
    private var requestId = 10000
    private val handler = Handler(Looper.getMainLooper())
    private val expire = Runnable { close(error = "Belge seçimi zaman aşımına uğradı") }

    fun start(encrypt: Boolean, password: ByteArray, result: MethodChannel.Result) {
        if (active != null || !activity.hasWindowFocus() || activity.isFinishing ||
            activity.isDestroyed || password.size !in 16..512 || requestId >= 30000) {
            password.fill(0)
            result.error("vault", "Kasa meşgul veya parola boyutu geçersiz", null)
            return
        }
        val job = Job(encrypt, password, result)
        active = job
        pick(job, Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*"))
    }

    private fun pick(job: Job, intent: Intent) {
        job.request = ++requestId
        handler.postDelayed(expire, 120000L)
        runCatching {
            activity.startActivityForResult(intent.addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY, true), job.request)
        }.onFailure { close(error = "Güvenli belge seçici açılamadı") }
    }

    fun close(saved: Boolean = false, error: String? = null) {
        val job = active ?: return
        active = null
        handler.removeCallbacks(expire)
        worker.execute {
            job.pass.fill(0)
            runCatching { finish(job.ticket, -1) }
        }
        if (error == null) job.result.success(saved)
        else job.result.error("vault", error, null)
    }

    fun selected(code: Int, status: Int, data: Intent?): Boolean {
        val job = active ?: return false
        if (job.request == 0 || job.request != code) return false
        job.request = 0
        handler.removeCallbacks(expire)
        val uri = data?.data
        if (status != Activity.RESULT_OK || uri == null) {
            close()
            return true
        }
        if (uri.scheme != "content" || uri == job.source || uri.authority == activity.packageName) {
            close(error = "Farklı ve yerel bir belge seçin")
            return true
        }
        val resolver = activity.contentResolver
        if (job.source == null) {
            job.source = uri
            worker.execute {
                val title = runCatching {
                    val key = OpenableColumns.DISPLAY_NAME
                    val name = if (!job.encrypt) "" else requireNotNull(
                        resolver.query(uri, arrayOf(key), null, null, null)?.use {
                            if (it.moveToFirst()) it.getString(0) else null
                        }
                    )
                    resolver.openFileDescriptor(uri, "r")?.use {
                        stage(job.ticket, it.fd, name, job.pass, job.encrypt)
                    }
                }.getOrNull()
                job.pass.fill(0)
                handler.post {
                    if (active !== job) return@post
                    if (title.isNullOrBlank() || activity.isFinishing || activity.isDestroyed) {
                        close(error = "Belge işlenemedi. Parola, dosya bütünlüğü ve boş alanı kontrol edin.")
                    } else {
                        pick(job, Intent(Intent.ACTION_CREATE_DOCUMENT)
                            .setType("application/octet-stream").putExtra(Intent.EXTRA_TITLE, title))
                    }
                }
            }
        } else {
            worker.execute {
                // rw (not w/wt) lets Rust reject existing data before writing and read back the result.
                val ok = runCatching {
                    resolver.openFileDescriptor(uri, "rw")?.use { finish(job.ticket, it.fd) } == true
                }.getOrDefault(false)
                handler.post {
                    if (active !== job) return@post
                    if (ok) close(saved = true)
                    else close(error = "Hedef doğrulanamadı. Hedefte eksik bir dosya kalmış olabilir. Kaynağı koruyun.")
                }
            }
        }
        return true
    }
}
