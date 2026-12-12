package tr.taigalabs.cloud

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings

// Query only launchable applications visible to the current profile.
class AppCatalog(private val context: Context) {
    private val manager = context.packageManager
    @Volatile private var visible = emptySet<String>()

    @Suppress("DEPRECATION")
    fun list(): List<Map<String, String>> {
        val intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        val rows = manager.queryIntentActivities(intent, 0)
            .distinctBy { it.activityInfo.packageName }
            .take(1024)
            .mapNotNull { item ->
                runCatching {
                    val id = item.activityInfo.packageName
                    val version = manager.getPackageInfo(id, 0).versionName.orEmpty()
                    mapOf("DisplayName" to item.loadLabel(manager).toString().take(200),
                        "DisplayVersion" to version.take(100), "package" to id)
                }.getOrNull()
            }.sortedBy { it["DisplayName"] }
        visible = rows.mapNotNull { it["package"] }.toSet()
        return rows
    }
    fun details(id: String, store: Boolean) {
        require(id in visible)
        if (store) {
            val uri = Uri.Builder().scheme("market").authority("details").appendQueryParameter("id", id).build()
            context.startActivity(Intent(Intent.ACTION_VIEW, uri).setPackage("com.android.vending"))
            return
        }
        context.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", id, null)))
    }
}
