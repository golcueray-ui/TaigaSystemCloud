package tr.taigalabs.cloud

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract as Docs

// Activity-scoped indexes only. Flutter never supplies provider URIs or filesystem destinations.
class TreeAccess(private val context: Context) {
    private val resolver = context.contentResolver
    private var roots = emptyList<Uri>()
    private var root: Uri? = null
    private val stack = mutableListOf<String>()
    private data class Entry(val id: String, val name: String, val folder: Boolean, val bytes: Long)
    private var entries = emptyList<Entry>()
    private external fun importDocument(fd: Int, name: String, size: Long): Boolean
    private var offset = 0
    private var more = false
    private val pageSize = 128

    private val grants = context.getSharedPreferences("tree-grants", Context.MODE_PRIVATE)
    fun persist(uri: Uri) {
        require(uri.scheme == "content" && Docs.isTreeUri(uri))
        require(resolver.persistedUriPermissions.none { it.uri == uri } || grants.contains(uri.toString()))
        resolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        grants.edit().putBoolean(uri.toString(), true).apply()
    }

    private fun list(start: Int = 0): Any {
        val tree = requireNotNull(root)
        val children = Docs.buildChildDocumentsUriUsingTree(tree, stack.last())
        val columns = arrayOf(Docs.Document.COLUMN_DOCUMENT_ID, Docs.Document.COLUMN_DISPLAY_NAME,
            Docs.Document.COLUMN_MIME_TYPE, Docs.Document.COLUMN_SIZE)
        val rows = mutableListOf<Entry>()
        requireNotNull(resolver.query(children, columns, null, null, null)).use { cursor ->
            require(start >= 0 && start <= Int.MAX_VALUE - pageSize)
            if (start > 0) check(cursor.moveToPosition(start - 1))
            while (rows.size < pageSize && cursor.moveToNext()) {
                val id = requireNotNull(cursor.getString(0))
                val name = requireNotNull(cursor.getString(1))
                require(id.length <= 4096 && name.length <= 512)
                rows.add(Entry(id, name, cursor.getString(2) == Docs.Document.MIME_TYPE_DIR, if (cursor.isNull(3)) -1 else cursor.getLong(3)))
            }
            more = rows.size == pageSize && cursor.moveToNext()
            offset = start
            check(!cursor.extras.getBoolean(Docs.EXTRA_LOADING)) { "Klasör yükleniyor, tekrar deneyin" }
        }
        entries = rows
        return mapOf("items" to rows.map { mapOf("name" to it.name, "folder" to it.folder) },
            "offset" to offset, "more" to more)
    }

    fun execute(op: String, index: Int): Any? {
        when (op) {
            "previous" -> { check(offset >= pageSize); return list(offset - pageSize) }
            "next" -> { check(more); return list(offset + pageSize) }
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
        require(op == "copy" && !entry.folder)
        val tree = requireNotNull(root)
        check(resolver.persistedUriPermissions.any { it.uri == tree && it.isReadPermission })
        val uri = Docs.buildDocumentUriUsingTree(tree, entry.id)
        // Revalidate the selected document, not the current occupant of a row index.
        val columns = arrayOf(Docs.Document.COLUMN_DOCUMENT_ID, Docs.Document.COLUMN_DISPLAY_NAME)
        requireNotNull(resolver.query(uri, columns, null, null, null)).use { row ->
            check(row.moveToFirst() && row.getString(0) == entry.id && row.getString(1) == entry.name)
        }
        requireNotNull(resolver.openFileDescriptor(uri, "r")).use { pfd ->
            check(importDocument(pfd.fd, entry.name, entry.bytes))
        }
        return true
    }
}
