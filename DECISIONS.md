# Kararlar · 2026-12-11

**Bağımsız uygulama.** RustDesk 1.5.5 fork'u ekran, ses, giriş, Flutter ve rendezvous özelliklerine hızlı başlangıç sağlar. Buna karşılık Rust, Flutter, yerel codec bağımlılıkları, upstream birleştirmeleri, ayrı güven modeli ve AGPL koşulları tüm ürünü etkileyebilir. Cloud ve bağımsız kurtarma yine geliştirilir. Ayrı uygulama daha fazla ekran mühendisliği gerektirir fakat dosya izinleri, kimlik ve kurtarmayı tek politikada kurar. RustDesk kodu kopyalanmadı. Ekran aşamasında lisans ve entegrasyon kararı tekrar açılacak.

**Ortak JVM çekirdeği.** Java 17 standart kütüphanesi, Android SDK ve Swing ile tek test edilen okuma yolu, Android'de doğrudan SAF, Windows'ta paketlenebilir runtime. Flutter SDK indirme alanı bu bulutta engelliydi. Bu tercih ayrıca ilk aşamada JNI, ikinci dil ve harici UI paketlerini önler. Bedeli iki arayüz, JVM belleği ve Swing erişilebilirlik/tema çalışmasıdır. UI yayılmadan ölçüm yap. Yerel yüksek performans motorlarını yalnızca ölçüm ve ABI testiyle ekle.

**Başlangıçta çevrimdışı.** Dosya karşılaştırması, ilerideki transfer doğrulamasının sınırlı bir parçasını bugün kullanılır kılar. Ağ, kalıcı veri ve ayrıcalıklı servis açılmaz. İlk LAN deneyi için platform TLS ve doğrulanmış eş anahtarı değerlendirilecek. Iroh seçilirse aynı rol için ikinci bağlantı altyapısı kurulmaz. Restic ve Syncthing yalnızca adaydır.
