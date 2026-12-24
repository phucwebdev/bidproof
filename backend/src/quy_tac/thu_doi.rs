//! Thử trước các thay đổi của hồ sơ mời thầu và soi cả gói: chỗ nào đang trượt, chỗ nào đổi là hỏng.
//!
//! Chỉ tính, không lưu. Không đoán khả năng xảy ra: mỗi tình huống nêu căn cứ, không nêu phần trăm.
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use indexmap::IndexMap;
use serde::Serialize;

use crate::dinh_dang::{dong, khoa_ten, ngay};
use crate::mo_hinh::{GoiThau, HoSo, KetLuan, SuaDoi, YeuCau, ap_dung_sua_doi};
use crate::quy_tac::bao_lanh::{han_toi_thieu, ra_bao_lanh};
use crate::quy_tac::doi_chieu::ket_luan_dong;
use crate::quy_tac::nghien_cuu::NghiVan;
use crate::quy_tac::nhan_su::{KetQuaXep, xep_nhan_su};

/// Các mức gia hạn đem thử, tính bằng ngày.
const GIA_HAN: [i64; 3] = [7, 14, 30];
/// Nhà thầu phải gửi đề nghị làm rõ trước ngày đóng thầu ít nhất ngần này ngày làm việc
/// (điểm c khoản 2 Điều 28 Nghị định 214/2025/NĐ-CP, đấu thầu trong nước).
const NGAY_LAM_VIEC_HOI: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CanCu {
    DaXayRa,
    ThuChoChac,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mau {
    /// Đang trượt.
    Do,
    /// Đang đạt, đổi là hỏng.
    Vang,
    /// Chưa rõ, cần người xem hoặc hỏi.
    Xam,
}

/// Một chỗ được kiểm. Thư bảo lãnh tách từng mục, các yêu cầu khác mỗi yêu cầu một chỗ.
#[derive(Debug, Clone, Serialize)]
pub struct ChoKiem {
    pub khoa: String,
    pub ma_yc: String,
    pub loai: String,
    pub ten: String,
    pub trang: i64,
    pub phong: String,
    pub nguoi: String,
    pub ket_luan: KetLuan,
    pub ly_do: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DongDoi {
    pub khoa: String,
    pub ma_yc: String,
    pub ten: String,
    pub phong: String,
    pub nguoi: String,
    pub truoc: KetLuan,
    pub ly_do_truoc: String,
    pub sau: KetLuan,
    pub ly_do_sau: String,
    /// Sai với tình huống này nhưng đúng khi chưa đổi, hoặc sai nặng thêm.
    pub xau_di: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct KichBan {
    pub ma: String,
    pub ten: String,
    pub can_cu: CanCu,
    pub sua_doi: SuaDoi,
    pub doi: Vec<DongDoi>,
}

/// Việc làm trước để khi đổi không hỏng.
#[derive(Debug, Clone, Serialize)]
pub struct ChuanBi {
    pub khoa: String,
    pub ten: String,
    pub phong: String,
    /// Mã các tình huống bớt chỗ hỏng nhờ riêng việc này.
    pub giup: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Diem {
    #[serde(flatten)]
    pub cho: ChoKiem,
    pub mau: Mau,
    /// Ngày đóng thầu lùi thêm được ngần này ngày mà chỗ này vẫn đạt.
    pub chiu_them: Option<i64>,
    /// Tên các tình huống làm chỗ này hỏng.
    pub hong_khi: Vec<String>,
    /// Phương án thay.
    pub phuong_an: Option<String>,
    pub hoi_ai: Option<String>,
    pub cau_hoi: Option<String>,
    /// Trang tìm hiểu có số liệu gốc, chỉ có ở điểm rút từ phần tìm hiểu.
    pub trang_tim_hieu: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KetQuaSoi {
    pub ngay_dong_thau: NaiveDate,
    /// Hạn cuối gửi đề nghị làm rõ, chưa trừ ngày nghỉ lễ.
    pub han_hoi: NaiveDate,
    pub diem: Vec<Diem>,
    pub kich_ban: Vec<KichBan>,
    pub chuan_bi: Vec<ChuanBi>,
    /// Số tình huống không làm hỏng thêm chỗ nào sau khi làm hết `chuan_bi`.
    pub yen_sau_chuan_bi: usize,
}

/// Điểm chưa rõ khi tìm hiểu gói thầu, đưa vào cùng bảng với các chỗ xám khác.
impl From<&NghiVan> for Diem {
    fn from(n: &NghiVan) -> Self {
        Diem {
            cho: ChoKiem {
                // Cùng khóa với trạng thái đã lưu của điểm cần xác minh.
                khoa: format!("{} {}", n.van_de, n.hoi_ai),
                ma_yc: String::new(),
                loai: "tim_hieu".into(),
                ten: n.van_de.clone(),
                trang: 0,
                phong: String::new(),
                nguoi: String::new(),
                ket_luan: KetLuan::ChuaKiemDuoc,
                ly_do: n.can_cu.clone(),
            },
            mau: Mau::Xam,
            chiu_them: None,
            hong_khi: Vec::new(),
            phuong_an: None,
            hoi_ai: Some(n.hoi_ai.clone()),
            cau_hoi: Some(n.cau_hoi.clone()),
            trang_tim_hieu: Some(n.trang.clone()),
        }
    }
}

fn xep(hs: &HoSo, goi: &GoiThau) -> KetQuaXep {
    xep_nhan_su(&hs.nhan_su, &goi.nhan_su_can, goi.ngay_dong_thau)
}

fn thieu_theo_vai_tro(x: &KetQuaXep) -> String {
    x.dong
        .iter()
        .filter(|d| d.thieu() > 0)
        .map(|d| format!("{} {}", d.thieu(), d.vai_tro.to_lowercase()))
        .collect::<Vec<_>>()
        .join(", ")
}

fn cho(yc: &YeuCau, khoa: String, ten: String, ket_luan: KetLuan, ly_do: String) -> ChoKiem {
    ChoKiem {
        khoa,
        ma_yc: yc.ma.clone(),
        loai: yc.loai.clone(),
        ten,
        trang: yc.trang,
        phong: yc.phong.clone(),
        nguoi: yc.nguoi.clone(),
        ket_luan,
        ly_do,
    }
}

pub fn cac_cho(hs: &HoSo, goi: &GoiThau) -> Vec<ChoKiem> {
    let mut ds = Vec::new();
    for yc in &goi.yeu_cau {
        if yc.loai == "bao_lanh" {
            ds.extend(ra_bao_lanh(&hs.bao_lanh, goi).into_iter().map(|k| {
                let khoa = format!("{}/{}", yc.ma, k.muc);
                let muc = k.muc.to_lowercase();
                cho(
                    yc,
                    khoa,
                    format!("Bảo lãnh: {}", muc.trim_end_matches(" bảo lãnh")),
                    k.ket_luan,
                    k.ly_do,
                )
            }));
            continue;
        }
        let k = ket_luan_dong(yc, goi, hs);
        let mut ly_do = k.ly_do;
        if yc.loai == "nhan_su" {
            let thieu = thieu_theo_vai_tro(&xep(hs, goi));
            if !thieu.is_empty() {
                ly_do = format!("Còn thiếu {thieu}");
            }
        }
        ds.push(cho(
            yc,
            yc.ma.clone(),
            yc.noi_dung.clone(),
            k.ket_luan,
            ly_do,
        ));
    }
    ds
}

/// Những chỗ đổi kết luận, hoặc vẫn sai nhưng lý do đã khác.
pub fn so_sanh(hs: &HoSo, goi: &GoiThau, sd: &SuaDoi) -> Vec<DongDoi> {
    let moi = ap_dung_sua_doi(goi, sd);
    cac_cho(hs, goi)
        .into_iter()
        .zip(cac_cho(hs, &moi))
        .filter(|(a, b)| {
            a.ket_luan != b.ket_luan || (b.ket_luan != KetLuan::Dat && a.ly_do != b.ly_do)
        })
        .map(|(a, b)| DongDoi {
            xau_di: b.ket_luan != KetLuan::Dat,
            khoa: a.khoa,
            ma_yc: a.ma_yc,
            ten: a.ten,
            phong: a.phong,
            nguoi: a.nguoi,
            truoc: a.ket_luan,
            ly_do_truoc: a.ly_do,
            sau: b.ket_luan,
            ly_do_sau: b.ly_do,
        })
        .collect()
}

fn ds_sua_doi(goi: &GoiThau) -> Vec<(String, String, CanCu, SuaDoi)> {
    let mut ds: Vec<_> = GIA_HAN
        .iter()
        .map(|&n| {
            (
                format!("gia_han_{n}"),
                format!("Lùi ngày đóng thầu {n} ngày"),
                CanCu::DaXayRa,
                SuaDoi {
                    ngay_dong_thau: Some(goi.ngay_dong_thau + Duration::days(n)),
                    ..SuaDoi::default()
                },
            )
        })
        .collect();
    if goi.bao_lanh_so_ngay > 0 {
        let n = goi.bao_lanh_so_ngay + 30;
        ds.push((
            "bao_lanh_ngay".into(),
            format!("Bảo lãnh tăng lên {n} ngày"),
            CanCu::ThuChoChac,
            SuaDoi {
                bao_lanh_so_ngay: Some(n),
                ..SuaDoi::default()
            },
        ));
    }
    if goi.bao_lanh_so_tien > 0 {
        let t = goi
            .bao_lanh_so_tien
            .saturating_add(goi.bao_lanh_so_tien / 5);
        ds.push((
            "bao_lanh_tien".into(),
            format!("Bảo lãnh tăng lên {}", dong(t)),
            CanCu::ThuChoChac,
            SuaDoi {
                bao_lanh_so_tien: Some(t),
                ..SuaDoi::default()
            },
        ));
    }
    if !goi.nhan_su_can.is_empty() {
        let can: IndexMap<String, i64> = goi
            .nhan_su_can
            .iter()
            .map(|(k, v)| (k.clone(), v + 1))
            .collect();
        ds.push((
            "nhan_su".into(),
            "Mỗi vai trò thêm một người".into(),
            CanCu::ThuChoChac,
            SuaDoi {
                nhan_su_can: Some(can),
                ..SuaDoi::default()
            },
        ));
    }
    ds
}

pub fn kich_ban(hs: &HoSo, goi: &GoiThau) -> Vec<KichBan> {
    let mut ds: Vec<KichBan> = ds_sua_doi(goi)
        .into_iter()
        .map(|(ma, ten, can_cu, sua_doi)| KichBan {
            doi: so_sanh(hs, goi, &sua_doi),
            ma,
            ten,
            can_cu,
            sua_doi,
        })
        .collect();
    // Nhiều chỗ hỏng lên trước; bằng nhau thì giữ thứ tự thử, tức gia hạn ngắn trước.
    ds.sort_by_key(|k| std::cmp::Reverse(hong(k)));
    ds
}

fn hong(k: &KichBan) -> usize {
    k.doi.iter().filter(|d| d.xau_di).count()
}

/// Ngày đóng thầu muộn nhất trong các tình huống gia hạn.
fn dong_muon_nhat(goi: &GoiThau) -> NaiveDate {
    goi.ngay_dong_thau + Duration::days(GIA_HAN[GIA_HAN.len() - 1])
}

/// Hạn thư đủ cho mọi tình huống về ngày.
fn han_thu_du(goi: &GoiThau) -> NaiveDate {
    ds_sua_doi(goi)
        .iter()
        .map(|(_, _, _, sd)| han_toi_thieu(&ap_dung_sua_doi(goi, sd)))
        .max()
        .unwrap_or_else(|| han_toi_thieu(goi))
}

/// Người đang được xếp mà chứng chỉ hết hạn trước ngày đóng thầu muộn nhất, và khi đó thiếu thêm người.
fn nguoi_sap_het_han(hs: &HoSo, goi: &GoiThau) -> Vec<(String, NaiveDate)> {
    let hien = xep(hs, goi);
    let muon = dong_muon_nhat(goi);
    hien.nguoi
        .iter()
        .filter(|n| n.xep_vao.is_some())
        .filter_map(|n| Some((n.nguoi.ho_ten.clone(), n.nguoi.chung_chi_het_han?)))
        .filter(|(_, het)| *het < muon)
        .filter(|(_, het)| {
            let sau = xep_nhan_su(&hs.nhan_su, &goi.nhan_su_can, *het + Duration::days(1));
            sau.tong_thieu() > hien.tong_thieu()
        })
        .collect()
}

type ViecLam = (ChuanBi, Box<dyn Fn(&mut HoSo)>);

fn ds_viec(hs: &HoSo, goi: &GoiThau) -> Vec<ViecLam> {
    let mut ds: Vec<ViecLam> = Vec::new();
    let mut them = |khoa: String, ten: String, phong: &str, lam: Box<dyn Fn(&mut HoSo)>| {
        ds.push((
            ChuanBi {
                khoa,
                ten,
                phong: phong.into(),
                giup: Vec::new(),
            },
            lam,
        ));
    };
    let muon = dong_muon_nhat(goi);
    for yc in &goi.yeu_cau {
        match yc.loai.as_str() {
            "bao_lanh" => {
                let du = han_thu_du(goi);
                if hs.bao_lanh.ngay_het_han.is_some_and(|h| h < du) {
                    them(
                        format!("{}/Hạn bảo lãnh", yc.ma),
                        format!("Xin ngân hàng kéo hạn thư đến {}", ngay(du)),
                        &yc.phong,
                        Box::new(move |h| h.bao_lanh.ngay_het_han = Some(du)),
                    );
                }
            }
            "han" => {
                let khoa = khoa_ten(&yc.giay_to);
                let het = hs
                    .giay_to
                    .iter()
                    .rev()
                    .find(|g| khoa_ten(&g.ten) == khoa)
                    .and_then(|g| g.het_han);
                if het.is_some_and(|h| h < muon) {
                    them(
                        yc.ma.clone(),
                        format!("Xin cấp lại {}, hạn từ {}", yc.giay_to, ngay(muon)),
                        &yc.phong,
                        Box::new(move |h| {
                            if let Some(g) = h
                                .giay_to
                                .iter_mut()
                                .rev()
                                .find(|g| khoa_ten(&g.ten) == khoa)
                            {
                                g.het_han = Some(muon);
                            }
                        }),
                    );
                }
            }
            "nhan_su" => {
                for (ten, _) in nguoi_sap_het_han(hs, goi) {
                    them(
                        format!("{}/{ten}", yc.ma),
                        format!("Gia hạn chứng chỉ của {ten}, hạn từ {}", ngay(muon)),
                        &yc.phong,
                        Box::new(move |h| {
                            for p in h.nhan_su.iter_mut().filter(|p| p.ho_ten == ten) {
                                p.chung_chi_het_han = Some(muon);
                            }
                        }),
                    );
                }
            }
            _ => {}
        }
    }
    ds
}

/// Lùi `n` ngày làm việc, bỏ thứ bảy và chủ nhật. Chưa trừ ngày nghỉ lễ.
fn lui_ngay_lam_viec(tu: NaiveDate, n: u32) -> NaiveDate {
    let (mut d, mut con) = (tu, n);
    while con > 0 {
        d -= Duration::days(1);
        if !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
            con -= 1;
        }
    }
    d
}

fn chiu_them(hs: &HoSo, goi: &GoiThau, c: &ChoKiem) -> Option<i64> {
    if c.ket_luan != KetLuan::Dat {
        return None;
    }
    let het = if c.khoa.ends_with("/Hạn bảo lãnh") {
        return Some((hs.bao_lanh.ngay_het_han? - han_toi_thieu(goi)).num_days());
    } else if c.loai == "han" {
        let yc = goi.yeu_cau.iter().find(|y| y.ma == c.ma_yc)?;
        let khoa = khoa_ten(&yc.giay_to);
        hs.giay_to
            .iter()
            .rev()
            .find(|g| khoa_ten(&g.ten) == khoa)?
            .het_han?
    } else {
        return None;
    };
    Some((het - goi.ngay_dong_thau).num_days())
}

/// Phương án cho chỗ đang trượt. Giấy do nơi khác cấp thì chỉ nhắc đi xin, không soạn thay.
fn cach_chua(goi: &GoiThau, c: &ChoKiem) -> Option<String> {
    let yc = goi.yeu_cau.iter().find(|y| y.ma == c.ma_yc)?;
    Some(match c.loai.as_str() {
        "bao_lanh" => "Xin ngân hàng phát hành lại thư cho đúng mục này".into(),
        "nhan_su" => "Bổ sung người có chứng chỉ còn hạn".into(),
        "han" => format!("Xin cấp lại {}", yc.giay_to),
        _ if yc.giay_to.is_empty() => return None,
        _ => format!("Bổ sung {}", yc.giay_to),
    })
}

pub fn soi(hs: &HoSo, goi: &GoiThau) -> KetQuaSoi {
    let kich_ban = kich_ban(hs, goi);
    let viec = ds_viec(hs, goi);

    let hong_khi = |khoa: &str| -> Vec<String> {
        kich_ban
            .iter()
            .filter(|k| k.doi.iter().any(|d| d.xau_di && d.khoa == khoa))
            .map(|k| k.ten.clone())
            .collect()
    };
    let viec_cho = |khoa: &str| {
        viec.iter()
            .find(|(c, _)| c.khoa == khoa)
            .map(|(c, _)| c.ten.clone())
    };

    let mut diem: Vec<Diem> = Vec::new();
    for c in cac_cho(hs, goi) {
        let hong_khi = hong_khi(&c.khoa);
        let mau = match c.ket_luan {
            KetLuan::Thieu => Mau::Do,
            KetLuan::Dat if hong_khi.is_empty() => continue,
            KetLuan::Dat => Mau::Vang,
            KetLuan::CanNguoiXem | KetLuan::ChuaKiemDuoc => Mau::Xam,
        };
        diem.push(Diem {
            mau,
            chiu_them: chiu_them(hs, goi, &c),
            phuong_an: match mau {
                Mau::Xam => None,
                _ => viec_cho(&c.khoa).or_else(|| match mau {
                    Mau::Do => cach_chua(goi, &c),
                    _ => None,
                }),
            },
            hong_khi,
            hoi_ai: None,
            cau_hoi: None,
            trang_tim_hieu: None,
            cho: c,
        });
    }
    if let Some(yc) = goi.yeu_cau.iter().find(|y| y.loai == "nhan_su") {
        for (ten, het) in nguoi_sap_het_han(hs, goi) {
            let khoa = format!("{}/{ten}", yc.ma);
            let hong_khi = kich_ban
                .iter()
                .filter(|k| k.sua_doi.ngay_dong_thau.is_some_and(|d| het < d))
                .map(|k| k.ten.clone())
                .collect();
            diem.push(Diem {
                phuong_an: viec_cho(&khoa),
                cho: cho(
                    yc,
                    khoa,
                    format!("Chứng chỉ của {ten}"),
                    KetLuan::Dat,
                    format!("Hết hạn {}", ngay(het)),
                ),
                mau: Mau::Vang,
                chiu_them: Some((het - goi.ngay_dong_thau).num_days()),
                hong_khi,
                hoi_ai: None,
                cau_hoi: None,
                trang_tim_hieu: None,
            });
        }
    }
    diem.sort_by_key(|d| (d.mau, d.chiu_them.unwrap_or(i64::MAX)));

    let mut het_viec = hs.clone();
    let mut chuan_bi = Vec::new();
    for (mut c, lam) in viec {
        lam(&mut het_viec);
        let mut rieng = hs.clone();
        lam(&mut rieng);
        c.giup = kich_ban
            .iter()
            .filter(|k| {
                let con = so_sanh(&rieng, goi, &k.sua_doi);
                con.iter().filter(|d| d.xau_di).count() < hong(k)
            })
            .map(|k| k.ma.clone())
            .collect();
        chuan_bi.push(c);
    }
    chuan_bi.sort_by_key(|c| std::cmp::Reverse(c.giup.len()));
    let yen_sau_chuan_bi = kich_ban
        .iter()
        .filter(|k| {
            so_sanh(&het_viec, goi, &k.sua_doi)
                .iter()
                .all(|d| !d.xau_di)
        })
        .count();

    KetQuaSoi {
        ngay_dong_thau: goi.ngay_dong_thau,
        han_hoi: lui_ngay_lam_viec(goi.ngay_dong_thau, NGAY_LAM_VIEC_HOI),
        diem,
        kich_ban,
        chuan_bi,
        yen_sau_chuan_bi,
    }
}
