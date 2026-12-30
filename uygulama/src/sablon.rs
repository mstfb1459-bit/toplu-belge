//! Belge ve hazır tasarımlar. Zeminler çizgiyle kurulur: her boyda keskin, dosyası küçük.

use crate::cizim::{cok, daire, dik, yerles, Bicim, Gorsel, Is, K};
use corseus_ortak::{dil::iki, takvim};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Zemin {
    Sablon(u8),
    /// Kullanıcının kendi resmi; veri klasöründeki kopyanın adı.
    Dosya(String),
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Alan {
    pub kutu: [f32; 4],
    pub resim: Option<String>,
    pub metin: String,
    pub font: u8,
    pub punto: f32,
    pub kalin: bool,
    pub italik: bool,
    pub hiza: u8,
    pub ara: f32,
    pub renk: u32,
    /// Renk tasarımın ana rengini izler.
    pub ana: bool,
}
impl Default for Alan {
    fn default() -> Self {
        Self { kutu: [0.0; 4], resim: None, metin: String::new(), font: 0, punto: 14.0, kalin: false, italik: false, hiza: 1, ara: 0.0, renk: 0x2A3436, ana: false }
    }
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Belge {
    pub zemin: Zemin,
    pub en: f32,
    pub boy: f32,
    pub renk: u32,
    pub alanlar: Vec<Alan>,
}
pub const ADET: u8 = 6;
pub const RENK: [u32; 8] = [0x1F6F6A, 0x23407A, 0x8C2F39, 0x6A4C93, 0xB7791F, 0x2E7D4F, 0xC2517A, 0x30343B];

pub fn ad(n: u8) -> &'static str {
    match n {
        0 => iki("Klasik sertifika", "Classic certificate"),
        1 => iki("Modern sertifika", "Modern certificate"),
        2 => iki("Okul başarı belgesi", "School award"),
        3 => iki("Gece mavisi belge", "Midnight award"),
        4 => iki("Yapraklı davetiye", "Leafy invitation"),
        _ => iki("Kemerli davetiye", "Arch invitation"),
    }
}
/// `s`: kişinin adını taşıyan sütun.
pub fn hazir(n: u8, s: &str) -> Belge {
    let ad = format!("{{{s}}}");
    let gun = takvim::uzun(takvim::bugun());
    let y = |kutu: [f32; 4], m: &str, font: u8, punto: f32| Alan { kutu, metin: m.into(), font, punto, ..Default::default() };
    let (en, boy) = if n < 4 { (297.0, 210.0) } else { (148.0, 210.0) };
    let (renk, alanlar) = match n {
        0 => (0x1F6F6A, vec![
            Alan { ana: true, ara: 0.16, ..y([48.0, 34.0, 201.0, 20.0], iki("SERTİFİKA", "CERTIFICATE"), 0, 38.0) },
            Alan { renk: 0x6B6557, ..y([58.0, 58.0, 181.0, 9.0], iki("Bu belge", "This certificate is presented to"), 0, 14.0) },
            Alan { italik: true, renk: 0x23302F, ..y([48.0, 73.0, 201.0, 24.0], &ad, 0, 42.0) },
            Alan { renk: 0x4C4A42, ..y([63.0, 107.0, 171.0, 24.0], iki("adına, eğitimi başarıyla tamamladığı için\nsevgi ve takdirle verilmiştir.", "for successfully completing the course,\nwith our congratulations."), 0, 15.0) },
            Alan { renk: 0x4C4A42, ..y([40.0, 158.0, 62.0, 8.0], &gun, 0, 12.0) },
            Alan { renk: 0x8B8573, ..y([40.0, 168.0, 62.0, 7.0], iki("Tarih", "Date"), 0, 10.0) },
            Alan { renk: 0x8B8573, ..y([195.0, 168.0, 62.0, 7.0], iki("İmza", "Signature"), 0, 10.0) },
        ]),
        1 => (0x23407A, vec![
            Alan { hiza: 0, kalin: true, ana: true, ..y([98.0, 28.0, 176.0, 21.0], iki("Katılım Belgesi", "Certificate of Participation"), 2, 36.0) },
            Alan { hiza: 0, renk: 0x68717C, ..y([98.0, 62.0, 176.0, 9.0], iki("Sayın", "Awarded to"), 2, 14.0) },
            Alan { hiza: 0, kalin: true, renk: 0x1D2530, ..y([98.0, 73.0, 176.0, 22.0], &ad, 2, 38.0) },
            Alan { hiza: 0, renk: 0x414B57, ..y([98.0, 105.0, 160.0, 26.0], iki("Etkinliğimize katıldığınız ve değerli katkılarınız için teşekkür ederiz.", "Thank you for taking part in our event and for your valuable contribution."), 2, 15.0) },
            Alan { hiza: 0, renk: 0x414B57, ..y([98.0, 164.0, 70.0, 8.0], &gun, 2, 12.0) },
            Alan { hiza: 0, renk: 0x8A939E, ..y([204.0, 174.0, 70.0, 7.0], iki("Yetkili imza", "Authorised signature"), 2, 10.0) },
        ]),
        2 => (0xC2517A, vec![
            Alan { ana: true, kalin: true, ..y([48.0, 32.0, 201.0, 25.0], iki("Aferin sana!", "Well done!"), 6, 42.0) },
            Alan { kalin: true, renk: 0x2D3561, ..y([48.0, 68.0, 201.0, 26.0], &ad, 6, 40.0) },
            Alan { renk: 0x4A4F6A, ..y([63.0, 101.0, 171.0, 26.0], iki("Bu dönem gösterdiğin çaba ve güzel arkadaşlığın için bu belgeyi hak ettin.", "You earned this award for your hard work and for being a great friend."), 6, 15.0) },
            Alan { renk: 0x4A4F6A, ..y([42.0, 148.0, 70.0, 9.0], &gun, 6, 12.0) },
            Alan { renk: 0x4A4F6A, ..y([185.0, 148.0, 70.0, 9.0], iki("Öğretmenin", "Your teacher"), 6, 12.0) },
        ]),
        3 => (0xD9B061, vec![
            Alan { ana: true, ara: 0.22, ..y([48.0, 38.0, 201.0, 18.0], iki("ONUR BELGESİ", "AWARD OF HONOUR"), 1, 32.0) },
            Alan { renk: 0xF6F1E4, ..y([48.0, 75.0, 201.0, 30.0], &ad, 4, 56.0) },
            Alan { renk: 0xC6CBDC, ..y([68.0, 114.0, 161.0, 24.0], iki("Yıl boyunca gösterdiği üstün başarı ve örnek çalışması için.", "For outstanding achievement and exemplary work throughout the year."), 1, 15.0) },
            Alan { ana: true, ..y([113.0, 164.0, 71.0, 8.0], &gun, 1, 12.0) },
        ]),
        4 => (0x2E7D4F, vec![
            Alan { renk: 0x5E6B60, ..y([24.0, 57.0, 100.0, 8.0], iki("Sevgili", "Dear"), 1, 14.0) },
            Alan { ana: true, ..y([18.0, 65.0, 112.0, 20.0], &ad, 5, 24.0) },
            Alan { renk: 0x3F4A42, ..y([24.0, 91.0, 100.0, 27.0], iki("Bu özel günümüzde seni de aramızda görmekten mutluluk duyarız.", "We would be delighted to have you with us on our special day."), 1, 14.0) },
            Alan { kalin: true, ana: true, ..y([24.0, 122.0, 100.0, 10.0], iki("20 Haziran Cumartesi, 19.00", "Saturday, June 20, 7 PM"), 1, 15.0) },
            Alan { renk: 0x5E6B60, ..y([24.0, 133.0, 100.0, 16.0], iki("Bahçe Kır Evi\nGül Sokak 12", "The Garden House\n12 Rose Street"), 1, 12.0) },
        ]),
        _ => (0x1F4D45, vec![
            Alan { renk: 0x8A7440, ara: 0.2, ..y([34.0, 58.0, 80.0, 9.0], iki("DAVETLİSİNİZ", "YOU ARE INVITED"), 0, 13.0) },
            Alan { ana: true, italik: true, ..y([30.0, 74.0, 88.0, 24.0], &ad, 0, 24.0) },
            Alan { renk: 0x4A4F48, ..y([34.0, 106.0, 80.0, 24.0], iki("Açılış gecemizde sizi ağırlamak isteriz.", "Please join us for our opening night."), 0, 13.0) },
            Alan { kalin: true, renk: 0x8A7440, ..y([34.0, 136.0, 80.0, 9.0], iki("12 Eylül, 20.00", "September 12, 8 PM"), 0, 14.0) },
            Alan { renk: 0x4A4F48, ..y([34.0, 147.0, 80.0, 16.0], iki("Liman Caddesi 5", "5 Harbour Street"), 0, 11.0) },
        ]),
    };
    Belge { zemin: Zemin::Sablon(n), en, boy, renk, alanlar }
}

fn kar(a: u32, b: u32, t: f32) -> u32 {
    let k = |s: u32| ((a >> s & 255) as f32 + ((b >> s & 255) as f32 - (a >> s & 255) as f32) * t) as u32;
    k(16) << 16 | k(8) << 8 | k(0)
}
fn yildiz(x: f32, y: f32, r: f32, ic: f32, n: usize) -> Vec<K> {
    let v: Vec<_> = (0..n * 2)
        .map(|i| {
            let a = std::f32::consts::PI * (i as f32 / n as f32 - 0.5);
            let r = if i % 2 == 0 { r } else { r * ic };
            (x + a.cos() * r, y + a.sin() * r)
        })
        .collect();
    cok(&v)
}
fn cizgi(a: (f32, f32), b: (f32, f32)) -> Vec<K> {
    vec![K::M(a.0, a.1), K::L(b.0, b.1)]
}
/// Dal ve üstünde dizili yapraklar. `aci` derece, 0 sağa.
fn dal(l: &mut Vec<Is>, x: f32, y: f32, boy: f32, aci: f32, bukum: f32, r: u32, r2: u32) {
    let n = 7;
    let (mut p, mut a) = ((x, y), aci.to_radians());
    let adim = boy / n as f32;
    for i in 0..n {
        let s = (p.0 + a.cos() * adim, p.1 + a.sin() * adim);
        l.push(Is::Cizgi(cizgi(p, s), 0.45, r));
        let b = adim * (1.75 - i as f32 * 0.13);
        for (j, yan) in [0.75f32, -0.75].into_iter().enumerate() {
            let t = a + yan;
            let u = (s.0 + t.cos() * b, s.1 + t.sin() * b);
            let d = (-t.sin() * b * 0.27, t.cos() * b * 0.27);
            let o = (s.0 + t.cos() * b * 0.45, s.1 + t.sin() * b * 0.45);
            l.push(Is::Dolu(vec![K::M(s.0, s.1), K::C(s.0 + d.0 * 0.6, s.1 + d.1 * 0.6, o.0 + d.0 * 1.5, o.1 + d.1 * 1.5, u.0, u.1), K::C(o.0 - d.0 * 1.5, o.1 - d.1 * 1.5, s.0 - d.0 * 0.6, s.1 - d.1 * 0.6, s.0, s.1), K::Z], if (i + j) % 2 == 0 { r } else { r2 }));
        }
        p = s;
        a += bukum.to_radians();
    }
}

fn sablon(n: u8, r: u32) -> Vec<Is> {
    let mut l = vec![];
    match n {
        0 => {
            l.push(Is::Dolu(dik([0.0, 0.0, 297.0, 210.0]), r));
            l.push(Is::Dolu(dik([7.0, 7.0, 283.0, 196.0]), 0xFBF6E9));
            l.push(Is::Cizgi(dik([10.5, 10.5, 276.0, 189.0]), 1.0, r));
            // Köşeleri içe kıvrılan ince çerçeve
            let (x, y, a, b, k) = (14.5, 14.5, 282.5, 195.5, 9.0);
            let h = k * 0.4477;
            l.push(Is::Cizgi(vec![
                K::M(x + k, y), K::L(a - k, y), K::C(a - k, y + k - h, a - k + h, y + k, a, y + k),
                K::L(a, b - k), K::C(a - k + h, b - k, a - k, b - k + h, a - k, b),
                K::L(x + k, b), K::C(x + k, b - k + h, x + k - h, b - k, x, b - k),
                K::L(x, y + k), K::C(x + k - h, y + k, x + k, y + k - h, x + k, y), K::Z,
            ], 0.4, 0xB89B5E));
            for (x, y) in [(16.5, 16.5), (280.5, 16.5), (16.5, 193.5), (280.5, 193.5)] {
                l.push(Is::Dolu(yildiz(x, y, 2.6, 0.38, 4), 0xB89B5E));
            }
            for s in [-1.0, 1.0] {
                l.push(Is::Cizgi(cizgi((148.5 + s * 5.0, 101.0), (148.5 + s * 48.0, 101.0)), 0.35, 0xB89B5E));
            }
            l.push(Is::Dolu(yildiz(148.5, 101.0, 2.0, 0.45, 4), 0xB89B5E));
            for x in [40.0, 195.0] {
                l.push(Is::Cizgi(cizgi((x, 167.0), (x + 62.0, 167.0)), 0.35, 0x9C9482));
            }
            // Kurdeleli mühür
            for s in [-1.0f32, 1.0] {
                l.push(Is::Dolu(cok(&[(148.5 + s * 1.0, 158.0), (148.5 + s * 9.5, 157.0), (148.5 + s * 13.0, 184.0), (148.5 + s * 8.0, 180.5), (148.5 + s * 4.5, 185.0)]), kar(r, 0, 0.12)));
            }
            l.push(Is::Dolu(yildiz(148.5, 156.0, 14.5, 0.9, 22), 0xC9A24B));
            l.push(Is::Dolu(daire(148.5, 156.0, 11.0), 0xE4C678));
            l.push(Is::Cizgi(daire(148.5, 156.0, 9.4), 0.4, 0xB88F38));
            l.push(Is::Dolu(yildiz(148.5, 156.4, 6.2, 0.42, 5), 0xB88F38));
        }
        1 => {
            l.push(Is::Dolu(dik([0.0, 0.0, 297.0, 210.0]), 0xFFFFFF));
            l.push(Is::Dolu(cok(&[(0.0, 0.0), (84.0, 0.0), (44.0, 210.0), (0.0, 210.0)]), kar(r, 0xFFFFFF, 0.78)));
            l.push(Is::Dolu(cok(&[(0.0, 0.0), (72.0, 0.0), (32.0, 210.0), (0.0, 210.0)]), r));
            l.push(Is::Dolu(cok(&[(0.0, 118.0), (49.5, 118.0), (32.0, 210.0), (0.0, 210.0)]), kar(r, 0, 0.22)));
            l.push(Is::Dolu(cok(&[(297.0, 176.0), (297.0, 210.0), (254.0, 210.0)]), r));
            l.push(Is::Dolu(cok(&[(297.0, 163.0), (297.0, 171.5), (248.0, 210.0), (237.0, 210.0)]), kar(r, 0xFFFFFF, 0.55)));
            l.push(Is::Dolu(dik([98.0, 52.5, 34.0, 1.6]), 0xE5A52F));
            l.push(Is::Cizgi(cizgi((204.0, 172.0), (246.0, 172.0)), 0.35, 0x9AA3AE));
            // Madalya
            for s in [-1.0f32, 1.0] {
                l.push(Is::Dolu(cok(&[(32.0 + s * 1.0, 62.0), (32.0 + s * 9.0, 60.0), (32.0 + s * 12.0, 86.0), (32.0 + s * 7.5, 82.5), (32.0 + s * 4.0, 87.0)]), kar(r, 0xFFFFFF, 0.3)));
            }
            l.push(Is::Dolu(yildiz(32.0, 56.0, 16.0, 0.89, 18), 0xFFFFFF));
            l.push(Is::Dolu(daire(32.0, 56.0, 11.5), 0xE5A52F));
            l.push(Is::Dolu(yildiz(32.0, 56.5, 7.0, 0.42, 5), 0xFFFFFF));
        }
        2 => {
            l.push(Is::Dolu(dik([0.0, 0.0, 297.0, 210.0]), kar(r, 0xFFFFFF, 0.72)));
            let (x, y, a, b, k) = (12.0, 12.0, 285.0, 198.0, 12.0);
            l.push(Is::Dolu(vec![K::M(x + k, y), K::L(a - k, y), K::C(a - k / 2.0, y, a, y + k / 2.0, a, y + k), K::L(a, b - k), K::C(a, b - k / 2.0, a - k / 2.0, b, a - k, b), K::L(x + k, b), K::C(x + k / 2.0, b, x, b - k / 2.0, x, b - k), K::L(x, y + k), K::C(x, y + k / 2.0, x + k / 2.0, y, x + k, y), K::Z], 0xFFFDF6));
            // Tepeler ve gökkuşağı
            for (i, c) in [0xE4572E, 0xF2A541, 0xF6D55C, 0x4DB6A2, 0x4A8FD6].into_iter().enumerate() {
                l.push(Is::Dolu(daire(148.5, 198.0, 34.0 - i as f32 * 4.6), c));
            }
            l.push(Is::Dolu(daire(148.5, 198.0, 11.0), 0xFFFDF6));
            l.push(Is::Dolu(vec![K::M(12.0, 187.0), K::C(50.0, 166.0, 90.0, 176.0, 148.0, 186.0), K::C(200.0, 195.0, 240.0, 166.0, 285.0, 182.0), K::L(285.0, 186.0), K::C(285.0, 192.0, 279.0, 198.0, 273.0, 198.0), K::L(24.0, 198.0), K::C(18.0, 198.0, 12.0, 192.0, 12.0, 186.0), K::Z], 0x8CCB8A));
            l.push(Is::Dolu(dik([0.0, 198.0, 297.0, 12.0]), kar(r, 0xFFFFFF, 0.72)));
            let c = [0xE4572E, 0xF2A541, 0x4DB6A2, 0x4A8FD6, 0x9B6BD3];
            for (i, (x, y)) in [(28.0, 30.0), (46.0, 58.0), (24.0, 86.0), (62.0, 26.0), (40.0, 112.0), (30.0, 138.0), (269.0, 30.0), (251.0, 58.0), (273.0, 86.0), (235.0, 26.0), (257.0, 112.0), (267.0, 138.0)].into_iter().enumerate() {
                let r = c[i % 5];
                l.push(match i % 3 {
                    0 => Is::Dolu(yildiz(x, y, 5.0, 0.45, 5), r),
                    1 => Is::Dolu(daire(x, y, 2.6), r),
                    _ => Is::Cizgi(vec![K::M(x - 5.0, y), K::C(x - 2.5, y - 5.0, x - 1.5, y + 5.0, x + 1.0, y), K::C(x + 2.5, y - 4.0, x + 4.0, y + 3.0, x + 6.0, y - 1.0)], 1.1, r),
                });
            }
            for s in [42.0, 185.0] {
                l.push(Is::Cizgi(cizgi((s, 146.0), (s + 70.0, 146.0)), 0.5, 0xB9BCCB));
            }
        }
        3 => {
            l.push(Is::Dolu(dik([0.0, 0.0, 297.0, 210.0]), 0x141B33));
            // Yanlardan süzülen ışık
            for (i, x) in [0.0f32, 26.0, 52.0].into_iter().enumerate() {
                let c = kar(0x141B33, 0x31406F, 0.75 - i as f32 * 0.22);
                l.push(Is::Dolu(cok(&[(x, 0.0), (x + 26.0, 0.0), (0.0, 95.0 + x * 1.9 + 45.0), (0.0, 95.0 + x * 1.9 - 95.0 * (i == 0) as u8 as f32)]), c));
                l.push(Is::Dolu(cok(&[(297.0 - x, 210.0), (271.0 - x, 210.0), (297.0, 115.0 - x * 1.9 - 45.0), (297.0, 115.0 - x * 1.9 + 95.0 * (i == 0) as u8 as f32)]), c));
            }
            l.push(Is::Cizgi(dik([11.0, 11.0, 275.0, 188.0]), 0.9, r));
            l.push(Is::Cizgi(dik([14.0, 14.0, 269.0, 182.0]), 0.3, r));
            for (x, y, a, b) in [(14.0, 14.0, 1.0, 1.0), (283.0, 14.0, -1.0, 1.0), (14.0, 196.0, 1.0, -1.0), (283.0, 196.0, -1.0, -1.0)] {
                for d in [6.0, 11.0, 16.0] {
                    l.push(Is::Cizgi(cizgi((x + a * d, y), (x, y + b * d)), 0.3, r));
                }
            }
            l.push(Is::Dolu(yildiz(148.5, 29.0, 5.0, 0.42, 5), r));
            for s in [-1.0f32, 1.0] {
                l.push(Is::Dolu(yildiz(148.5 + s * 12.0, 30.5, 3.0, 0.42, 5), r));
                l.push(Is::Cizgi(cizgi((148.5 + s * 5.0, 64.0), (148.5 + s * 52.0, 64.0)), 0.35, r));
                dal(&mut l, 148.5 + s * 2.0, 190.0, 26.0, if s > 0.0 { -8.0 } else { -172.0 }, -s * 6.0, r, kar(r, 0x141B33, 0.35));
            }
            l.push(Is::Dolu(yildiz(148.5, 64.0, 2.0, 0.4, 4), r));
        }
        4 => {
            l.push(Is::Dolu(dik([0.0, 0.0, 148.0, 210.0]), 0xFCFBF6));
            let (a, b) = (kar(r, 0xFFFFFF, 0.18), kar(r, 0xFFFFFF, 0.5));
            let c = kar(r, 0xFFFFFF, 0.68);
            for (x, y, s, t) in [(4.0, 4.0, 1.0f32, 1.0f32), (144.0, 206.0, -1.0, -1.0)] {
                let don = if s > 0.0 { 0.0 } else { 180.0 };
                dal(&mut l, x - s * 6.0, y + t * 30.0, 62.0, don - 28.0, 7.0, c, kar(c, 0xFFFFFF, 0.4));
                dal(&mut l, x - s * 6.0, y - t * 2.0, 74.0, don + 12.0, -3.0, a, b);
                dal(&mut l, x - s * 4.0, y - t * 6.0, 62.0, don + 72.0, 4.0, b, a);
                for (dx, dy, r) in [(16.0, 26.0, 2.2), (24.0, 21.0, 1.6), (30.0, 28.0, 1.3), (12.0, 36.0, 1.4)] {
                    l.push(Is::Dolu(daire(x + s * dx, y + t * dy, r), 0xE9A7A0));
                }
            }
            l.push(Is::Cizgi(cizgi((62.0, 88.0), (86.0, 88.0)), 0.35, b));
        }
        _ => {
            l.push(Is::Dolu(dik([0.0, 0.0, 148.0, 210.0]), r));
            for i in 0..9 {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
                l.push(Is::Cizgi(cizgi((74.0 + a.cos() * 63.0, 76.0 + a.sin() * 63.0), (74.0 + a.cos() * 130.0, 76.0 + a.sin() * 130.0)), 0.35, kar(r, 0xD9B061, 0.55)));
            }
            let kemer = |d: f32| {
                let (x, y, a, r) = (14.0 + d, 76.0, 134.0 - d, 60.0 - d);
                let k = r * 0.5523;
                vec![K::M(x, 196.0 - d), K::L(x, y), K::C(x, y - k, 74.0 - k, y - r, 74.0, y - r), K::C(74.0 + k, y - r, a, y - k, a, y), K::L(a, 196.0 - d), K::Z]
            };
            l.push(Is::Dolu(kemer(0.0), 0xD9B061));
            l.push(Is::Dolu(kemer(1.3), 0xFBF7EC));
            l.push(Is::Cizgi(kemer(4.5), 0.35, 0xC29B4A));
            for i in 0..7 {
                let a = std::f32::consts::PI * (1.0 + (i as f32 + 0.5) / 7.0);
                l.push(Is::Dolu(cok(&[(74.0, 44.0), (74.0 + (a - 0.1).cos() * 15.0, 44.0 + (a - 0.1).sin() * 15.0), (74.0 + a.cos() * 18.0, 44.0 + a.sin() * 18.0), (74.0 + (a + 0.1).cos() * 15.0, 44.0 + (a + 0.1).sin() * 15.0)]), 0xD9B061));
            }
            l.push(Is::Dolu(daire(74.0, 44.0, 4.0), r));
            l.push(Is::Cizgi(cizgi((56.0, 47.5), (92.0, 47.5)), 0.5, 0xD9B061));
            for s in [-1.0f32, 1.0] {
                l.push(Is::Cizgi(cizgi((74.0 + s * 4.0, 176.0), (74.0 + s * 26.0, 176.0)), 0.35, 0xC29B4A));
            }
            l.push(Is::Dolu(yildiz(74.0, 176.0, 2.4, 0.42, 4), 0xC29B4A));
        }
    }
    l
}
pub type Resimler = HashMap<String, Arc<Gorsel>>;

pub fn zemin(b: &Belge, r: &Resimler) -> Vec<Is> {
    match &b.zemin {
        Zemin::Sablon(n) => sablon(*n, b.renk),
        Zemin::Dosya(d) => {
            let mut l = vec![Is::Dolu(dik([0.0, 0.0, b.en, b.boy]), 0xFFFFFF)];
            l.extend(r.get(d).map(|g| Is::Resim(g.clone(), [0.0, 0.0, b.en, b.boy])));
            l
        }
    }
}
pub fn ustu(b: &Belge, r: &Resimler, doldur: &dyn Fn(&str) -> String) -> Vec<Is> {
    let mut l = vec![];
    for a in &b.alanlar {
        match &a.resim {
            Some(d) => l.extend(r.get(d).map(|g| Is::Resim(g.clone(), a.kutu))),
            None => l.extend(yerles(&doldur(&a.metin), &Bicim { font: a.font, punto: a.punto, kalin: a.kalin, italik: a.italik, hiza: a.hiza, ara: a.ara, renk: if a.ana { b.renk } else { a.renk } }, a.kutu).0),
        }
    }
    l
}
