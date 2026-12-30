//! Belgeleri dosyaya döker ve kullanıcının resimlerini içeri alır.

use crate::{
    cizim::{boya, Gorsel},
    liste::{dosya_adi, Liste},
    pdfyaz::Pdf,
    sablon::{self, Belge, Resimler},
};
use corseus_ortak::{
    depo::{guvenli_yaz, Pay},
    dil::iki,
    dosya, ikif,
    image::{codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage, ImageFormat, RgbImage},
    ofis::crc32,
    pdf, resim,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
};
use tiny_skia::Pixmap;

pub struct Istek {
    pub b: Belge,
    pub l: Liste,
    pub r: Resimler,
    /// Dosya adını veren sütun.
    pub ad: usize,
}
pub struct Cikan {
    pub yol: PathBuf,
    pub adet: usize,
    pub tek: bool,
}
fn yazilamadi() -> String {
    iki("Dosya yazılamadı. Diskte yer olduğuna ve klasöre yazabildiğine bak.", "Couldn't write the file. Check the free space and that you can write to this folder.").into()
}
/// Aynı adlı kişiler birbirinin üstüne yazılmaz.
fn adlar(l: &Liste, s: usize) -> Vec<String> {
    let mut g = HashSet::new();
    l.satir
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut a = dosya_adi(r.get(s).map_or("", String::as_str));
            if a.is_empty() {
                a = ikif!("Belge {}", "Document {}", i + 1);
            }
            let (kok, mut n) = (a.clone(), 2);
            while !g.insert(a.to_lowercase()) {
                a = format!("{kok} ({n})");
                n += 1;
            }
            a
        })
        .collect()
}
/// Durdurulursa `Err("")` döner.
pub fn tek(i: &Istek, y: &Path, p: &Pay) -> Result<Cikan, String> {
    let n = i.l.satir.len();
    p.toplam(n as u64);
    let mut d = Pdf::default();
    d.zemin(&sablon::zemin(&i.b, &i.r));
    for s in 0..n {
        if p.durdu() {
            return Err(String::new());
        }
        d.sayfa(&sablon::ustu(&i.b, &i.r, &|m| i.l.doldur(m, Some(s))));
        p.ekle(1);
    }
    let ad = y.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    guvenli_yaz(y, &d.bitir(i.b.en, i.b.boy, &ad)).map_err(|_| yazilamadi())?;
    Ok(Cikan { yol: y.into(), adet: n, tek: true })
}
/// Her kişiye ayrı dosya; seçilen klasörde yeni bir klasöre yazılır.
pub fn ayri(i: &Istek, klasor: &Path, resim: bool, p: &Pay) -> Result<Cikan, String> {
    let n = i.l.satir.len();
    p.toplam(n as u64);
    let kok = dosya::benzersiz(&klasor.join(iki("Hazır belgeler", "Finished documents")));
    std::fs::create_dir_all(&kok).map_err(|_| yazilamadi())?;
    let adlar = adlar(&i.l, i.ad);
    let zemin = sablon::zemin(&i.b, &i.r);
    // Resimler uzun kenarda 2480 nokta: A4'te 210 dpi.
    let o = 2480.0 / i.b.en.max(i.b.boy);
    let mut taban = None;
    if resim {
        let mut pm = Pixmap::new((i.b.en * o).round() as u32, (i.b.boy * o).round() as u32).ok_or_else(yazilamadi)?;
        boya(&mut pm, &zemin, o);
        taban = Some(pm);
    }
    let (sira, hata) = (AtomicUsize::new(0), Mutex::new(None::<String>));
    let kac = std::thread::available_parallelism().map_or(2, |n| n.get()).div_ceil(2).min(4);
    std::thread::scope(|k| {
        for _ in 0..kac {
            k.spawn(|| loop {
                let s = sira.fetch_add(1, Ordering::Relaxed);
                if s >= n || p.durdu() || hata.lock().map_or(true, |h| h.is_some()) {
                    break;
                }
                let ust = sablon::ustu(&i.b, &i.r, &|m| i.l.doldur(m, Some(s)));
                let (v, uz) = match &taban {
                    Some(t) => {
                        let mut pm = t.clone();
                        boya(&mut pm, &ust, o);
                        let rgb: Vec<u8> = pm.data().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
                        let mut b = vec![];
                        let _ = RgbImage::from_raw(pm.width(), pm.height(), rgb).map(|r| JpegEncoder::new_with_quality(&mut b, 92).encode_image(&r));
                        (b, "jpg")
                    }
                    None => {
                        let mut d = Pdf::default();
                        d.zemin(&zemin);
                        d.sayfa(&ust);
                        (d.bitir(i.b.en, i.b.boy, &adlar[s]), "pdf")
                    }
                };
                if std::fs::write(kok.join(format!("{}.{uz}", adlar[s])), v).is_err() {
                    if let Ok(mut h) = hata.lock() {
                        *h = Some(yazilamadi());
                    }
                }
                p.ekle(1);
            });
        }
    });
    let h = hata.into_inner().unwrap_or_default().or_else(|| p.durdu().then(String::new));
    if let Some(h) = h {
        // Yarım kalan işten yalnız kendi yazdıkları kaldırılır.
        for a in &adlar {
            for u in ["pdf", "jpg"] {
                let _ = std::fs::remove_file(kok.join(format!("{a}.{u}")));
            }
        }
        let _ = std::fs::remove_dir(&kok);
        return Err(h);
    }
    Ok(Cikan { yol: kok, adet: n, tek: false })
}

pub struct Alinan {
    pub ad: String,
    pub g: Arc<Gorsel>,
    /// Kâğıt boyu, mm. Resimde uzun kenar A4 sayılır.
    pub olcu: (f32, f32),
}
/// Resmin küçültülmüş kopyası programın kendi klasöründe durur; asıl dosya taşınsa da belge bozulmaz.
pub fn al(y: &Path, klasor: &Path, zemin: bool) -> Result<Alinan, String> {
    let ad = dosya::ad(y);
    let bozuk = || ikif!("{ad} açılamadı.", "{ad} couldn't be opened.");
    let (r, olcu) = if dosya::uzanti(y) == "pdf" {
        pdf::hazirla();
        let d = pdf::Belge::ac(y, "").map_err(|h| match h {
            pdf::Hata::Parola => ikif!("{ad} parolalı, önce parolasını kaldır.", "{ad} has a password. Remove it first."),
            _ => bozuk(),
        })?;
        let (e, b) = d.olcu(0);
        let en = if e >= b { 3508.0 } else { 3508.0 * e / b.max(1.0) };
        (DynamicImage::ImageRgba8(d.ciz(0, en as u32).ok_or_else(bozuk)?), Some((e, b)))
    } else {
        (resim::oku(y)?, None)
    };
    let sinir = if zemin { 3508 } else { 1600 };
    let r = if r.width().max(r.height()) > sinir { r.resize(sinir, sinir, FilterType::Triangle) } else { r };
    let g = Gorsel::yeni(r.into_rgba8());
    let mut b = std::io::Cursor::new(vec![]);
    let (uz, oldu) = if g.saydam {
        ("png", g.r.write_to(&mut b, ImageFormat::Png).is_ok())
    } else {
        ("jpg", JpegEncoder::new_with_quality(&mut b, 95).encode_image(&DynamicImage::ImageRgba8(g.r.clone()).into_rgb8()).is_ok())
    };
    let b = b.into_inner();
    let isim = format!("{:08x}{:x}.{uz}", crc32(&b), b.len());
    if !oldu || std::fs::create_dir_all(klasor).and_then(|_| guvenli_yaz(&klasor.join(&isim), &b)).is_err() {
        return Err(yazilamadi());
    }
    let (w, h) = (g.r.width() as f32, g.r.height() as f32);
    let k = 297.0 / olcu.map_or(w.max(h), |o| o.0.max(o.1));
    // Çok ince uzun resimde kâğıt kullanılamaz hâle gelmesin.
    let olcu = olcu.map_or((w * k, h * k), |o| (o.0 * k, o.1 * k));
    Ok(Alinan { ad: isim, g, olcu: (olcu.0.max(20.0), olcu.1.max(20.0)) })
}
