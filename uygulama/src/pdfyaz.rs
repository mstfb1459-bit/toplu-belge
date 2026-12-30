//! Küçük PDF yazıcı. Yazılar çizgi olarak ama metin bilgisiyle gömülür: her yerde aynı görünür, aranır, kopyalanır.

use crate::cizim::{yuz, Gorsel, Is, K};
use corseus_ortak::image::{codecs::jpeg::JpegEncoder, DynamicImage};
use flate2::{write::ZlibEncoder, Compression};
use std::{
    collections::HashMap,
    fmt::Write as _,
    io::Write as _,
    sync::Arc,
};

const PT: f32 = 72.0 / 25.4;

#[derive(Default)]
pub struct Pdf {
    /// Yüz başına harfler, ilk görülme sırasıyla.
    harf: HashMap<u8, (HashMap<u16, usize>, Vec<(u16, char)>)>,
    gorsel: Vec<Arc<Gorsel>>,
    zemin: Vec<u8>,
    sayfa: Vec<Vec<u8>>,
}
fn sik(v: &[u8]) -> Vec<u8> {
    let mut z = ZlibEncoder::new(vec![], Compression::new(6));
    let _ = z.write_all(v);
    z.finish().unwrap_or_default()
}
fn rn(r: u32) -> String {
    let c = |k: u32| (r >> k & 255) as f32 / 255.0;
    format!("{:.3} {:.3} {:.3}", c(16), c(8), c(0))
}
fn yol(s: &mut String, k: &[K]) {
    for k in k {
        let _ = match *k {
            K::M(x, y) => writeln!(s, "{x:.2} {y:.2} m"),
            K::L(x, y) => writeln!(s, "{x:.2} {y:.2} l"),
            K::C(a, b, c, d, x, y) => writeln!(s, "{a:.2} {b:.2} {c:.2} {d:.2} {x:.2} {y:.2} c"),
            K::Z => writeln!(s, "h"),
        };
    }
}

impl Pdf {
    fn kod(&mut self, l: &[Is]) -> Vec<u8> {
        let mut s = String::new();
        for i in l {
            match i {
                Is::Dolu(k, r) => {
                    let _ = writeln!(s, "{} rg", rn(*r));
                    yol(&mut s, k);
                    s.push_str("f\n");
                }
                Is::Cizgi(k, en, r) => {
                    let _ = writeln!(s, "{} RG {en:.2} w 1 J", rn(*r));
                    yol(&mut s, k);
                    s.push_str("S\n");
                }
                Is::Resim(g, k) => {
                    let n = self.gorsel.iter().position(|x| Arc::ptr_eq(x, g)).unwrap_or_else(|| {
                        self.gorsel.push(g.clone());
                        self.gorsel.len() - 1
                    });
                    let _ = writeln!(s, "q {:.3} 0 0 {:.3} {:.3} {:.3} cm /I{n} Do Q", k[2], -k[3], k[0], k[1] + k[3]);
                }
                Is::Yazi(h, y, boy, r) => {
                    let _ = writeln!(s, "BT {} rg", rn(*r));
                    let mut i = 0;
                    while i < h.len() {
                        let f = h[i].yuz;
                        let Some(yz) = yuz(f) else { break };
                        // Aynı yazı tipinden ardışık harfler tek parça yazılır; 255 harften sonrası yeni tip sayılır.
                        let mut parca = None;
                        let mut x = h[i].x;
                        let bas = x;
                        let mut t = String::new();
                        while let Some(k) = h.get(i).filter(|k| k.yuz == f) {
                            let (sira, liste) = self.harf.entry(f).or_default();
                            let n = *sira.entry(k.no).or_insert_with(|| {
                                liste.push((k.no, k.ch));
                                liste.len() - 1
                            });
                            if *parca.get_or_insert(n / 255) != n / 255 {
                                break;
                            }
                            let d = (x - k.x) / boy * 1000.0;
                            if d.abs() > 0.5 {
                                let _ = write!(t, ">{d:.1}<");
                                x = k.x;
                            }
                            let _ = write!(t, "{:02X}", n % 255 + 1);
                            x += yz.en(k.no) / yz.upem() * boy;
                            i += 1;
                        }
                        let _ = writeln!(s, "/F{f}_{} {boy:.3} Tf 1 0 0 -1 {bas:.3} {y:.3} Tm [<{t}>] TJ", parca.unwrap_or(0));
                    }
                    s.push_str("ET\n");
                }
            }
        }
        s.into_bytes()
    }
    pub fn zemin(&mut self, l: &[Is]) {
        self.zemin = self.kod(l);
    }
    pub fn sayfa(&mut self, l: &[Is]) {
        let k = self.kod(l);
        self.sayfa.push(k);
    }
    pub fn bitir(self, en: f32, boy: f32, baslik: &str) -> Vec<u8> {
        let mut o: Vec<Vec<u8>> = vec![vec![]; 4]; // 1 katalog, 2 sayfalar, 3 kaynaklar, 4 bilgi
        let akis = |ek: &str, v: &[u8]| {
            let mut b = format!("<<{ek}/Length {}>>stream\n", v.len()).into_bytes();
            b.extend_from_slice(v);
            b.extend_from_slice(b"\nendstream");
            b
        };
        let ekle = |o: &mut Vec<Vec<u8>>, v: Vec<u8>| {
            o.push(v);
            o.len()
        };
        let mut resim = String::new();
        for (i, g) in self.gorsel.iter().enumerate() {
            let (w, h) = g.r.dimensions();
            let (renk, saydam) = g.basili.get_or_init(|| {
                let rgb = DynamicImage::ImageRgba8(g.r.clone()).into_rgb8();
                if g.saydam {
                    (sik(rgb.as_raw()), sik(&g.r.pixels().map(|p| p[3]).collect::<Vec<_>>()))
                } else {
                    let mut b = vec![];
                    let _ = JpegEncoder::new_with_quality(&mut b, 91).encode_image(&rgb);
                    (b, vec![])
                }
            });
            let bas = format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/BitsPerComponent 8");
            let n = if g.saydam {
                let m = ekle(&mut o, akis(&format!("{bas}/ColorSpace/DeviceGray/Filter/FlateDecode"), saydam));
                ekle(&mut o, akis(&format!("{bas}/ColorSpace/DeviceRGB/Filter/FlateDecode/SMask {m} 0 R"), renk))
            } else {
                ekle(&mut o, akis(&format!("{bas}/ColorSpace/DeviceRGB/Filter/DCTDecode"), renk))
            };
            let _ = write!(resim, "/I{i} {n} 0 R");
        }
        let mut font = String::new();
        let mut yuzler: Vec<_> = self.harf.iter().collect();
        yuzler.sort_by_key(|y| *y.0);
        for (f, (_, liste)) in yuzler {
            let Some(yz) = yuz(*f) else { continue };
            for (p, l) in liste.chunks(255).enumerate() {
                let (mut cp, mut fark, mut enler, mut uni) = (String::new(), String::new(), String::new(), String::new());
                for (i, (no, ch)) in l.iter().enumerate() {
                    let w = yz.en(*no);
                    let mut s = format!("{w:.0} 0 -10000 -10000 20000 20000 d1\n");
                    let k = yz.cizgi(*no);
                    if !k.is_empty() {
                        yol(&mut s, &k);
                        s.push_str("f\n");
                    }
                    let n = ekle(&mut o, akis("/Filter/FlateDecode", &sik(s.as_bytes())));
                    let _ = write!(cp, "/g{i} {n} 0 R");
                    let _ = write!(fark, "/g{i}");
                    let _ = write!(enler, "{w:.0} ");
                    let mut b = [0u16; 2];
                    let u: String = ch.encode_utf16(&mut b).iter().map(|u| format!("{u:04X}")).collect();
                    // Bir öbekte en çok 100 satır olabilir.
                    if i % 100 == 0 {
                        let _ = write!(uni, "{}{} beginbfchar\n", if i > 0 { "endbfchar\n" } else { "" }, (l.len() - i).min(100));
                    }
                    let _ = writeln!(uni, "<{:02X}> <{u}>", i + 1);
                }
                let cm = format!("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CMapName /U def\n/CMapType 2 def\n1 begincodespacerange\n<00> <FF>\nendcodespacerange\n{uni}endbfchar\nendcmap\nend end");
                let u = ekle(&mut o, akis("/Filter/FlateDecode", &sik(cm.as_bytes())));
                let b = 1.0 / yz.upem();
                let n = ekle(&mut o, format!("<</Type/Font/Subtype/Type3/FontBBox[0 0 0 0]/FontMatrix[{b:.8} 0 0 {b:.8} 0 0]/CharProcs<<{cp}>>/Encoding<</Type/Encoding/Differences[1{fark}]>>/FirstChar 1/LastChar {}/Widths[{enler}]/ToUnicode {u} 0 R/Resources<<>>>>", l.len()).into_bytes());
                let _ = write!(font, "/F{f}_{p} {n} 0 R");
            }
        }
        let (w, h) = (en * PT, boy * PT);
        let z = ekle(&mut o, akis(&format!("/Type/XObject/Subtype/Form/BBox[0 0 {en:.2} {boy:.2}]/Resources<</XObject<<{resim}>>/Font<<{font}>>>>/Filter/FlateDecode"), &sik(&self.zemin)));
        o[2] = format!("<</XObject<<{resim}/Z {z} 0 R>>/Font<<{font}>>>>").into_bytes();
        let mut cocuk = String::new();
        for s in &self.sayfa {
            let mut v = format!("{PT:.5} 0 0 {:.5} 0 {h:.3} cm\n/Z Do\n", -PT).into_bytes();
            v.extend_from_slice(s);
            let c = ekle(&mut o, akis("/Filter/FlateDecode", &sik(&v)));
            let n = ekle(&mut o, format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 {w:.2} {h:.2}]/Resources 3 0 R/Contents {c} 0 R>>").into_bytes());
            let _ = write!(cocuk, "{n} 0 R ");
        }
        o[0] = b"<</Type/Catalog/Pages 2 0 R>>".to_vec();
        o[1] = format!("<</Type/Pages/Count {}/Kids[{cocuk}]>>", self.sayfa.len()).into_bytes();
        let ad: String = baslik.encode_utf16().map(|u| format!("{u:04X}")).collect();
        o[3] = format!("<</Title<FEFF{ad}>/Producer(Toplu Belge)>>").into_bytes();
        let mut b = b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut yer = vec![];
        for (i, v) in o.iter().enumerate() {
            yer.push(b.len());
            b.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
            b.extend_from_slice(v);
            b.extend_from_slice(b"\nendobj\n");
        }
        let x = b.len();
        let mut s = format!("xref\n0 {}\n0000000000 65535 f \n", o.len() + 1);
        for y in yer {
            let _ = write!(s, "{y:010} 00000 n \n");
        }
        let _ = write!(s, "trailer\n<</Size {}/Root 1 0 R/Info 4 0 R>>\nstartxref\n{x}\n%%EOF\n", o.len() + 1);
        b.extend_from_slice(s.as_bytes());
        b
    }
}
