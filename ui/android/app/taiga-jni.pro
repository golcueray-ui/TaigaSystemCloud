# Rust exports Java_tr_taigalabs_cloud_* symbols and looks up consume([B)Z by name.
-keep class tr.taigalabs.cloud.MainActivity { native <methods>; }
-keep class tr.taigalabs.cloud.MediaReader { native <methods>; }
-keep class tr.taigalabs.cloud.ProjectionService { native <methods>; }
-keep class tr.taigalabs.cloud.VideoViewer {
    native <methods>;
    boolean consume(byte[]);
}
-keep class tr.taigalabs.cloud.VaultDocuments { native <methods>; }
-keep class tr.taigalabs.cloud.TreeAccess { native <methods>; }
