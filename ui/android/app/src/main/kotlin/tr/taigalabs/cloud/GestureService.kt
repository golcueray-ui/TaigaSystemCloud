package tr.taigalabs.cloud

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.app.KeyguardManager
import android.graphics.Path
import android.os.PowerManager
import android.view.accessibility.AccessibilityEvent
import org.json.JSONObject

/** Can perform an approved gesture. No event subscription, window content or settings access. */
class GestureService : AccessibilityService() {
    companion object {
        private var service: GestureService? = null
        fun available() = service != null
        fun send(event: String, w: Int, h: Int): Boolean {
            val active = service ?: return false
            if (active.getSystemService(KeyguardManager::class.java)?.isKeyguardLocked != false ||
                active.getSystemService(PowerManager::class.java)?.isInteractive != true) return false
            val values = JSONObject(event).getJSONArray("points")
            val p = IntArray(4) { values.getInt(it) }
            // Reserve system edges. Never issue global actions or accept arbitrary key sequences.
            if (p.any { it !in 300..9700 }) return false
            val line = Path()
            line.moveTo(p[0] * w / 10000f, p[1] * h / 10000f)
            val swipe = p[0] != p[2] || p[1] != p[3]
            if (swipe) line.lineTo(p[2] * w / 10000f, p[3] * h / 10000f)
            val stroke = GestureDescription.StrokeDescription(line, 0L, if (swipe) 280L else 65L)
            return active.dispatchGesture(GestureDescription.Builder().addStroke(stroke).build(), null, null)
        }
    }
    override fun onServiceConnected() { service = this }
    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit
    override fun onInterrupt() { stopService(android.content.Intent(this, ProjectionService::class.java)) }
    override fun onDestroy() {
        if (service === this) service = null
        super.onDestroy()
    }
}
