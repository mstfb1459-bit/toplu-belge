//! Çalışma masası: solda belge, sağda isimler ya da seçili yazının ayarları.

use crate::*;

const SIMGE_K: [&str; 3] = ["\u{E8E4}", "\u{E8E3}", "\u{E8E2}"];

fn etiket(ui: &mut Ui, m: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(m).font(kalin(12.5)).color(ton::sonuk()));
}
fn nokta(ui: &mut Ui, ad: &str, r: u32, secili: bool) -> bool {
    let (q, c) = ui.allocate_exact_size(vec2(25.0, 26.0), Sense::click());
    ui.painter().circle(q.center(), 8.5, ton::renk(r), Stroke::new(1.0_f32, ton::kenar()));
    if secili {
        ui.painter().circle_stroke(q.center(), 11.5, Stroke::new(2.0_f32, ton::yazi()));
    }
    ad_ver(&c, ad);
    c.on_hover_text(ad).clicked()
}
fn renk_adi(i: usize) -> &'static str {
    match i {
        0 => iki("Koyu yeşil", "Teal"),
        1 => iki("Lacivert", "Navy"),
        2 => iki("Bordo", "Burgundy"),
        3 => iki("Mor", "Purple"),
        4 => iki("Altın", "Gold"),
        5 => iki("Yeşil", "Green"),
        6 => iki("Pembe", "Pink"),
        _ => iki("Kömür", "Charcoal"),
    }
}

impl Program {
    pub fn masa(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let n = self.d.liste.satir.len();
        let ust = Rect::from_min_size(r.min, vec2(r.width(), 48.0));
        let p = ui.painter().clone();
        let bas = match n {
            0 => iki("Tasarım hazır, isimler eksik", "Design ready, names missing").to_string(),
            1 => iki("1 belge hazır", "1 document ready").into(),
            _ => ikif!("{n} belge hazır", "{n} documents ready"),
        };
        let mut sag = 0.0;
        ui.allocate_new_ui(UiBuilder::new().max_rect(ust).layout(Layout::right_to_left(Align::Center)), |ui| {
            k.ayar_dugmesi(ui, 36.0);
            if tema::dugme(ui, "\u{E790}", iki("Tasarımı değiştir", "Change design"), Tur::Yan, 36.0, 0.0).clicked() {
                self.tasarim = true;
                self.secili = None;
            }
            if tema::ikon_dugme(ui, "\u{E7A6}", iki("Yinele", "Redo"), Tur::Sade, 36.0, false).clicked() {
                self.geri(true);
            }
            if tema::ikon_dugme(ui, "\u{E7A7}", iki("Geri al", "Undo"), Tur::Sade, 36.0, false).clicked() {
                self.geri(false);
            }
            sag = ui.min_rect().left();
        });
        let en = (sag - r.left() - 12.0).max(60.0);
        p.galley(r.min, kisalt(&p, &bas, kalin(24.0), ton::yazi(), en), ton::yazi());
        let eksik = if n > 0 { self.d.liste.eksik(self.d.belge.iter().flat_map(|b| b.alanlar.iter().map(|a| a.metin.as_str()))) } else { vec![] };
        let (alt, c) = if let Some(e) = eksik.first() {
            (ikif!("Yazıda geçen {{{e}}} sütunu listede yok.", "The text uses {{{e}}}, which isn't in your list."), ton::okunur(Color32::from_rgb(0xB0, 0x3A, 0x1E), ton::zemin(), 4.5))
        } else if n == 0 {
            (iki("Sağdan isim listeni ekle.", "Add your name list on the right.").into(), ton::sonuk())
        } else {
            (iki("Taşımak için tut, değiştirmek için yazıya tıkla.", "Drag to move, click a text to change it.").into(), ton::sonuk())
        };
        p.galley(r.min + vec2(0.0, 31.0), kisalt(&p, &alt, yazi(13.5), c, en), c);

        let govde = Rect::from_min_max(pos2(r.left(), ust.bottom() + 14.0), r.max);
        let orta = Rect::from_min_max(govde.min, pos2(govde.right() - SAG - 20.0, govde.bottom()));
        self.alt(ui, k, Rect::from_min_max(pos2(orta.left(), orta.bottom() - 38.0), orta.max));
        self.belge(ui, Rect::from_min_max(orta.min, pos2(orta.right(), orta.bottom() - 50.0)));
        let sag = Rect::from_min_max(pos2(govde.right() - SAG, govde.top()), govde.max);
        ui.painter().rect(sag, 12.0, ton::kart(), Stroke::new(1.0_f32, ton::kenar()));
        let mut u = ui.new_child(UiBuilder::new().max_rect(sag.shrink(14.0)).layout(Layout::top_down(Align::Min)));
        u.set_clip_rect(sag.shrink(1.0));
        if self.secili.is_some_and(|s| self.d.belge.as_ref().is_some_and(|b| s < b.alanlar.len())) {
            self.ozellik(&mut u);
        } else {
            self.secili = None;
            self.isimler(&mut u, k, sag.shrink(14.0));
        }
    }
    fn alt(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let t = ui.input(|i| i.time);
        let n = self.d.liste.satir.len();
        ui.allocate_new_ui(UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if n > 0 {
                if tema::ikon_dugme(ui, ikon::SOL, iki("Önceki", "Previous"), Tur::Yan, 34.0, false).clicked() {
                    self.gez(-1);
                }
                let (q, _) = ui.allocate_exact_size(vec2(84.0, 34.0), Sense::hover());
                ui.painter().text(q.center(), Align2::CENTER_CENTER, format!("{} / {n}", self.satir + 1), kalin(14.0), ton::yazi());
                if tema::ikon_dugme(ui, ikon::SAG, iki("Sonraki", "Next"), Tur::Yan, 34.0, false).clicked() {
                    self.gez(1);
                }
                ui.add_space(10.0);
            }
            if tema::dugme(ui, "\u{E8D2}", iki("Yazı ekle", "Add text"), Tur::Yan, 34.0, 0.0).clicked() {
                self.degis("yazı", t);
                let mut s = 0;
                if let Some(b) = &mut self.d.yaz().belge {
                    let kay = (b.alanlar.len() % 5) as f32 * 4.0;
                    let font = b.alanlar.first().map_or(0, |a| a.font);
                    // Koyu zeminde yeni yazı kaybolmasın.
                    let renk = if b.zemin == Zemin::Sablon(3) { 0xF6F1E4 } else { 0x2A3436 };
                    b.alanlar.push(Alan { kutu: [b.en * 0.25, b.boy * 0.44 + kay, b.en * 0.5, 12.0], metin: iki("Yeni yazı", "New text").into(), font, punto: 18.0, renk, ..Default::default() });
                    s = b.alanlar.len() - 1;
                }
                self.secili = Some(s);
                self.odak = true;
            }
            if tema::dugme(ui, "\u{EB9F}", iki("Resim ekle", "Add picture"), Tur::Yan, 34.0, 0.0).on_hover_text(iki("Logo, imza, mühür", "Logo, signature, stamp")).clicked() {
                self.dosya_sec(k, Nicin::Resim);
            }
            let sablon = self.d.belge.as_ref().is_some_and(|b| matches!(b.zemin, Zemin::Sablon(_)) || b.alanlar.iter().any(|a| a.ana));
            if sablon {
                let c = tema::dugme(ui, "\u{E790}", iki("Renk", "Colour"), Tur::Yan, 34.0, 0.0);
                let id = Id::new("renk-menu");
                if c.clicked() {
                    ui.memory_mut(|m| m.toggle_popup(id));
                }
                let simdi = self.d.belge.as_ref().map_or(0, |b| b.renk);
                let mut yeni = None;
                egui::popup::popup_above_or_below_widget(ui, id, &c, egui::AboveOrBelow::Above, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                    ui.set_width(250.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for (i, r) in sablon::RENK.into_iter().enumerate() {
                            if nokta(ui, renk_adi(i), r, r == simdi) {
                                yeni = Some(r);
                            }
                        }
                    });
                    ui.add_space(6.0);
                    yeni = yeni.or(ton::tek_renk(ui, iki("Kendi rengin", "Your colour"), simdi));
                });
                if let Some(y) = yeni.filter(|y| *y != simdi) {
                    self.degis("renk", t);
                    self.zemin_no += 1;
                    if let Some(b) = &mut self.d.yaz().belge {
                        b.renk = y;
                    }
                }
            }
        });
    }
    fn belge(&mut self, ui: &mut Ui, r: Rect) {
        let Some(b) = self.d.belge.clone() else { return };
        let o = (r.width() / b.en).min(r.height() / b.boy);
        let q = Rect::from_center_size(r.center(), vec2(b.en, b.boy) * o);
        let q = Rect::from_min_size(q.min.round(), q.size().round());
        let pp = ui.ctx().pixels_per_point();
        let (w, h) = ((q.width() * pp).round().max(1.0) as u32, (q.height() * pp).round().max(1.0) as u32);
        let no = (self.surum, self.satir, w, h);
        if self.sayfa.as_ref().map_or(true, |s| s.0 != no) {
            let om = w as f32 / b.en;
            let zn = (self.zemin_no, w, h);
            if self.zemin.as_ref().map_or(true, |z| z.0 != zn) {
                if let Some(mut pm) = Pixmap::new(w, h) {
                    cizim::boya(&mut pm, &sablon::zemin(&b, &self.resimler), om);
                    self.zemin = Some((zn, pm));
                }
            }
            if let Some((_, z)) = &self.zemin {
                let mut pm = z.clone();
                let l = &self.d.liste;
                let s = (!l.satir.is_empty()).then(|| self.satir.min(l.satir.len() - 1));
                cizim::boya(&mut pm, &sablon::ustu(&b, &self.resimler, &|m| l.doldur(m, s)), om);
                let g = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data());
                match &mut self.sayfa {
                    Some((n, t)) => {
                        t.set(g, egui::TextureOptions::LINEAR);
                        *n = no;
                    }
                    None => self.sayfa = Some((no, ui.ctx().load_texture("sayfa", g, egui::TextureOptions::LINEAR))),
                }
            }
        }
        let p = ui.painter_at(r.expand(14.0));
        for i in 0..4 {
            p.rect_filled(q.translate(vec2(0.0, 3.0)).expand(i as f32 * 1.5), 4.0, Color32::from_black_alpha(11));
        }
        if let Some((_, t)) = &self.sayfa {
            p.image(t.id(), q, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        let bos = ui.interact(r, Id::new("belge"), Sense::click());
        if bos.clicked() {
            self.secili = None;
        }
        // Seçili alan en üstte: üst üste binen yazılarda elden kaçmaz.
        let mut sira: Vec<usize> = (0..b.alanlar.len()).filter(|i| Some(*i) != self.secili).collect();
        sira.extend(self.secili.filter(|s| *s < b.alanlar.len()));
        for i in sira {
            self.alan(ui, &p, i, &b, q, o);
        }
    }
    fn alan(&mut self, ui: &mut Ui, p: &egui::Painter, i: usize, b: &Belge, q: Rect, o: f32) {
        let t = ui.input(|i| i.time);
        let a = &b.alanlar[i];
        let yer = |k: [f32; 4]| Rect::from_min_size(q.min + vec2(k[0], k[1]) * o, vec2(k[2], k[3]) * o);
        let e = yer(a.kutu);
        let id = Id::new(("alan", i));
        let c = ui.interact(e.expand(2.0), id, Sense::click_and_drag());
        let ad = if a.resim.is_some() { ikif!("Resim {}", "Picture {}", i + 1) } else { ikif!("Yazı: {}", "Text: {}", a.metin.lines().next().unwrap_or("")) };
        ad_ver(&c, ad);
        let sec = self.secili == Some(i);
        if c.clicked() || c.drag_started() {
            self.secili = Some(i);
        }
        if c.double_clicked() && a.resim.is_none() {
            self.odak = true;
        }
        let mut yeni: Option<([f32; 4], f32)> = None;
        let asil = Id::new("alan-asil");
        if c.drag_started() {
            ui.data_mut(|d| d.insert_temp(asil, (a.kutu, a.punto)));
        }
        if c.dragged() || c.drag_started() {
            let (k, _) = ui.data(|d| d.get_temp::<([f32; 4], f32)>(asil)).unwrap_or((a.kutu, a.punto));
            let f = ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map_or(vec2(0.0, 0.0), |(a, b)| (b - a) / o);
            let mut y = [(k[0] + f.x).clamp(-k[2] * 0.5, b.en - k[2] * 0.5), (k[1] + f.y).clamp(-k[3] * 0.5, b.boy - k[3] * 0.5), k[2], k[3]];
            // Ortaya yaklaşınca kendiliğinden oturur.
            let z = Stroke::new(1.0_f32, ton::bakir());
            if (y[0] + k[2] / 2.0 - b.en / 2.0).abs() < 1.8 {
                y[0] = (b.en - k[2]) / 2.0;
                p.vline(q.center().x, q.y_range(), z);
            }
            if (y[1] + k[3] / 2.0 - b.boy / 2.0).abs() < 1.8 {
                y[1] = (b.boy - k[3]) / 2.0;
                p.hline(q.x_range(), q.center().y, z);
            }
            yeni = Some((y, a.punto));
        }
        if c.hovered() || c.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        }
        let z = if sec { ton::bakir() } else { ton::bakir().gamma_multiply(if c.hovered() { 0.9 } else { 0.0 }) };
        if sec || c.hovered() {
            let s = Stroke::new(if sec { 1.8_f32 } else { 1.3 }, z);
            let e = e.expand(2.0);
            for (a, b) in [(e.left_top(), e.right_top()), (e.right_top(), e.right_bottom()), (e.right_bottom(), e.left_bottom()), (e.left_bottom(), e.left_top())] {
                p.extend(egui::Shape::dashed_line(&[a, b], s, 6.0, 4.0));
            }
        }
        if sec {
            let tut = Rect::from_center_size(e.right_bottom() + vec2(2.0, 2.0), vec2(22.0, 22.0));
            let ct = ui.interact(tut, id.with("boy"), Sense::drag());
            ad_ver(&ct, iki("Boyunu değiştir", "Resize"));
            p.rect(tut.shrink(5.5), Rounding::same(2.0), Color32::WHITE, Stroke::new(1.8_f32, z));
            if ct.hovered() || ct.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
            }
            if ct.drag_started() {
                ui.data_mut(|d| d.insert_temp(asil, (a.kutu, a.punto)));
            }
            if ct.dragged() {
                let (k, pt) = ui.data(|d| d.get_temp::<([f32; 4], f32)>(asil)).unwrap_or((a.kutu, a.punto));
                let f = ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos())).map_or(vec2(0.0, 0.0), |(a, b)| (b - a) / o);
                yeni = Some(if a.resim.is_some() {
                    let s = ((k[2] + f.x) / k[2]).max((k[3] + f.y) / k[3]).clamp(4.0 / k[2].min(k[3]), 4.0f32.max(b.en / k[2]));
                    ([k[0], k[1], k[2] * s, k[3] * s], pt)
                } else {
                    // Kutu yükseldikçe yazı da büyür.
                    let y = (k[3] + f.y).clamp(3.0, b.boy);
                    ([k[0], k[1], (k[2] + f.x).clamp(8.0, b.en * 1.2), y], (pt * y / k[3]).clamp(4.0, 200.0))
                });
            }
        }
        if let Some((kutu, punto)) = yeni.filter(|y| y.0 != a.kutu) {
            self.degis("taşı", t);
            // Sürükleme ne kadar sürerse sürsün tek adımda geri alınır.
            self.son.1 = t + 3600.0;
            if let Some(y) = self.d.yaz().belge.as_mut().and_then(|b| b.alanlar.get_mut(i)) {
                y.kutu = kutu;
                y.punto = punto;
            }
        }
        if ui.input(|i| i.pointer.any_released()) && self.son.0 == "taşı" {
            self.son = ("", 0.0);
        }
    }
    fn ozellik(&mut self, ui: &mut Ui) {
        let t = ui.input(|i| i.time);
        let Some(s) = self.secili else { return };
        let Some(b) = self.d.belge.as_ref() else { return };
        let (asil, ana) = (b.alanlar[s].clone(), b.renk);
        let mut a = asil.clone();
        let (mut bitir, mut sil) = (false, false);
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(if a.resim.is_some() { iki("Resim", "Picture") } else { iki("Yazı", "Text") }).font(kalin(17.0)).color(ton::yazi()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                bitir = tema::dugme(ui, ikon::BITIR, iki("Tamam", "Done"), Tur::Yan, 30.0, 0.0).clicked();
                sil = tema::ikon_dugme(ui, ikon::SIL, iki("Bunu sil", "Delete this"), Tur::Sade, 30.0, false).clicked();
            });
        });
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let en = ui.available_width() - 4.0;
            ui.set_width(en);
            if a.resim.is_some() {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(iki("Taşımak için tut, köşesinden büyüt. Arkası saydam PNG logolar en güzel sonucu verir.", "Drag to move it, use the corner to resize. PNG logos with a clear background look best.")).font(yazi(13.5)).color(ton::sonuk()));
                return;
            }
            ui.add_space(4.0);
            egui::Frame::none().fill(ton::kart2()).rounding(8.0).stroke(Stroke::new(1.0_f32, ton::kenar())).inner_margin(8.0).show(ui, |ui| {
                let c = ui.add(egui::TextEdit::multiline(&mut a.metin).id(Id::new(("yazi-kutu", s))).frame(false).font(yazi(15.0)).desired_width(en - 16.0).desired_rows(3).char_limit(600));
                if std::mem::take(&mut self.odak) {
                    c.request_focus();
                    let mut d = egui::TextEdit::load_state(ui.ctx(), c.id).unwrap_or_default();
                    d.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(a.metin.chars().count()))));
                    d.store(ui.ctx(), c.id);
                }
            });
            if !self.d.liste.sutun.is_empty() {
                etiket(ui, iki("Listeden ekle", "Insert from the list"));
                ui.horizontal_wrapped(|ui| {
                    for s in self.d.liste.sutun.iter().take(24) {
                        let kisa: String = if s.chars().count() > 22 { s.chars().take(21).chain(['…']).collect() } else { s.clone() };
                        if kabuk::cip(ui, &kisa, a.metin.contains(&format!("{{{s}}}")), 28.0).clicked() {
                            if !a.metin.is_empty() && !a.metin.ends_with([' ', '\n']) {
                                a.metin.push(' ');
                            }
                            a.metin.push_str(&format!("{{{s}}}"));
                        }
                    }
                });
            }
            etiket(ui, iki("Yazı tipi", "Font"));
            let ad = |i: usize| iki(cizim::FONT[i].0 .0, cizim::FONT[i].0 .1);
            let c = tema::dugme(ui, "", ad(a.font as usize % 8), Tur::Yan, 32.0, en);
            ui.painter().text(c.rect.right_center() - vec2(14.0, 0.0), Align2::CENTER_CENTER, "\u{E70D}", tema::simge_yazi(9.5), ton::sonuk());
            let id = Id::new("font-menu");
            if c.clicked() {
                ui.memory_mut(|m| m.toggle_popup(id));
            }
            egui::popup_below_widget(ui, id, &c, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_width(en - 14.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let boy = (ui.ctx().screen_rect().bottom() - c.rect.bottom() - 28.0).max(120.0);
                egui::ScrollArea::vertical().max_height(boy).show(ui, |ui| {
                    for i in 0..cizim::FONT.len() {
                        if tema::menu_satiri(ui, "", ad(i), a.font as usize == i).clicked() {
                            a.font = i as u8;
                        }
                    }
                });
            });
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                let (kv, iv) = cizim::bicimler(a.font);
                ui.spacing_mut().item_spacing.x = 3.0;
                if kv && tema::ikon_dugme(ui, "\u{E8DD}", iki("Kalın", "Bold"), Tur::Yan, 32.0, a.kalin).clicked() {
                    a.kalin = !a.kalin;
                }
                if iv && tema::ikon_dugme(ui, "\u{E8DB}", iki("Yatık", "Italic"), Tur::Yan, 32.0, a.italik).clicked() {
                    a.italik = !a.italik;
                }
                ui.add_space(8.0);
                for (i, ad) in [iki("Sola yasla", "Align left"), iki("Ortala", "Centre"), iki("Sağa yasla", "Align right")].into_iter().enumerate() {
                    if tema::ikon_dugme(ui, SIMGE_K[i], ad, Tur::Yan, 32.0, a.hiza as usize == i).clicked() {
                        a.hiza = i as u8;
                    }
                }
            });
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                let (q, _) = ui.allocate_exact_size(vec2((en - 150.0).max(40.0), 32.0), Sense::hover());
                ui.painter().text(q.left_center(), Align2::LEFT_CENTER, iki("Boy", "Size"), yazi(14.5), ton::yazi());
                let mut p = a.punto.round() as u32;
                let adim = if p >= 40 { 4 } else if p >= 20 { 2 } else { 1 };
                if tema::sayac(ui, &mut p, 6, 200, adim, iki("Yazı boyu", "Text size"), |p| p.to_string()) {
                    let yeni = p as f32;
                    // Tek satırlık kutu yazıyla birlikte büyür, yoksa büyüyen yazı kutuya sığmaz.
                    let k = yeni / a.punto;
                    a.kutu = [a.kutu[0], a.kutu[1] - a.kutu[3] * (k - 1.0) / 2.0, a.kutu[2], a.kutu[3] * k];
                    a.punto = yeni;
                }
            });
            // Uzun isim kutuya sığmayınca ne olduğu söylenir.
            let l = &self.d.liste;
            let m = l.doldur(&a.metin, (!l.satir.is_empty()).then_some(self.satir));
            let (_, pt) = cizim::yerles(&m, &cizim::Bicim { font: a.font, punto: a.punto, kalin: a.kalin, italik: a.italik, hiza: 0, ara: a.ara, renk: 0 }, a.kutu);
            if pt < a.punto * 0.97 {
                let pt = pt.round();
                ui.label(egui::RichText::new(ikif!("Kutuya sığsın diye {pt} boyunda yazılıyor.", "Shown at size {pt} so it fits the box.")).font(yazi(12.5)).color(ton::acik()));
            }
            etiket(ui, iki("Renk", "Colour"));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if nokta(ui, iki("Tasarımın rengi", "Design colour"), ana, a.ana) {
                    a.ana = true;
                }
                for (ad, r) in [(iki("Siyah", "Black"), 0x1D2530), (iki("Gri", "Grey"), 0x68717C), (iki("Beyaz", "White"), 0xFFFFFF), (iki("Altın", "Gold"), 0xB88F38), (iki("Kırmızı", "Red"), 0xB3352B), (iki("Mavi", "Blue"), 0x23407A)] {
                    if nokta(ui, ad, r, !a.ana && a.renk == r) {
                        (a.ana, a.renk) = (false, r);
                    }
                }
            });
            if let Some(r) = ton::tek_renk(ui, iki("Özel", "Custom"), if a.ana { ana } else { a.renk }) {
                (a.ana, a.renk) = (false, r);
            }
        });
        if a != asil {
            self.degis("özellik", t);
            if let Some(y) = self.d.yaz().belge.as_mut().and_then(|b| b.alanlar.get_mut(s)) {
                *y = a;
            }
        }
        if sil {
            self.alan_sil(s, t);
        } else if bitir {
            self.secili = None;
        }
    }
    fn isimler(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let n = self.d.liste.satir.len();
        let p = ui.painter().clone();
        if n == 0 {
            let o = pos2(r.center().x, r.center().y - 110.0);
            for i in 0..4 {
                let q = Rect::from_center_size(o + vec2(0.0, i as f32 * 24.0 - 30.0), vec2(150.0, 17.0));
                p.rect_filled(q, 4.0, ton::kart2());
                p.circle_filled(q.left_center() + vec2(12.0, 0.0), 4.0, if i == 1 { ton::bakir() } else { ton::kenar() });
                p.rect_filled(Rect::from_min_size(q.left_center() + vec2(24.0, -2.0), vec2([80.0, 104.0, 66.0, 92.0][i], 4.0)), 2.0, ton::kenar());
            }
            p.text(o + vec2(0.0, 68.0), Align2::CENTER_TOP, iki("İsimler nerede?", "Where are the names?"), kalin(18.0), ton::yazi());
            let b = Rect::from_min_size(pos2(r.left() + 8.0, o.y + 106.0), vec2(r.width() - 16.0, 100.0));
            ui.allocate_new_ui(UiBuilder::new().max_rect(b), |ui| {
                if tema::dugme(ui, "\u{E8E5}", if self.oku.is_some() { iki("Okunuyor", "Reading") } else { iki("Excel listesi seç", "Choose an Excel list") }, Tur::Ana, 42.0, b.width()).clicked() {
                    self.dosya_sec(k, Nicin::Liste);
                }
                ui.add_space(4.0);
                if tema::dugme(ui, "\u{E70F}", iki("Yaz ya da yapıştır", "Type or paste"), Tur::Yan, 38.0, b.width()).clicked() {
                    self.metin = Some(String::new());
                }
            });
            p.text(pos2(r.center().x, r.bottom()), Align2::CENTER_BOTTOM, iki("Listen bilgisayarından çıkmaz.", "Your list never leaves this PC."), yazi(12.5), ton::sonuk());
            return;
        }
        // Listede hep isim görünür; dosya adı başka sütundan gelebilir.
        let (isim, ads) = (self.d.liste.ad_sutunu(), self.ad_sutunu());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(egui::RichText::new(iki("İsimler", "Names")).font(kalin(17.0)).color(ton::yazi()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if tema::ikon_dugme(ui, "\u{E8E5}", iki("Başka liste seç", "Choose another list"), Tur::Sade, 32.0, false).clicked() {
                    self.dosya_sec(k, Nicin::Liste);
                }
                if tema::ikon_dugme(ui, "\u{E70F}", iki("Listeyi düzenle", "Edit the list"), Tur::Sade, 32.0, false).clicked() {
                    self.metin = Some(self.d.liste.metne());
                }
            });
        });
        ui.add_space(4.0);
        const ALT: f32 = 146.0;
        let g = Rect::from_min_max(pos2(r.left() - 6.0, ui.cursor().top()), pos2(r.right() + 6.0, r.bottom() - ALT));
        let mut cikar = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(g), |ui| {
            const H: f32 = 32.0;
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut s = egui::ScrollArea::vertical().auto_shrink([false, false]);
            if std::mem::take(&mut self.kaydir) {
                let y = self.satir as f32 * H;
                let ofs = ui.data(|d| d.get_temp::<f32>(Id::new("isim-kay"))).unwrap_or(0.0);
                if y < ofs || y + H > ofs + g.height() {
                    s = s.vertical_scroll_offset((y - g.height() / 2.0).max(0.0));
                }
            }
            let c = s.show_rows(ui, H, n, |ui, l| {
                for i in l {
                    let (q, c) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::click());
                    let ad = self.d.liste.satir[i].get(isim).map_or("", String::as_str);
                    ad_ver(&c, ikif!("Kişi {}: {ad}", "Person {}: {ad}", i + 1));
                    let sec = i == self.satir;
                    let uz = ui.rect_contains_pointer(q);
                    if sec || uz {
                        ui.painter().rect_filled(q.shrink2(vec2(0.0, 1.0)), 7.0, if sec { ton::koyu() } else { ton::kart2() });
                    }
                    let (y, no) = if sec { (ton::ustunde(ton::koyu()), ton::ustunde(ton::koyu()).gamma_multiply(0.7)) } else { (ton::yazi(), ton::sonuk()) };
                    ui.painter().text(q.left_center() + vec2(32.0, 0.0), Align2::RIGHT_CENTER, i + 1, yazi(11.5), no);
                    let bosmu = ad.is_empty();
                    let m = kisalt(ui.painter(), if bosmu { iki("(isim boş)", "(no name)") } else { ad }, yazi(14.5), if bosmu { no } else { y }, q.width() - 42.0 - if uz { 28.0 } else { 6.0 });
                    ui.painter().galley(pos2(q.left() + 42.0, q.center().y - m.size().y / 2.0), m, y);
                    if uz {
                        let x = Rect::from_center_size(q.right_center() - vec2(16.0, 0.0), vec2(24.0, 24.0));
                        let cx = ui.interact(x, c.id.with("x"), Sense::click());
                        ad_ver(&cx, iki("Listeden çıkar", "Remove from list"));
                        ui.painter().text(x.center(), Align2::CENTER_CENTER, ikon::KAPAT, tema::simge_yazi(9.5), if cx.hovered() { ton::bakir() } else { y });
                        if cx.on_hover_text(iki("Listeden çıkar", "Remove from list")).clicked() {
                            cikar = Some(i);
                        }
                    }
                    if c.clicked() {
                        self.satir = i;
                    }
                }
            });
            ui.data_mut(|d| d.insert_temp(Id::new("isim-kay"), c.state.offset.y));
        });
        if let Some(i) = cikar {
            self.d.yaz().liste.satir.remove(i);
            if self.satir > i || self.satir >= n - 1 {
                self.satir = self.satir.saturating_sub(1);
            }
            self.surum += 1;
        }
        let b = Rect::from_min_max(pos2(r.left(), r.bottom() - ALT + 10.0), r.max);
        p.hline(r.x_range(), b.top() - 4.0, Stroke::new(1.0_f32, ton::kenar()));
        let mut u = ui.new_child(UiBuilder::new().max_rect(b.with_min_y(b.top() + 4.0)).layout(Layout::top_down(Align::Min)));
        let ui = &mut u;
        ui.spacing_mut().item_spacing = vec2(5.0, 6.0);
        ui.horizontal(|ui| {
            for (i, ad) in [iki("Ayrı PDF", "PDFs"), iki("Tek PDF", "One PDF"), iki("Resim", "Pictures")].into_iter().enumerate() {
                if kabuk::cip(ui, ad, self.d.cikti as usize == i, 30.0).clicked() {
                    self.d.yaz().cikti = i as u8;
                }
            }
        });
        let ad = self.d.liste.sutun.get(ads).cloned().unwrap_or_default();
        if self.d.cikti == 1 {
            let (q, _) = ui.allocate_exact_size(vec2(b.width(), 32.0), Sense::hover());
            ui.painter().text(q.left_center(), Align2::LEFT_CENTER, iki("Baskı için: her kişi bir sayfa", "For printing: one page each"), yazi(13.5), ton::sonuk());
        } else {
            let (q, c) = ui.allocate_exact_size(vec2(b.width(), 32.0), Sense::click());
            let tek = self.d.liste.sutun.len() < 2;
            if c.hovered() && !tek {
                ui.painter().rect_filled(q.expand2(vec2(6.0, 0.0)), 7.0, ton::kart2());
            }
            ad_ver(&c, iki("Dosya adı", "File name"));
            let g = ui.painter().text(q.left_center(), Align2::LEFT_CENTER, iki("Dosya adı:", "File name:"), yazi(13.5), ton::sonuk());
            let m = kisalt(ui.painter(), &ad, kalin(13.5), ton::yazi(), q.right() - g.right() - 24.0);
            if !tek {
                ui.painter().text(pos2(g.right() + m.size().x + 17.0, q.center().y + 1.0), Align2::CENTER_CENTER, "\u{E70D}", tema::simge_yazi(9.0), ton::sonuk());
            }
            ui.painter().galley(pos2(g.right() + 6.0, q.center().y - m.size().y / 2.0), m, ton::yazi());
            let id = Id::new("ad-menu");
            if c.clicked() && !tek {
                ui.memory_mut(|m| m.toggle_popup(id));
            }
            egui::popup::popup_above_or_below_widget(ui, id, &saga(ui, &c, 220.0), egui::AboveOrBelow::Above, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_width(220.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for (i, s) in self.d.liste.sutun.clone().into_iter().enumerate() {
                        if tema::menu_satiri(ui, "", &s, i == ads).clicked() {
                            self.d.yaz().ad_sutun = Some(s);
                        }
                    }
                });
            });
        }
        let m = match (self.d.cikti, n) {
            (1, _) => iki("PDF yap", "Make the PDF").to_string(),
            (2, 1) => iki("1 resim yap", "Make 1 picture").into(),
            (2, _) => ikif!("{n} resim yap", "Make {n} pictures"),
            (_, 1) => iki("1 PDF yap", "Make 1 PDF").into(),
            _ => ikif!("{n} PDF yap", "Make {n} PDFs"),
        };
        ui.add_space(4.0);
        if tema::dugme(ui, "", &m, Tur::Ana, 48.0, b.width()).clicked() {
            self.uret(k);
        }
    }
}
