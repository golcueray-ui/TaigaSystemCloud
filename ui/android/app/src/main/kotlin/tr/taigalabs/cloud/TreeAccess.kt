package tr.taigalabs.cloud

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract as Docs
import java.io.File
import java.nio.file.Files

// Activity-scoped indexes only. Flutter never supplies provider URIs or filesystem destinations.
class TreeAccess(private val context: Context) {
    private val resolver = context.contentResolver
    private var roots = emptyList<Uri>()
    private var root: Uri? = null
    private val stack = mutableListOf<String>()
    private data class Entry(val id: String, val name: String, val folder: Boolean)
    private var entries = emptyList<Entry>()
    private var stage: File? = null

    private val grants = context.getSharedPreferences("tree-grants", Context.MODE_PRIVATE)
    fun persist(uri: Uri) {
        require(uri.scheme == "content" && Docs.isTreeUri(uri))
        require(resolver.persistedUriPermissions.none { it.uri == uri } || grants.contains(uri.toString()))
        resolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        grants.edit().putBoolean(uri.toString(), true).apply()
    }

    private fun list(): Any {
        val tree = requireNotNull(root)
        val children = Docs.buildChildDocumentsUriUsingTree(tree, stack.last())
        val columns = arrayOf(Docs.Document.COLUMN_DOCUMENT_ID, Docs.Document.COLUMN_DISPLAY_NAME,
            Docs.Document.COLUMN_MIME_TYPE)
        val rows = mutableListOf<Entry>()
        requireNotNull(resolver.query(children, columns, null, null, null)).use { cursor ->
            while (cursor.moveToNext()) {
                check(rows.size < 4096) { "Daha küçük bir klasör seçin (4096 öğe sınırı)" }
                val id = cursor.getString(0) ?: continue
                val name = cursor.getString(1) ?: continue
                require(id.length <= 4096 && name.length <= 512)
                rows.add(Entry(id, name, cursor.getString(2) == Docs.Document.MIME_TYPE_DIR))
            }
            check(!cursor.extras.getBoolean(Docs.EXTRA_LOADING)) { "Klasör yükleniyor, tekrar deneyin" }
        }
        entries = rows
        return rows.map { mapOf("name" to it.name, "folder" to it.folder) }
    }

    fun execute(op: String, index: Int): Any? {
        when (op) {
            "clear" -> {
                stage?.deleteRecursively()
                stage = null
                return null
            }
            "roots" -> {
                root = null
                stack.clear()
                entries = emptyList()
                roots = resolver.persistedUriPermissions.filter {
                    it.isReadPermission && grants.contains(it.uri.toString()) && Docs.isTreeUri(it.uri)
                }.map { it.uri }
                return roots.map { mapOf("name" to Docs.getTreeDocumentId(it), "folder" to true) }
            }
            "forget" -> {
                resolver.releasePersistableUriPermission(roots[index], Intent.FLAG_GRANT_READ_URI_PERMISSION)
                grants.edit().remove(roots[index].toString()).apply()
                return execute("roots", 0)
            }
            "open" -> {
                root = roots[index]
                stack.clear()
                stack.add(Docs.getTreeDocumentId(roots[index]))
                return list()
            }
            "up" -> {
                if (stack.size <= 1) return execute("roots", 0)
                stack.removeAt(stack.lastIndex)
                return list()
            }
        }
        val entry = entries[index]
        if (op == "down") {
            require(entry.folder && entry.id !in stack && stack.size < 128)
            stack.add(entry.id)
            return list()
        }
        require(op == "copy" && !entry.folder && stage == null)
        val name = entry.name
        require(name.isNotBlank() && name != "." && name != ".." && '/' !in name && '\\' !in name)
        val uri = Docs.buildDocumentUriUsingTree(requireNotNull(root), entry.id)
        val dir = Files.createTempDirectory(context.cacheDir.toPath(), "tree-").toFile()
        stage = dir
        try {
            val dest = File(dir, name)
            require(dest.createNewFile())
            requireNotNull(resolver.openInputStream(uri)).use { input ->
                dest.outputStream().use { input.copyTo(it, 65536) }
            }
            return dest.absolutePath
        } catch (e: Exception) {
            execute("clear", 0)
            throw e
        }
    }
}
