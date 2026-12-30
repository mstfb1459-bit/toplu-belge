#![windows_subsystem = "windows"]
//! Toplu Belge: bir tasarım ve bir isim listesinden yüzlerce sertifika, davetiye.

mod cizim;
mod liste;
mod masa;
mod pdfyaz;
mod sablon;
mod uret;

use cizim::Gorsel;
use corseus_ortak::{
    depo::{bitti, Depo, Is},
    dil::iki,
    dosya::{self, Neyi},
    egui::{self, pos2, vec2, Align, Align2, Color32, Id, Key, Layout, Rect, Rounding, Sense, Stroke, TextureHandle, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, Bilgi, Kabuk, Uygulama},
    resim, tablo,
    tema::{self, ikon, kalin, yazi, Tur},
    ton,
};
use liste::Liste;
use sablon::{Alan, Belge, Resimler, Zemin};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tiny_skia::Pixmap;
use uret::{Alinan, Cikan, Istek};

static BILGI: Bilgi = Bilgi {
    kimlik: "TopluBelge",
    ad: ("Toplu Belge", "Batch Certificates"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xDFE9E4, 0xD2DFD9, 0xFFFFFF, 0xF1F6F3, 0xBFD0C8, 0x17302E, 0x4F645D, 0xE5A52F, 0x8A5A00, 0xF6CF7E, 0x17302E],
    boy: [1100.0, 700.0],
    en_az: [840.0, 540.0],
    tepsili: false,
    yazilar: &[],
};
const SAG: f32 = 262.0;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Veri {
    belge: Option<Belge>,
    liste: Liste,
    /// 0 ayrı PDF, 1 tek PDF, 2 resim
    cikti: u8,
    ad_sutun: Option<String>,
}
#[derive(Clone, Copy, PartialEq)]
enum Nicin {
    Liste,
    Zemin,
    Resim,
}
struct Program {
    d: Depo<Veri>,
    klasor: PathBuf,
    resimler: Resimler,
    yukle: Option<Is<Resimler>>,
    secili: Option<usize>,
    satir: usize,
    gecmis: Vec<Belge>,
    ileri: Vec<Belge>,
    /// Son değişikliğin adı ve zamanı: ardışık küçük değişiklikler tek adımda geri alınır.
    son: (&'static str, f64),
    /// Ekranda görünen her değişiklikte artar.
    surum: u64,
    zemin: Option<((u64, u32, u32), Pixmap)>,
    zemin_no: u64,
    sayfa: Option<((u64, usize, u32, u32), TextureHandle)>,
    kartlar: Vec<TextureHandle>,
    tasarim: bool,
    odak: bool,
    kaydir: bool,
    sec: Option<(Nicin, Is<Vec<PathBuf>>)>,
    oku: Option<Is<Result<Liste, String>>>,
    al: Option<(Nicin, Is<Result<Alinan, String>>)>,
    metin: Option<String>,
    yer: Option<Is<Option<PathBuf>>>,
    nereye: Option<Is<Vec<PathBuf>>>,
    yaz: Option<Is<Result<Cikan, String>>>,
    cikan: Option<PathBuf>,
}

fn main() {
    kabuk::calistir(&BILGI, |k| {
        let d: Depo<Veri> = Depo::ac(k.veri.join("secim.json"));
        let klasor = k.veri.join("resimler");
        let gerek: Vec<String> = d.belge.iter().flat_map(|b| b.alanlar.iter().filter_map(|a| a.resim.clone()).chain(match &b.zemin { Zemin::Dosya(d) => Some(d.clone()), _ => None })).collect();
        let kl = klasor.clone();
        let yukle = Is::basla(&k.ctx, move |_| {
            // Artık kullanılmayan kopyalar temizlenir.
            for e in std::fs::read_dir(&kl).into_iter().flatten().flatten() {
                if !gerek.iter().any(|g| e.file_name().to_string_lossy() == *g) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
            gerek.into_iter().filter_map(|g| Some((g.clone(), Gorsel::yeni(resim::oku(&kl.join(&g)).ok()?.into_rgba8())))).collect()
        });
        Program {
            tasarim: d.belge.is_none(),
            d,
            klasor,
            resimler: Resimler::new(),
            yukle: Some(yukle),
            secili: None,
            satir: 0,
            gecmis: vec![],
            ileri: vec![],
            son: ("", 0.0),
            surum: 0,
            zemin: None,
            zemin_no: 0,
            sayfa: None,
            kartlar: vec![],
            odak: false,
            kaydir: false,
            sec: None,
            oku: None,
            al: None,
            metin: None,
            yer: None,
            nereye: None,
            yaz: None,
            cikan: None,
        }
    });
}
fn ad_ver(c: &egui::Response, ad: impl ToString) {
    let ad = ad.to_string();
    c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &ad));
}
fn kisalt(p: &egui::Painter, m: &str, f: egui::FontId, c: Color32, en: f32) -> Arc<egui::Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(m.into(), f, c);
    j.wrap = egui::text::TextWrapping::truncate_at_width(en);
    p.layout_job(j)
}
/// Ortada duran küçük pencere; arkası karartılır.
fn perde<R>(ctx: &egui::Context, id: &str, en: f32, ic: impl FnOnce(&mut Ui) -> R) -> R {
    let e = ctx.screen_rect();
    egui::Area::new(Id::new((id, "arka"))).order(egui::Order::Middle).fixed_pos(e.min).show(ctx, |ui| {
        ui.allocate_rect(e, Sense::click_and_drag());
        ui.painter().rect_filled(e, 0.0, Color32::from_black_alpha(120));
    });
    egui::Area::new(Id::new(id))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::Frame::none().fill(ton::kart()).rounding(14.0).inner_margin(22.0).stroke(Stroke::new(1.0_f32, ton::kenar())).show(ui, |ui| {
                ui.set_width(en);
                ic(ui)
            })
            .inner
        })
        .inner
}
/// Menü düğmenin sağ kenarına yaslanır, pencereden taşmaz.
fn saga(ui: &Ui, c: &egui::Response, en: f32) -> egui::Response {
    let q = Rect::from_min_max(pos2(c.rect.right() - en - 14.0, c.rect.top()), c.rect.max);
    ui.interact(q, c.id.with("yer"), Sense::hover())
}
fn doku(ctx: &egui::Context, ad: &str, p: &Pixmap) -> TextureHandle {
    ctx.load_texture(ad, egui::ColorImage::from_rgba_premultiplied([p.width() as usize, p.height() as usize], p.data()), egui::TextureOptions::LINEAR)
}

impl Program {
    fn ad_sutunu(&self) -> usize {
        self.d.ad_sutun.as_ref().and_then(|a| self.d.liste.no(a)).unwrap_or_else(|| self.d.liste.ad_sutunu())
    }
    fn isim_yeri(&self) -> String {
        self.d.liste.sutun.get(self.d.liste.ad_sutunu()).cloned().unwrap_or_else(|| iki("Ad Soyad", "Full Name").into())
    }
    /// Belge değişmeden hemen önce çağrılır.
    fn degis(&mut self, ne: &'static str, t: f64) {
        if self.son.0 != ne || t - self.son.1 > 1.2 {
            if let Some(b) = &self.d.belge {
                if self.gecmis.last() != Some(b) {
                    self.gecmis.push(b.clone());
                    if self.gecmis.len() > 100 {
                        self.gecmis.remove(0);
                    }
                }
            }
        }
        self.son = (ne, t);
        self.ileri.clear();
        self.surum += 1;
    }
    fn geri(&mut self, ileri: bool) {
        let (a, b) = if ileri { (&mut self.ileri, &mut self.gecmis) } else { (&mut self.gecmis, &mut self.ileri) };
        if let Some(n) = a.pop() {
            if let Some(e) = self.d.yaz().belge.replace(n) {
                b.push(e);
            }
            self.son = ("", 0.0);
            self.surum += 1;
            self.zemin_no += 1;
        }
    }
    fn liste_al(&mut self, k: &mut Kabuk, l: Liste) {
        if l.satir.is_empty() {
            return k.soyle(iki("Listede isim yok.", "There are no names in the list."));
        }
        // Tasarımdaki isim yeri yeni listenin isim sütununa bağlanır.
        let (eski, yeni) = (self.isim_yeri(), l.sutun[l.ad_sutunu()].clone());
        if l.no(&eski).is_none() {
            let (a, b) = (format!("{{{eski}}}"), format!("{{{yeni}}}"));
            if self.d.belge.as_ref().is_some_and(|b| b.alanlar.iter().any(|y| y.metin.contains(&a))) {
                for y in self.d.yaz().belge.iter_mut().flat_map(|b| &mut b.alanlar) {
                    y.metin = y.metin.replace(&a, &b);
                }
                self.gecmis.clear();
                self.ileri.clear();
            }
        }
        let v = self.d.yaz();
        v.liste = l;
        v.ad_sutun = None;
        self.satir = 0;
        self.secili = None;
        self.surum += 1;
    }
    fn dosyalar(&mut self, k: &Kabuk, y: Vec<PathBuf>, nicin: Option<Nicin>) {
        let Some(y) = y.into_iter().next() else { return };
        let u = dosya::uzanti(&y);
        let nicin = nicin.unwrap_or(if tablo::UZANTILAR.contains(&u.as_str()) { Nicin::Liste } else if self.tasarim || u == "pdf" { Nicin::Zemin } else { Nicin::Resim });
        if nicin == Nicin::Liste {
            if self.oku.is_none() {
                self.oku = Some(Is::basla(&k.ctx, move |_| Liste::dosyadan(&y)));
            }
        } else if self.al.is_none() {
            let kl = self.klasor.clone();
            self.al = Some((nicin, Is::basla(&k.ctx, move |_| uret::al(&y, &kl, nicin == Nicin::Zemin))));
        }
    }
    fn dosya_sec(&mut self, k: &Kabuk, n: Nicin) {
        if self.sec.is_none() {
            let i = match n {
                Nicin::Liste => k.sec(iki("İsim listesini seç", "Choose the name list"), (iki("Excel ve CSV", "Excel and CSV"), tablo::SUZGEC), Neyi::Tek),
                Nicin::Zemin => k.sec(iki("Kendi tasarımını seç", "Choose your own design"), (iki("Resim ya da PDF", "Picture or PDF"), "*.pdf;*.jpg;*.jpeg;*.png;*.bmp;*.gif;*.webp;*.tif;*.tiff"), Neyi::Tek),
                Nicin::Resim => k.sec(iki("Logo ya da imza seç", "Choose a logo or signature"), (iki("Resimler", "Pictures"), resim::SUZGEC), Neyi::Tek),
            };
            self.sec = Some((n, i));
        }
    }
    fn sablon_sec(&mut self, b: Belge, t: f64) {
        self.degis("tasarım", t);
        self.zemin_no += 1;
        self.d.yaz().belge = Some(b);
        self.tasarim = false;
        self.secili = None;
    }
    fn isler(&mut self, k: &mut Kabuk) {
        let t = k.ctx.input(|i| i.time);
        if let Some(r) = bitti(&mut self.yukle, &k.ctx) {
            for (a, g) in r {
                self.resimler.entry(a).or_insert(g);
            }
            self.surum += 1;
            self.zemin_no += 1;
        }
        if let Some((n, mut i)) = self.sec.take().map(|(n, i)| (n, Some(i))) {
            match bitti(&mut i, &k.ctx) {
                Some(y) => self.dosyalar(k, y, Some(n)),
                None => self.sec = i.map(|i| (n, i)),
            }
        }
        match bitti(&mut self.oku, &k.ctx) {
            Some(Ok(l)) => {
                self.liste_al(k, l);
                let n = self.d.liste.satir.len();
                if n == liste::EN_COK {
                    k.soyle(ikif!("Liste çok uzun, ilk {n} kişi alındı.", "The list is very long. The first {n} people were added."));
                }
            }
            Some(Err(h)) => k.soyle(h),
            None => {}
        }
        if let Some((n, mut i)) = self.al.take().map(|(n, i)| (n, Some(i))) {
            match bitti(&mut i, &k.ctx) {
                Some(Ok(a)) => {
                    let oran = a.g.oran();
                    self.resimler.insert(a.ad.clone(), a.g);
                    if n == Nicin::Zemin || self.d.belge.is_none() {
                        let (en, boy) = a.olcu;
                        // Kendi tasarımında genelde yalnız isim eksiktir.
                        let alanlar = vec![Alan { kutu: [en * 0.15, boy * 0.42, en * 0.7, boy * 0.12], metin: format!("{{{}}}", self.isim_yeri()), punto: (boy * 0.09 / cizim::MM).clamp(12.0, 46.0).round(), renk: 0x1D2530, ..Default::default() }];
                        self.sablon_sec(Belge { zemin: Zemin::Dosya(a.ad), en, boy, renk: sablon::RENK[0], alanlar }, t);
                    } else {
                        self.degis("resim", t);
                        let mut y = 0;
                        if let Some(b) = &mut self.d.yaz().belge {
                            let en = (b.en * 0.24).min(b.boy * 0.24 / oran.max(0.01));
                            b.alanlar.push(Alan { kutu: [(b.en - en) / 2.0, b.boy * 0.68, en, en * oran], resim: Some(a.ad), ..Default::default() });
                            y = b.alanlar.len() - 1;
                        }
                        self.secili = Some(y);
                    }
                }
                Some(Err(h)) => k.soyle(h),
                None => self.al = i.map(|i| (n, i)),
            }
        }
        if let Some(Some(y)) = bitti(&mut self.yer, &k.ctx) {
            let i = self.istek();
            self.yaz = i.map(|i| Is::basla(&k.ctx, move |p| uret::tek(&i, &y, p)));
        }
        if let Some(y) = bitti(&mut self.nereye, &k.ctx).and_then(|y| y.into_iter().next()) {
            let (i, r) = (self.istek(), self.d.cikti == 2);
            self.yaz = i.map(|i| Is::basla(&k.ctx, move |p| uret::ayri(&i, &y, r, p)));
        }
        match bitti(&mut self.yaz, &k.ctx) {
            Some(Ok(c)) => {
                let n = c.adet;
                if c.tek {
                    k.soyle_dugme(ikif!("{} hazır, {n} sayfa.", "{} is ready, {n} pages.", dosya::ad(&c.yol)), iki("Aç", "Open"), 1);
                } else {
                    k.soyle_dugme(ikif!("{n} belge hazır.", "{n} documents are ready."), iki("Klasörü aç", "Open folder"), 1);
                }
                self.cikan = Some(c.yol);
            }
            Some(Err(h)) => k.soyle(if h.is_empty() { iki("Durduruldu, dosya bırakılmadı.", "Stopped. No files were left behind.").to_string() } else { h }),
            None => {}
        }
    }
    fn istek(&self) -> Option<Istek> {
        let b = self.d.belge.clone()?;
        Some(Istek { b, l: self.d.liste.clone(), r: self.resimler.clone(), ad: self.ad_sutunu() })
    }
    fn uret(&mut self, k: &Kabuk) {
        if self.yer.is_some() || self.nereye.is_some() || self.yaz.is_some() {
            return;
        }
        if self.d.cikti == 1 {
            self.yer = Some(k.kaydet_yeri(iki("PDF'yi kaydet", "Save the PDF"), iki("Belgeler", "Documents"), "PDF", "pdf"));
        } else {
            self.nereye = Some(k.sec(iki("Belgeler hangi klasöre konsun?", "Where should the documents go?"), ("", ""), Neyi::Klasor));
        }
    }
    fn gez(&mut self, y: i64) {
        let n = self.d.liste.satir.len() as i64;
        if n > 0 {
            self.satir = (self.satir as i64 + y).clamp(0, n - 1) as usize;
            self.kaydir = true;
        }
    }
    fn tuslar(&mut self, k: &mut Kabuk) {
        if self.tasarim || self.metin.is_some() || self.yaz.is_some() || k.ayarlar_acik || k.soru_acik() || k.ctx.wants_keyboard_input() || k.ctx.memory(|m| m.any_popup_open()) {
            return;
        }
        let t = k.ctx.input(|i| i.time);
        let ctrl = |t: Key| k.ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, t));
        if ctrl(Key::Z) {
            self.geri(false);
        }
        if ctrl(Key::Y) {
            self.geri(true);
        }
        let (b, sh) = k.ctx.input(|i| ([Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Delete, Key::Escape].map(|t| i.key_pressed(t)), i.modifiers.shift));
        if let Some(s) = self.secili {
            if b[4] {
                self.alan_sil(s, t);
            } else if b[5] {
                self.secili = None;
            } else if b[..4].contains(&true) {
                self.degis("ok", t);
                let a = if sh { 5.0 } else { 0.5 };
                if let Some(y) = self.d.yaz().belge.as_mut().and_then(|b| b.alanlar.get_mut(s)) {
                    y.kutu[0] += a * (b[1] as i8 - b[0] as i8) as f32;
                    y.kutu[1] += a * (b[3] as i8 - b[2] as i8) as f32;
                }
            }
        } else {
            let y = (b[1] || b[3]) as i64 - (b[0] || b[2]) as i64;
            if y != 0 {
                self.gez(y);
            }
        }
    }
    fn alan_sil(&mut self, s: usize, t: f64) {
        self.degis("sil", t);
        self.son = ("", 0.0);
        if let Some(b) = &mut self.d.yaz().belge {
            if s < b.alanlar.len() {
                b.alanlar.remove(s);
            }
        }
        self.secili = None;
    }
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        if k.cevap(1) {
            if let Some(y) = &self.cikan {
                dosya::ac(y);
            }
        }
        let b = k.birakilan();
        if !b.is_empty() && self.yaz.is_none() {
            self.dosyalar(k, b, None);
        }
        self.isler(k);
        self.tuslar(k);
    }
    fn dil_degisti(&mut self, _: &mut Kabuk) {
        self.kartlar.clear();
        self.surum += 1;
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0.0, ton::zemin());
        let ic = r.shrink2(vec2(24.0, 18.0));
        if self.tasarim {
            self.secim(ui, k, ic);
        } else {
            self.masa(ui, k, ic);
        }
        self.metin_ciz(ui.ctx(), k);
        if let Some(i) = &self.yaz {
            let (o, p) = (i.pay.oran(), i.pay.clone());
            let simdi = ui.input(|i| i.time);
            // Kısa işlerde pencere yanıp sönmesin.
            let gecen = simdi - ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(Id::new(("is", Arc::as_ptr(&p) as usize)), || simdi));
            if gecen < 0.35 {
                return ui.ctx().request_repaint_after(Duration::from_millis(120));
            }
            perde(ui.ctx(), "suruyor", 320.0, |ui| {
                ui.label(egui::RichText::new(iki("Belgeler hazırlanıyor", "Making the documents")).font(kalin(16.0)).color(ton::yazi()));
                ui.add_space(10.0);
                kabuk::ilerleme(ui, 320.0, o);
                ui.add_space(12.0);
                if tema::dugme(ui, "", iki("Durdur", "Stop"), Tur::Yan, 34.0, 100.0).clicked() {
                    p.dursun();
                }
            });
        }
    }
    fn ayarlar(&mut self, _: &mut Ui, _: &mut Kabuk) {}
}
impl Program {
    /// Tasarım seçme ekranı.
    fn secim(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let t = ui.input(|i| i.time);
        let ust = Rect::from_min_size(r.min, vec2(r.width(), 44.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(ust).layout(Layout::right_to_left(Align::Center)), |ui| {
            k.ayar_dugmesi(ui, 36.0);
            if self.d.belge.is_some() && tema::dugme(ui, "", iki("Vazgeç", "Cancel"), Tur::Yan, 36.0, 0.0).clicked() {
                self.tasarim = false;
            }
        });
        let p = ui.painter().clone();
        p.text(r.min + vec2(0.0, 2.0), Align2::LEFT_TOP, iki("Ne hazırlıyorsun?", "What are you making?"), kalin(26.0), ton::yazi());
        p.text(r.min + vec2(0.0, 36.0), Align2::LEFT_TOP, iki("Bir tasarım seç, isim listeni ekle, hepsi tek seferde hazır olsun.", "Pick a design, add your names, and get every document at once."), yazi(14.5), ton::sonuk());
        // Her karede bir önizleme hazırlanır, açılış beklemez.
        if self.kartlar.len() < sablon::ADET as usize {
            let b = sablon::hazir(self.kartlar.len() as u8, iki("Ad Soyad", "Full Name"));
            let o = 620.0 / b.en.max(b.boy);
            if let Some(mut pm) = Pixmap::new((b.en * o) as u32, (b.boy * o) as u32) {
                let bos = Liste::default();
                cizim::boya(&mut pm, &sablon::zemin(&b, &self.resimler), o);
                cizim::boya(&mut pm, &sablon::ustu(&b, &self.resimler, &|m| bos.doldur(m, None)), o);
                self.kartlar.push(doku(ui.ctx(), "kart", &pm));
            }
            ui.ctx().request_repaint();
        }
        let g = Rect::from_min_max(pos2(r.left(), r.top() + 72.0), r.max);
        let ara = 16.0;
        // Üstte dört yatay sertifika, altta davetiyeler ve kendi tasarımı.
        let yaz = 28.0;
        let h1 = ((g.width() - ara * 3.0) / 4.0 * 210.0 / 297.0).min((g.height() - ara - yaz * 2.0) * 0.42);
        let e1 = h1 * 297.0 / 210.0;
        let h2 = (g.height() - h1 - ara - yaz * 2.0).min(h1 * 1.75).max(60.0);
        let e2 = h2 * 148.0 / 210.0;
        let sol = g.left() + (g.width() - e1 * 4.0 - ara * 3.0) / 2.0;
        let y2 = g.top() + h1 + yaz + ara;
        for i in 0..sablon::ADET as usize {
            let q = if i < 4 { Rect::from_min_size(pos2(sol + i as f32 * (e1 + ara), g.top()), vec2(e1, h1)) } else { Rect::from_min_size(pos2(sol + (i - 4) as f32 * (e2 + ara), y2), vec2(e2, h2)) };
            let c = ui.interact(q, Id::new(("tasarim", i)), Sense::click());
            ad_ver(&c, sablon::ad(i as u8));
            let u = ui.ctx().animate_bool_with_time(c.id, c.hovered(), 0.14);
            p.rect_filled(q.translate(vec2(0.0, 2.0 + u * 3.0)).expand(1.0), 4.0, Color32::from_black_alpha(28 + (u * 26.0) as u8));
            let q = q.translate(vec2(0.0, -2.0 * u));
            match self.kartlar.get(i) {
                Some(t) => {
                    p.image(t.id(), q, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                None => {
                    p.rect_filled(q, 2.0, ton::kart());
                }
            }
            if u > 0.0 {
                p.rect_stroke(q.expand(2.0), 4.0, Stroke::new(2.0 * u, ton::bakir()));
            }
            let m = kisalt(&p, sablon::ad(i as u8), kalin(13.0), ton::yazi(), q.width() + 6.0);
            p.galley(pos2(q.center().x - m.size().x / 2.0, q.bottom() + 6.0 + 2.0 * u), m, ton::yazi());
            if c.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.sablon_sec(sablon::hazir(i as u8, &self.isim_yeri()), t);
            }
        }
        let q = Rect::from_min_max(pos2(sol + 2.0 * (e2 + ara), y2), pos2(sol + e1 * 4.0 + ara * 3.0, y2 + h2));
        let c = ui.interact(q, Id::new("kendi"), Sense::click());
        ad_ver(&c, iki("Kendi tasarımım", "My own design"));
        p.rect_filled(q, 10.0, if c.hovered() { ton::kart() } else { ton::kart2() });
        for i in 0..4 {
            let (a, b) = [(q.left_top(), q.right_top()), (q.right_top(), q.right_bottom()), (q.right_bottom(), q.left_bottom()), (q.left_bottom(), q.left_top())][i];
            p.extend(egui::Shape::dashed_line(&[a, b], Stroke::new(1.5_f32, if c.hovered() { ton::bakir() } else { ton::kenar() }), 7.0, 5.0));
        }
        let o = q.center();
        if self.al.is_some() {
            p.text(o, Align2::CENTER_CENTER, iki("Tasarım açılıyor", "Opening the design"), kalin(16.0), ton::yazi());
        } else {
            p.text(o - vec2(0.0, 38.0), Align2::CENTER_CENTER, "\u{E898}", tema::simge_yazi(26.0), ton::acik());
            p.text(o, Align2::CENTER_CENTER, iki("Kendi tasarımım", "My own design"), kalin(17.0), ton::yazi());
            let m = p.layout(iki("Canva'dan, Word'den ya da telefondan: resim veya PDF seç, isimleri üstüne yaz.", "From Canva, Word or your phone: pick a picture or PDF and add the names on top.").into(), yazi(13.5), ton::sonuk(), (q.width() - 40.0).max(80.0));
            let mut j = (*m).job.as_ref().clone();
            j.halign = Align::Center;
            let m = p.layout_job(j);
            p.galley(pos2(o.x, o.y + 16.0), m, ton::sonuk());
        }
        if c.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.dosya_sec(k, Nicin::Zemin);
        }
    }
    /// İsimleri yazma ve yapıştırma penceresi.
    fn metin_ciz(&mut self, ctx: &egui::Context, k: &mut Kabuk) {
        let Some(m) = &mut self.metin else { return };
        let (mut tamam, mut kapat) = (false, false);
        perde(ctx, "metin", 520.0, |ui| {
            ui.label(egui::RichText::new(iki("İsimleri yaz ya da yapıştır", "Type or paste the names")).font(kalin(20.0)).color(ton::yazi()));
            ui.label(egui::RichText::new(iki("Her satıra bir kişi. Excel'den kopyaladığın sütunlar da olur, ilk satır başlık sayılır.", "One person per line. Columns copied from Excel work too; the first row is the heading.")).font(yazi(13.5)).color(ton::sonuk()));
            ui.add_space(10.0);
            egui::Frame::none().fill(ton::kart2()).rounding(8.0).stroke(Stroke::new(1.0_f32, ton::kenar())).inner_margin(8.0).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(280.0).min_scrolled_height(280.0).show(ui, |ui| {
                    let id = Id::new("metin-kutu");
                    let c = ui.add(egui::TextEdit::multiline(m).id(id).frame(false).font(yazi(15.0)).desired_width(496.0).desired_rows(14).lock_focus(true));
                    let ilk = Id::new("metin-ilk");
                    if ctx.data(|d| d.get_temp::<bool>(ilk)).is_none() {
                        ctx.data_mut(|d| d.insert_temp(ilk, true));
                        c.request_focus();
                    }
                });
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                let n = m.lines().filter(|s| !s.trim().is_empty()).count();
                tamam = tema::dugme(ui, "", iki("Listeyi kullan", "Use this list"), Tur::Ana, 40.0, 150.0).clicked() && n > 0;
                kapat = tema::dugme(ui, "", iki("Vazgeç", "Cancel"), Tur::Yan, 40.0, 100.0).clicked() || ui.input(|i| i.key_pressed(Key::Escape));
                ui.add_space(8.0);
                ui.label(egui::RichText::new(if n == 1 { iki("1 satır", "1 line").into() } else { ikif!("{n} satır", "{n} lines") }).font(yazi(13.5)).color(ton::sonuk()));
            });
        });
        if tamam || kapat {
            ctx.data_mut(|d| d.remove::<bool>(Id::new("metin-ilk")));
            let m = self.metin.take().unwrap_or_default();
            if tamam {
                self.liste_al(k, Liste::metinden(&m));
            }
        }
    }
}
