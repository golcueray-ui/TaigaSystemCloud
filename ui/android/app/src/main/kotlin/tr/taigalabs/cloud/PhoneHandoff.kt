package tr.taigalabs.cloud

import android.app.Activity
import android.app.KeyguardManager
import android.app.Notification
import android.app.NotificationManager
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.provider.Settings
import android.service.notification.NotificationListenerService
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel

/** No background mirror. Disconnect on unsolicited binds and after one requested snapshot. */
class PublicCounts : NotificationListenerService() {
    companion object {
        private val main = Handler(Looper.getMainLooper())
        private var pending: MethodChannel.Result? = null
        private val expire = Runnable { cancel() }
        fun cancel() {
            main.removeCallbacks(expire)
            val result = pending
            pending = null
            result?.error("alerts", "Özet alınamadı. Bildirim erişimini kontrol edin.", null)
        }
        fun read(activity: Activity, result: MethodChannel.Result) {
            check(Build.VERSION.SDK_INT >= 27 && pending == null)
            val name = ComponentName(activity, PublicCounts::class.java)
            val manager = requireNotNull(activity.getSystemService(NotificationManager::class.java))
            if (!manager.isNotificationListenerAccessGranted(name)) {
                result.error("alerts", "Android bildirim erişimini açıp tekrar deneyin.", null)
                return
            }
            pending = result
            main.postDelayed(expire, 6000L)
            runCatching { requestRebind(name) }.onFailure { cancel() }
        }
    }

    override fun onListenerConnected() {
        super.onListenerConnected()
        try {
            val result = pending ?: return
            check(getSystemService(KeyguardManager::class.java)?.isKeyguardLocked == false)
            // Never read extras, text, contact names, images, actions or reply tokens.
            val counts = activeNotifications.orEmpty().asSequence().take(500)
                .filter { it.user == Process.myUserHandle() && it.isClearable && !it.isOngoing &&
                    it.packageName != packageName && it.notification.visibility == Notification.VISIBILITY_PUBLIC &&
                    (it.notification.flags and Notification.FLAG_GROUP_SUMMARY) == 0 &&
                    it.notification.category !in setOf(Notification.CATEGORY_MESSAGE, Notification.CATEGORY_CALL,
                        Notification.CATEGORY_EMAIL, Notification.CATEGORY_SYSTEM, Notification.CATEGORY_SERVICE) }
                .map { it.packageName }
                .filter { id -> listOf("bank", "wallet", "pay", "auth", "otp", "sms", "messag", "finans")
                    .none { id.contains(it, ignoreCase = true) } }
                .groupingBy { it }.eachCount().toSortedMap()
            pending = null
            main.removeCallbacks(expire)
            result.success(counts)
        } catch (_: Exception) { cancel() }
        finally { runCatching { requestUnbind() } }
    }
}

fun Activity.phoneHandoff(call: MethodCall, result: MethodChannel.Result) {
    try {
        check(hasWindowFocus() && !isDestroyed && !isFinishing &&
            getSystemService(KeyguardManager::class.java)?.isKeyguardLocked == false)
        when (call.method) {
            "publicCounts" -> { PublicCounts.read(this, result); return }
            "alertSettings" -> startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
            "phoneCompose" -> {
                val number = requireNotNull(call.argument<String>("number"))
                check(Regex("[+]?[0-9]{7,15}").matches(number))
                val intent = when (call.argument<String>("kind")) {
                    "dial" -> Intent(Intent.ACTION_DIAL, Uri.fromParts("tel",number,null))
                    "sms" -> {
                        val body = requireNotNull(call.argument<String>("text"))
                        check(body.isNotBlank() && body.toByteArray().size <= 640 && body.none(Char::isISOControl))
                        Intent(Intent.ACTION_SENDTO, Uri.fromParts("smsto",number,null)).putExtra("sms_body",body)
                    }
                    else -> error("Geçersiz işlem")
                }
                startActivity(intent)
            }
            else -> error("Geçersiz istek")
        }
        result.success(true)
    } catch (_: Exception) {
        result.error("phone", "Kilit, izin veya desteklenen bir sistem uygulaması gerekiyor.", null)
    }
}
