# Toplu Belge / Batch Certificates

[English below](#english)

**Program:** `indir\TopluBelge-Setup.exe` (kurulum / installer) · `indir\TopluBelge.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Toplu Belge](resimler/ana-tr.png)

Bir tasarım seç ya da kendi resmini, PDF'ini getir. Excel listeni ekle, ismin yerini fareyle ayarla. Program her kişi için ayrı belge hazırlar. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Altı hazır tasarım: dört sertifika, iki davetiye; rengini tek dokunuşla değiştirirsin
- Canva'da, Word'de yaptığın kendi tasarımını resim ya da PDF olarak alır
- Listeyi Excel'den, CSV'den ya da yapıştırarak alır
- Ad ve soyad ayrı sütunlardaysa kendisi birleştirir
- İsim, sınıf, puan gibi her sütunu istediğin yere yazar
- Uzun isimleri kutusuna sığacak kadar küçültür
- Logo, imza ve mühür resmi ekler
- Kişi başına ayrı PDF, baskı için tek PDF ya da resim olarak kaydeder
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Hazır tasarımlar | İsmin yeri ve yazısı |
|---|---|
| ![Hazır tasarımlar](resimler/tasarim-tr.png) | ![İsmin yeri ve yazısı](resimler/yazi-tr.png) |

## Bilmen iyi olur

- Bir listeden en çok 5000 kişi alınır.
- Kendi PDF'inin yalnız ilk sayfası kullanılır ve resim olarak eklenir.
- Belgeleri e-postayla göndermez, yalnız hazırlar.
- Eklediğin imza bir resimdir, e-imza yerine geçmez.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\TopluBelge.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Batch Certificates

Pick a design or bring your own picture or PDF. Add your Excel list and drag the name where you want it. The program makes one document for every person. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Six ready designs: four certificates, two invitations, recoloured with one click
- Uses your own design from Canva or Word as a picture or PDF
- Takes the list from Excel, CSV or the clipboard
- Joins first and last names when they are in separate columns
- Puts any column anywhere: name, class, score
- Shrinks long names just enough to fit
- Adds a logo, signature or stamp picture
- Saves a PDF per person, one PDF for printing, or pictures
- Pick your own colors: ready palettes, or any main and background color

| Ready designs in Turkish | Placing the name |
|---|---|
| ![Ready designs in Turkish](resimler/tasarim-tr.png) | ![Placing the name](resimler/yazi-tr.png) |

## Good to know

- A list can have up to 5,000 people.
- Only the first page of your own PDF is used, and it is added as a picture.
- It doesn't email the documents, it only makes them.
- A signature you add is a picture, not a certified digital signature.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\TopluBelge.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

