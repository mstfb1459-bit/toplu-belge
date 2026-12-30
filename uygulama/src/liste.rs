//! Excel, CSV ya da yazılan isimlerden liste. Yazılardaki {Sütun} yerleri buradan dolar.

use corseus_ortak::{
    dil::iki,
    dosya, ikif,
    tablo::{self, Huc},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

pub const EN_COK: usize = 5000;

#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Liste {
    pub sutun: Vec<String>,
    pub satir: Vec<Vec<String>>,
}
fn sade(m: &str) -> String {
    m.trim().to_lowercase().replace('\u{307}', "").chars().map(|c| match c { 'ı' => 'i', 'ş' => 's', 'ğ' => 'g', 'ü' => 'u', 'ö' => 'o', 'ç' => 'c', c => c }).collect()
}
fn kelimeler(m: &str) -> Vec<String> {
    sade(m).split(|c: char| !c.is_alphanumeric()).filter(|k| !k.is_empty()).map(str::to_string).collect()
}
const AD: &[&str] = &["ad", "adi", "isim", "ismi", "name", "ogrenci", "katilimci", "davetli", "kisi", "calisan", "personel", "student", "attendee", "guest", "employee", "recipient", "participant"];
const SOYAD: &[&str] = &["soyad", "soyadi", "soyisim", "soyismi", "surname"];
const BASKA: &[&str] = &["no", "sira", "tarih", "date", "sinif", "class", "grade", "kurs", "course", "bolum", "department", "puan", "score", "email", "eposta", "telefon", "phone", "unvan", "title", "masa", "table", "derece", "sehir", "city", "gorev", "role", "adres", "address", "okul", "school", "konu", "sube", "saat", "time"];

fn var(k: &[String], l: &[&str]) -> bool {
    k.iter().any(|k| l.contains(&k.as_str()))
}
fn soyad_mi(k: &[String]) -> bool {
    // "Last name" yalnız soyadıdır, "Ad Soyad" tam isimdir.
    (var(k, SOYAD) && !var(k, AD)) || ["last name", "family name"].contains(&k.join(" ").as_str())
}
fn baslik_mi(m: &str) -> bool {
    let k = kelimeler(m);
    !k.is_empty() && k.len() <= 4 && (var(&k, AD) || var(&k, SOYAD) || var(&k, BASKA))
}

impl Liste {
    pub fn cevir(s: Vec<Vec<String>>) -> Self {
        let mut s: Vec<Vec<String>> = s.into_iter().map(|r| r.into_iter().map(|h| h.trim().to_string()).collect::<Vec<_>>()).filter(|r| r.iter().any(|h| !h.is_empty())).collect();
        let en = s.iter().map(Vec::len).max().unwrap_or(0);
        if en == 0 {
            return Self::default();
        }
        let ilk = &s[0];
        let basli = s.len() > 1 && ilk.iter().any(|h| baslik_mi(h)) && ilk.iter().filter(|h| !h.is_empty()).all(|h| h.chars().count() <= 40 && !h.bytes().all(|b| b.is_ascii_digit()));
        let mut sutun: Vec<String> = if basli { s.remove(0) } else { vec![iki("Ad Soyad", "Full Name").into()] };
        sutun.resize(en, String::new());
        let mut gorulen = HashSet::new();
        for (i, a) in sutun.iter_mut().enumerate() {
            *a = a.replace(['{', '}', '\n', '\r'], " ").trim().to_string();
            if a.is_empty() {
                *a = ikif!("Sütun {}", "Column {}", i + 1);
            }
            let asil = a.clone();
            let mut n = 2;
            while !gorulen.insert(sade(a)) {
                *a = format!("{asil} {n}");
                n += 1;
            }
        }
        for r in &mut s {
            r.resize(en, String::new());
        }
        s.truncate(EN_COK);
        // Ad ve soyad ayrı sütunlardaysa birleşiği de hazır gelir.
        let k: Vec<_> = sutun.iter().map(|a| kelimeler(a)).collect();
        let soy = k.iter().position(|k| soyad_mi(k));
        let ad = k.iter().position(|k| var(k, AD) && !soyad_mi(k));
        if let (Some(a), Some(b)) = (ad, soy) {
            let yeni = iki("Ad Soyad", "Full Name");
            if gorulen.insert(sade(yeni)) {
                for r in &mut s {
                    let m = format!("{} {}", r[a], r[b]).trim().to_string();
                    r.insert(0, m);
                }
                sutun.insert(0, yeni.into());
            }
        }
        Self { sutun, satir: s }
    }
    pub fn dosyadan(y: &Path) -> Result<Self, String> {
        let ad = dosya::ad(y);
        let (s, _) = tablo::oku(y, false).map_err(|h| format!("{ad}: {h}"))?;
        s.into_iter()
            .map(|s| Self::cevir(s.satirlar.iter().map(|r| r.iter().map(Huc::metin).map(|m| m.into_owned()).collect()).collect()))
            .find(|l| !l.satir.is_empty())
            .ok_or_else(|| ikif!("{ad} içinde isim bulamadım.", "No names found in {ad}."))
    }
    pub fn metinden(m: &str) -> Self {
        let ayrac = if m.contains('\t') { '\t' } else if m.contains(';') { ';' } else { '\t' };
        Self::cevir(tablo::csv_coz(m, ayrac, EN_COK + 1))
    }
    /// Düzenleme kutusuna yazılacak hâli.
    pub fn metne(&self) -> String {
        let sade = |h: &String| h.replace(['\t', '\n', '\r'], " ");
        let r = |r: &Vec<String>| r.iter().map(sade).collect::<Vec<_>>().join("\t");
        let mut l = vec![];
        if self.sutun.len() > 1 {
            l.push(r(&self.sutun));
        }
        l.extend(self.satir.iter().map(r));
        l.join("\n")
    }
    /// Kişinin adını taşıyan sütun.
    pub fn ad_sutunu(&self) -> usize {
        let k: Vec<_> = self.sutun.iter().map(|a| kelimeler(a)).collect();
        let bul = |f: &dyn Fn(&Vec<String>) -> bool| k.iter().position(f);
        bul(&|k| var(k, AD) && var(k, SOYAD)).or_else(|| bul(&|k| k.join(" ") == "full name")).or_else(|| bul(&|k| var(k, AD) && !soyad_mi(k))).unwrap_or(0)
    }
    pub fn no(&self, ad: &str) -> Option<usize> {
        let a = sade(ad);
        self.sutun.iter().position(|s| sade(s) == a)
    }
    pub fn doldur(&self, m: &str, satir: Option<usize>) -> String {
        let mut s = String::new();
        let mut k = m;
        while let Some(i) = k.find('{') {
            s.push_str(&k[..i]);
            let Some(j) = k[i..].find('}') else {
                k = &k[i..];
                break;
            };
            let ic = &k[i + 1..i + j];
            match (self.no(ic), satir.and_then(|n| self.satir.get(n))) {
                (Some(n), Some(r)) => s.push_str(&r[n]),
                (None, Some(_)) => s.push_str(&k[i..=i + j]),
                // Liste yokken örnek bir ad görünür.
                (_, None) => s.push_str(if var(&kelimeler(ic), AD) { iki("Ayşe Yılmaz", "Emma Carter") } else { ic }),
            }
            k = &k[i + j + 1..];
        }
        s.push_str(k);
        s
    }
    /// Yazılarda geçen ama listede olmayan sütunlar.
    pub fn eksik<'a>(&self, m: impl Iterator<Item = &'a str>) -> Vec<String> {
        let mut v = vec![];
        for m in m {
            for p in m.split('{').skip(1) {
                if let Some((ic, _)) = p.split_once('}') {
                    if self.no(ic).is_none() && !v.iter().any(|x| x == ic) {
                        v.push(ic.to_string());
                    }
                }
            }
        }
        v
    }
}
/// Windows'un dosya adında istemediği harfler ayıklanır.
pub fn dosya_adi(m: &str) -> String {
    let s: String = m.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s: String = s.chars().take(100).collect();
    let s = s.trim_end_matches(['.', ' ']).to_string();
    let kok = s.split('.').next().unwrap_or("").trim().to_uppercase();
    let yasak = ["CON", "PRN", "AUX", "NUL"].contains(&kok.as_str()) || kok.len() == 4 && (kok.starts_with("COM") || kok.starts_with("LPT")) && kok.as_bytes()[3].is_ascii_digit();
    if yasak { format!("_{s}") } else { s }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{pdfyaz::Pdf, sablon};
    fn l(m: &str) -> Liste {
        Liste::metinden(m)
    }
    #[test]
    fn listeler() {
        let a = l("Ayşe Kaya\nMert Er\n\nCan Öz");
        assert_eq!((a.sutun.len(), a.satir.len()), (1, 3));
        let a = l("Sıra No\tAdı\tSoyadı\tPuan\n1\tAyşe\tKaya\t90\n2\tMert\tEr\t");
        assert_eq!(a.sutun[a.ad_sutunu()], iki("Ad Soyad", "Full Name"));
        assert_eq!(a.satir[1], ["Mert Er", "2", "Mert", "Er", ""]);
        assert_eq!(a.doldur("Sayın {ad soyad}, puan: {PUAN}{Yok}", Some(0)), "Sayın Ayşe Kaya, puan: 90{Yok}");
        assert_eq!(a.eksik(["{Puan} {Sınıf}", "{sınıf"].into_iter()), ["Sınıf"]);
        assert_eq!(l(&a.metne()), a);
        let a = l("Name;Class\nNo Name;4\nAnn;5");
        assert_eq!((a.satir.len(), a.ad_sutunu()), (2, 0));
        assert_eq!(l("Table;Guest name\n3;Ann").ad_sutunu(), 1);
        let a = l("First name;Last name;Course\nEmma;Reed;Art");
        assert_eq!((a.ad_sutunu(), a.satir[0][0].as_str()), (0, "Emma Reed"));
        assert_eq!(l("No;Ad Soyad\n3;Ann Lee").ad_sutunu(), 1);
        assert_eq!(l("").satir.len(), 0);
    }
    #[test]
    fn adlar() {
        assert_eq!(dosya_adi(" A/B: C?. "), "A B C");
        assert_eq!(dosya_adi("con"), "_con");
        assert_eq!(dosya_adi("..."), "");
    }
    #[test]
    fn pdf_yazilir() {
        let li = l("Ayşe Gül Işık\nMert Çağrı Öztürk");
        let kok = std::env::temp_dir().join("toplu-belge-sina");
        let _ = std::fs::create_dir_all(&kok);
        for n in 0..sablon::ADET {
            let b = sablon::hazir(n, &li.sutun[0]);
            let mut p = Pdf::default();
            p.zemin(&sablon::zemin(&b, &Default::default()));
            for i in 0..2 {
                p.sayfa(&sablon::ustu(&b, &Default::default(), &|m| li.doldur(m, Some(i))));
            }
            let v = p.bitir(b.en, b.boy, "Deneme");
            assert!(v.len() < 80_000, "{}", v.len());
            std::fs::write(kok.join(format!("{n}.pdf")), v).unwrap();
        }
    }
}
