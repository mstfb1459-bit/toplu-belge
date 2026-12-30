//! Belgenin çizimi: aynı liste hem ekrana hem PDF'ye basılır, ikisi hep aynı görünür.
//! Ölçüler milimetre, y aşağı doğrudur.

use ab_glyph::{Font, FontVec, GlyphId, OutlineCurve};
use corseus_ortak::image::{imageops, RgbaImage};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform};

#[derive(Clone, Copy, Debug)]
pub enum K {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    Z,
}
/// Resim ve bir kez hesaplanan basılı hâlleri.
pub struct Gorsel {
    pub r: RgbaImage,
    pub saydam: bool,
    pub basili: OnceLock<(Vec<u8>, Vec<u8>)>,
    ekran: Mutex<Option<Pixmap>>,
}
impl Gorsel {
    pub fn yeni(r: RgbaImage) -> Arc<Self> {
        let saydam = r.pixels().any(|p| p[3] != 255);
        Arc::new(Self { r, saydam, basili: OnceLock::new(), ekran: Mutex::new(None) })
    }
    pub fn oran(&self) -> f32 {
        self.r.height() as f32 / self.r.width().max(1) as f32
    }
}
#[derive(Clone, Copy)]
pub struct Harf {
    pub yuz: u8,
    pub no: u16,
    pub ch: char,
    pub x: f32,
}
#[derive(Clone)]
pub enum Is {
    Dolu(Vec<K>, u32),
    Cizgi(Vec<K>, f32, u32),
    /// Harfler, taban çizgisi, boy (mm), renk.
    Yazi(Vec<Harf>, f32, f32, u32),
    Resim(Arc<Gorsel>, [f32; 4]),
}

pub fn dik(k: [f32; 4]) -> Vec<K> {
    let [x, y, e, b] = k;
    vec![K::M(x, y), K::L(x + e, y), K::L(x + e, y + b), K::L(x, y + b), K::Z]
}
pub fn cok(n: &[(f32, f32)]) -> Vec<K> {
    let mut v: Vec<K> = n.iter().enumerate().map(|(i, p)| if i == 0 { K::M(p.0, p.1) } else { K::L(p.0, p.1) }).collect();
    v.push(K::Z);
    v
}
pub fn daire(x: f32, y: f32, r: f32) -> Vec<K> {
    let k = r * 0.5523;
    vec![
        K::M(x + r, y),
        K::C(x + r, y + k, x + k, y + r, x, y + r),
        K::C(x - k, y + r, x - r, y + k, x - r, y),
        K::C(x - r, y - k, x - k, y - r, x, y - r),
        K::C(x + k, y - r, x + r, y - k, x + r, y),
        K::Z,
    ]
}

// ---- yazı tipleri

pub struct Yuz {
    f: FontVec,
    upem: f32,
    yol: Mutex<HashMap<u16, Option<Path>>>,
}
/// Ad ve düz, kalın, italik, kalın italik dosyaları.
pub const FONT: [((&str, &str), [&str; 4]); 8] = [
    (("Klasik", "Classic"), ["georgia", "georgiab", "georgiai", "georgiaz"]),
    (("Zarif", "Elegant"), ["pala", "palab", "palai", "palabi"]),
    (("Düz", "Clean"), ["segoeui", "segoeuib", "segoeuii", "segoeuiz"]),
    (("İnce", "Light"), ["segoeuil", "segoeuisl", "", ""]),
    (("Süslü", "Fancy"), ["Gabriola", "", "", ""]),
    (("El yazısı", "Handwritten"), ["segoesc", "segoescb", "", ""]),
    (("Neşeli", "Playful"), ["segoepr", "segoeprb", "", ""]),
    (("Resmî", "Formal"), ["times", "timesbd", "timesi", "timesbi"]),
];
/// Kalın ve italik bu yazı tipinde var mı?
pub fn bicimler(f: u8) -> (bool, bool) {
    let d = FONT[f as usize % FONT.len()].1;
    (!d[1].is_empty(), !d[2].is_empty())
}
fn yuz_no(f: u8, kalin: bool, italik: bool) -> u8 {
    let f = f % FONT.len() as u8;
    let (k, i) = bicimler(f);
    f * 4 + (kalin && k) as u8 + 2 * (italik && i) as u8
}
const YEDEK: u8 = 8;
pub fn yuz(n: u8) -> Option<Arc<Yuz>> {
    static H: OnceLock<Mutex<HashMap<u8, Option<Arc<Yuz>>>>> = OnceLock::new();
    let mut h = H.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    h.entry(n)
        .or_insert_with(|| {
            let kok = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("Fonts");
            // Yazı tipi bu bilgisayarda yoksa düz yazı kullanılır.
            [FONT[n as usize / 4].1[n as usize % 4], "segoeui", "arial"].iter().find_map(|d| {
                let f = FontVec::try_from_vec(std::fs::read(kok.join(format!("{d}.ttf"))).ok()?).ok()?;
                let upem = f.units_per_em()?;
                Some(Arc::new(Yuz { f, upem, yol: Mutex::default() }))
            })
        })
        .clone()
}
impl Yuz {
    pub fn upem(&self) -> f32 {
        self.upem
    }
    pub fn en(&self, no: u16) -> f32 {
        self.f.h_advance_unscaled(GlyphId(no))
    }
    /// Harfin dış çizgisi, yazı tipinin kendi biriminde ve y yukarı.
    pub fn cizgi(&self, no: u16) -> Vec<K> {
        let mut v = vec![];
        let mut son = None;
        for c in self.f.outline(GlyphId(no)).map(|o| o.curves).unwrap_or_default() {
            let (a, b) = match &c {
                OutlineCurve::Line(a, b) => (*a, *b),
                OutlineCurve::Quad(a, _, b) => (*a, *b),
                OutlineCurve::Cubic(a, _, _, b) => (*a, *b),
            };
            if son != Some(a) {
                if son.is_some() {
                    v.push(K::Z);
                }
                v.push(K::M(a.x, a.y));
            }
            v.push(match c {
                OutlineCurve::Line(_, b) => K::L(b.x, b.y),
                OutlineCurve::Quad(a, k, b) => K::C(a.x + (k.x - a.x) * 2.0 / 3.0, a.y + (k.y - a.y) * 2.0 / 3.0, b.x + (k.x - b.x) * 2.0 / 3.0, b.y + (k.y - b.y) * 2.0 / 3.0, b.x, b.y),
                OutlineCurve::Cubic(_, k, l, b) => K::C(k.x, k.y, l.x, l.y, b.x, b.y),
            });
            son = Some(b);
        }
        if son.is_some() {
            v.push(K::Z);
        }
        v
    }
    fn yol(&self, no: u16) -> Option<Path> {
        self.yol.lock().unwrap_or_else(|e| e.into_inner()).entry(no).or_insert_with(|| yol(&self.cizgi(no))).clone()
    }
}

// ---- yazıyı kutuya yerleştirme

pub struct Bicim {
    pub font: u8,
    pub punto: f32,
    pub kalin: bool,
    pub italik: bool,
    /// 0 sol, 1 orta, 2 sağ
    pub hiza: u8,
    /// Harf arası, boyun oranı olarak.
    pub ara: f32,
    pub renk: u32,
}
pub const SATIR: f32 = 1.28;
pub const MM: f32 = 25.4 / 72.0;

/// Kutuya sığmayan yazı satırlara bölünür, yine sığmazsa küçülür. Kullanılan puntoyu da döner.
pub fn yerles(m: &str, b: &Bicim, kutu: [f32; 4]) -> (Vec<Is>, f32) {
    let ana = yuz_no(b.font, b.kalin, b.italik);
    // Harfler boy 1 iken ölçülür; küçültme yalnız çarpmadır.
    struct Kelime {
        h: Vec<Harf>,
        en: f32,
    }
    let bosluk = yuz(ana).map_or(0.25, |y| y.en(y.f.glyph_id(' ').0) / y.upem) + b.ara;
    let mut par: Vec<Vec<Kelime>> = vec![];
    for s in m.lines() {
        let mut l = vec![];
        for k in s.split_whitespace() {
            let mut w = Kelime { h: vec![], en: 0.0 };
            let mut once: Option<(u8, GlyphId)> = None;
            for ch in k.chars() {
                let Some((n, y, g)) = [ana, YEDEK].into_iter().filter_map(|n| yuz(n).map(|y| (n, y.f.glyph_id(ch), y))).map(|(n, g, y)| (n, y, g)).find(|(n, _, g)| g.0 != 0 || *n == YEDEK) else { continue };
                if let Some((o, p)) = once.filter(|o| o.0 == n) {
                    let _ = o;
                    w.en += y.f.kern_unscaled(p, g) / y.upem;
                }
                w.h.push(Harf { yuz: n, no: g.0, ch, x: w.en });
                w.en += y.f.h_advance_unscaled(g) / y.upem + b.ara;
                once = Some((n, g));
            }
            w.en -= b.ara;
            l.push(w);
        }
        par.push(l);
    }
    let bol = |boy: f32| {
        let sinir = kutu[2] / boy + 1e-3;
        // Satır: kelimeler (paragraf, ilk, son) ve eni.
        let mut s: Vec<(usize, usize, usize, f32)> = vec![];
        let mut sigar = true;
        for (i, p) in par.iter().enumerate() {
            let (mut ilk, mut en) = (0, 0.0);
            for (j, w) in p.iter().enumerate() {
                sigar &= w.en <= sinir;
                let yeni = if j == ilk { w.en } else { en + bosluk + w.en };
                if j > ilk && yeni > sinir {
                    s.push((i, ilk, j, en));
                    (ilk, en) = (j, w.en);
                } else {
                    en = yeni;
                }
            }
            s.push((i, ilk, p.len(), en));
        }
        sigar &= s.len() as f32 * SATIR * boy <= kutu[3].max(SATIR * boy.min(1.4)) + 0.05;
        (s, sigar)
    };
    let mut punto = b.punto.max(4.0);
    let (mut s, mut tamam) = bol(punto * MM);
    while !tamam && punto > 4.0 {
        punto = (punto * 0.965).max(4.0);
        (s, tamam) = bol(punto * MM);
    }
    let boy = punto * MM;
    let ust = kutu[1] + (kutu[3] - s.len() as f32 * SATIR * boy) / 2.0;
    let l = s
        .iter()
        .enumerate()
        .filter(|(_, s)| s.2 > s.1)
        .map(|(n, &(i, ilk, son, en))| {
            let mut x = kutu[0] + (kutu[2] - en * boy) * b.hiza as f32 / 2.0;
            let mut h = vec![];
            for w in &par[i][ilk..son] {
                if !h.is_empty() {
                    h.push(Harf { yuz: ana, no: yuz(ana).map_or(0, |y| y.f.glyph_id(' ').0), ch: ' ', x: x - bosluk * boy });
                }
                h.extend(w.h.iter().map(|k| Harf { x: x + k.x * boy, ..*k }));
                x += (w.en + bosluk) * boy;
            }
            // Büyük harf boyunun ortası satırın ortasına gelir.
            Is::Yazi(h, ust + (n as f32 + 0.5) * SATIR * boy + 0.34 * boy, boy, b.renk)
        })
        .collect();
    (l, punto)
}

// ---- ekrana ve resim dosyasına

fn yol(k: &[K]) -> Option<Path> {
    let mut p = PathBuilder::new();
    for k in k {
        match *k {
            K::M(x, y) => p.move_to(x, y),
            K::L(x, y) => p.line_to(x, y),
            K::C(a, b, c, d, x, y) => p.cubic_to(a, b, c, d, x, y),
            K::Z => p.close(),
        }
    }
    p.finish()
}
fn boyasi(r: u32) -> Paint<'static> {
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8((r >> 16) as u8, (r >> 8) as u8, r as u8, 255);
    p
}
/// `o`: bir milimetreye düşen nokta.
pub fn boya(pm: &mut Pixmap, l: &[Is], o: f32) {
    let t = Transform::from_scale(o, o);
    for i in l {
        match i {
            Is::Dolu(k, r) => {
                if let Some(p) = yol(k) {
                    pm.fill_path(&p, &boyasi(*r), FillRule::Winding, t, None);
                }
            }
            Is::Cizgi(k, en, r) => {
                if let Some(p) = yol(k) {
                    // Küçük önizlemede ince çizgi kaybolmasın.
                    let s = Stroke { width: en.max(0.7 / o), line_cap: LineCap::Round, line_join: LineJoin::Miter, ..Default::default() };
                    pm.stroke_path(&p, &boyasi(*r), &s, t, None);
                }
            }
            Is::Yazi(h, y, boy, r) => {
                let b = boyasi(*r);
                for h in h {
                    if let Some((p, u)) = yuz(h.yuz).and_then(|f| f.yol(h.no).map(|p| (p, f.upem))) {
                        let s = boy / u * o;
                        pm.fill_path(&p, &b, FillRule::Winding, Transform::from_row(s, 0.0, 0.0, -s, h.x * o, y * o), None);
                    }
                }
            }
            Is::Resim(g, k) => {
                let (e, b) = (((k[2] * o).round() as u32).max(1), ((k[3] * o).round() as u32).max(1));
                let mut s = g.ekran.lock().unwrap_or_else(|e| e.into_inner());
                if s.as_ref().map_or(true, |p| (p.width(), p.height()) != (e, b)) {
                    let r = if e < g.r.width() { imageops::thumbnail(&g.r, e, b) } else { imageops::resize(&g.r, e, b, imageops::FilterType::Triangle) };
                    let mut v = r.into_raw();
                    for p in v.chunks_exact_mut(4) {
                        let a = p[3] as u32;
                        for c in &mut p[..3] {
                            *c = ((*c as u32 * a + 127) / 255) as u8;
                        }
                    }
                    *s = tiny_skia::IntSize::from_wh(e, b).and_then(|b| Pixmap::from_vec(v, b));
                }
                if let Some(p) = s.as_ref() {
                    pm.draw_pixmap((k[0] * o).round() as i32, (k[1] * o).round() as i32, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                }
            }
        }
    }
}
