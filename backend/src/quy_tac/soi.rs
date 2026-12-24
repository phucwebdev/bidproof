//! Soi một giấy tờ vừa nộp: thử từng tình huống rồi nêu nghi vấn. Không đọc ghi gì ngoài.
//!
//! Bốn mức: đỏ là đang trượt, vàng là đạt nhưng đổi là hỏng, xám là chưa rõ, còn lại là đạt.
//! Quy tắc chỉ dò chữ thì ra mức xám, để người quyết; chỉ số liệu tính được mới ra đỏ.
use std::collections::HashSet;
use std::sync::LazyLock;

use chrono::{Duration, NaiveDate};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::dinh_dang::{dong, gon, khoa_ten, ngay};
use crate::mo_hinh::{GoiThau, KetLuan, NhanSu, ThuBaoLanh, YeuCau};
use crate::quy_tac::bao_lanh::{han_toi_thieu, ra_bao_lanh};
use crate::quy_tac::doc_so_lieu::{SoLieu, cac_ngay, doan_quanh};
use crate::quy_tac::nhan_su::xep_nhan_su;

/// Số ngày dời đóng thầu đem thử.
const DOI_NGAY: [i64; 3] = [7, 14, 30];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Muc {
    Do,
    Vang,
    Xam,
    Dat,
}

impl Muc {
    pub fn ma(self) -> &'static str {
        match self {
            Self::Do => "do",
            Self::Vang => "vang",
            Self::Xam => "xam",
            Self::Dat => "dat",
        }
    }
}

impl From<KetLuan> for Muc {
    fn from(k: KetLuan) -> Self {
        match k {
            KetLuan::Dat => Self::Dat,
            KetLuan::Thieu => Self::Do,
            KetLuan::CanNguoiXem | KetLuan::ChuaKiemDuoc => Self::Xam,
        }
    }
}

/// Vì sao thử một thay đổi. Mục đối chiếu thẳng với hồ sơ mời thầu thì không cần.
pub const DA_XAY_RA: &str = "da_xay_ra";
pub const THU_CHO_CHAC: &str = "thu_cho_chac";

/// Vàng thử cho chắc chỉ để biết; vàng khác và xám phải có người trả lời. Đỏ thì trả lời không đủ.
pub fn can_tra_loi(muc: &str, can_cu: Option<&str>) -> bool {
    muc == "xam" || (muc == "vang" && can_cu != Some(THU_CHO_CHAC))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NghiVan {
    pub ma: String,
    pub muc: Muc,
    pub can_cu: Option<&'static str>,
    pub tieu_de: String,
    pub noi_dung: String,
    pub trang: Option<i32>,
    pub doan: String,
}

impl NghiVan {
    pub fn moi(ma: &str, muc: Muc, tieu_de: &str, noi_dung: impl Into<String>) -> Self {
        Self {
            ma: ma.into(),
            muc,
            can_cu: None,
            tieu_de: tieu_de.into(),
            noi_dung: noi_dung.into(),
            trang: None,
            doan: String::new(),
        }
    }

    fn can_cu(mut self, c: &'static str) -> Self {
        self.can_cu = Some(c);
        self
    }

    fn tai(mut self, trang: Option<i32>, doan: String) -> Self {
        self.trang = trang;
        self.doan = doan;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaiGiay {
    BaoLanh,
    CoHan,
    NhanSu,
    /// Văn bản công ty tự viết: kế hoạch, thuyết minh, phương án.
    KeHoach,
    Khac,
}

pub fn loai_giay(yc: &YeuCau) -> LoaiGiay {
    match yc.loai.as_str() {
        "bao_lanh" => LoaiGiay::BaoLanh,
        "han" => LoaiGiay::CoHan,
        "nhan_su" => LoaiGiay::NhanSu,
        _ => {
            let ten = khoa_ten(&yc.giay_to);
            let tu_viet = [
                "kế hoạch",
                "thuyết minh",
                "phương án",
                "biện pháp",
                "đề xuất kỹ thuật",
            ];
            if tu_viet.iter().any(|t| ten.contains(t)) {
                LoaiGiay::KeHoach
            } else {
                LoaiGiay::Khac
            }
        }
    }
}

/// Loại này có số máy đọc từ tệp, người nộp phải kiểm lại trước khi xin duyệt.
pub fn co_so_lieu(loai: LoaiGiay) -> bool {
    matches!(loai, LoaiGiay::BaoLanh | LoaiGiay::CoHan)
}

pub struct GiayNop<'a> {
    pub yc: &'a YeuCau,
    /// Gói sau khi áp văn bản sửa đổi.
    pub goi: &'a GoiThau,
    pub nhan_su: &'a [NhanSu],
    pub so_lieu: &'a SoLieu,
    /// Chữ từng trang. DOCX chỉ có một phần tử.
    pub trang: &'a [String],
    pub co_so_trang: bool,
}

impl GiayNop<'_> {
    fn so_trang(&self, i: usize) -> Option<i32> {
        self.co_so_trang.then_some(i as i32 + 1)
    }

    fn co_chu(&self) -> bool {
        self.trang.iter().any(|t| !t.is_empty())
    }

    fn nguon(&self, ten: &str) -> (Option<i32>, String) {
        self.so_lieu
            .nguon
            .get(ten)
            .map_or((None, String::new()), |n| (n.trang, n.doan.clone()))
    }
}

fn tu(s: &str) -> Vec<String> {
    khoa_ten(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(String::from)
        .collect()
}

/// Tỷ lệ từ của `cum` có trong `trong`.
fn ty_le(cum: &[String], trong: &HashSet<String>) -> f64 {
    if cum.is_empty() {
        return 1.0;
    }
    cum.iter().filter(|t| trong.contains(*t)).count() as f64 / cum.len() as f64
}

pub fn soi(g: &GiayNop) -> Vec<NghiVan> {
    let mut kq = Vec::new();
    trang_quet(g, &mut kq);
    match loai_giay(g.yc) {
        LoaiGiay::BaoLanh => bao_lanh(g, &mut kq),
        LoaiGiay::CoHan => co_han(g, &mut kq),
        LoaiGiay::NhanSu => nhan_su(g, &mut kq),
        LoaiGiay::KeHoach => ke_hoach(g, &mut kq),
        LoaiGiay::Khac => dung_giay(g, &mut kq),
    }
    kq
}

fn trang_quet(g: &GiayNop, kq: &mut Vec<NghiVan>) {
    let trong: Vec<String> = g
        .trang
        .iter()
        .enumerate()
        .filter(|(_, t)| t.is_empty())
        .map(|(i, _)| (i + 1).to_string())
        .collect();
    if trong.is_empty() && !g.trang.is_empty() {
        return;
    }
    let chu = if g.co_chu() {
        // Tệp dài thì chỉ nêu vài trang đầu.
        let them = if trong.len() > 10 {
            format!(" và {} trang khác", trong.len() - 10)
        } else {
            String::new()
        };
        format!(
            "Trang {}{them} không có chữ, có thể là bản quét. Máy chưa đọc được, cần người xem",
            trong[..trong.len().min(10)].join(", ")
        )
    } else {
        "Cả tệp không có chữ, có thể là bản quét. Máy chưa đọc được, cần người xem".into()
    };
    kq.push(NghiVan::moi("ban_quet", Muc::Xam, "Bản quét", chu));
}

/// Nộp nhầm tệp: tên giấy tờ gần như không xuất hiện trong chữ.
fn dung_giay(g: &GiayNop, kq: &mut Vec<NghiVan>) {
    if !g.co_chu() {
        return;
    }
    let ten = &g.yc.giay_to;
    let co: HashSet<String> = g.trang.iter().flat_map(|t| tu(t)).collect();
    kq.push(if ty_le(&tu(ten), &co) >= 0.6 {
        NghiVan::moi(
            "dung_giay",
            Muc::Dat,
            "Đúng giấy tờ",
            format!("Tệp có nhắc “{ten}”"),
        )
    } else {
        NghiVan::moi(
            "dung_giay",
            Muc::Xam,
            "Đúng giấy tờ",
            format!("Không thấy chữ “{ten}” trong tệp, có thể nộp nhầm"),
        )
    });
}

/// Thử dời ngày đóng thầu. `thieu` trả về lý do hỏng khi dời đến ngày đó.
fn doi_dong_thau(goi: &GoiThau, thieu: impl Fn(NaiveDate) -> Option<String>) -> NghiVan {
    let hong = DOI_NGAY
        .iter()
        .find_map(|&n| thieu(goi.ngay_dong_thau + Duration::days(n)).map(|ly_do| (n, ly_do)));
    match hong {
        Some((n, ly_do)) => NghiVan::moi(
            "doi_dong_thau",
            Muc::Vang,
            "Dời ngày đóng thầu",
            format!("Dời thêm {n} ngày thì {ly_do}"),
        ),
        None => NghiVan::moi(
            "doi_dong_thau",
            Muc::Dat,
            "Dời ngày đóng thầu",
            format!("Dời đến {} ngày vẫn đủ", DOI_NGAY[DOI_NGAY.len() - 1]),
        ),
    }
    .can_cu(DA_XAY_RA)
}

/// Mục của `ra_bao_lanh` -> mã tình huống và trường số liệu, đúng thứ tự.
const MUC_BAO_LANH: [(&str, &str); 8] = [
    ("thu_huong", "ben_thu_huong"),
    ("so_tien", "so_tien"),
    ("hieu_luc", "ngay_hieu_luc"),
    ("het_han", "ngay_het_han"),
    ("so_tien_chu", "so_tien_chu"),
    ("ngay_ky", "ngay_ky"),
    ("cam_ket", ""),
    ("nguoi_ky", ""),
];

fn bao_lanh(g: &GiayNop, kq: &mut Vec<NghiVan>) {
    let trong = ThuBaoLanh::default();
    let thu = g.so_lieu.bao_lanh.as_ref().unwrap_or(&trong);
    let muc = ra_bao_lanh(thu, g.goi);
    debug_assert_eq!(muc.len(), MUC_BAO_LANH.len());
    let dat = |i: usize| muc[i].ket_luan == KetLuan::Dat;
    let (tien_dat, han_dat) = (dat(1), dat(3));
    for (k, (ma, truong)) in muc.iter().zip(MUC_BAO_LANH) {
        let (trang, doan) = g.nguon(truong);
        kq.push(NghiVan::moi(ma, k.ket_luan.into(), &k.muc, &k.ly_do).tai(trang, doan));
    }
    if let Some(het) = thu.ngay_het_han.filter(|_| han_dat) {
        let (trang, doan) = g.nguon("ngay_het_han");
        let du = (het - han_toi_thieu(g.goi)).num_days();
        kq.push(
            doi_dong_thau(g.goi, |moi| {
                let goi = GoiThau {
                    ngay_dong_thau: moi,
                    ..g.goi.clone()
                };
                let can = han_toi_thieu(&goi);
                (het < can).then(|| {
                    format!(
                        "thư thiếu {} ngày. Hiện chỉ dư {du} ngày",
                        (can - het).num_days()
                    )
                })
            })
            .tai(trang, doan),
        );
    }
    if let Some(so) = thu.so_tien.filter(|_| tien_dat) {
        let gap = if thu.nop_gap_ba == Some(true) { 3 } else { 1 };
        let can = g.goi.bao_lanh_so_tien.saturating_mul(gap);
        let tang = can.saturating_add(can / 5);
        let (muc, chu) = if so >= tang {
            (Muc::Dat, "Tăng 20% vẫn đủ".to_string())
        } else {
            (
                Muc::Vang,
                format!("Mức yêu cầu tăng 20% thì thiếu {}", dong(tang - so)),
            )
        };
        let (trang, doan) = g.nguon("so_tien");
        kq.push(
            NghiVan::moi("tang_so_tien", muc, "Tăng số tiền bảo lãnh", chu)
                .can_cu(THU_CHO_CHAC)
                .tai(trang, doan),
        );
    }
}

fn co_han(g: &GiayNop, kq: &mut Vec<NghiVan>) {
    dung_giay(g, kq);
    let dong_thau = g.goi.ngay_dong_thau;
    if g.so_lieu.khong_thoi_han {
        let (trang, doan) = g.nguon("khong_thoi_han");
        kq.push(NghiVan::moi("con_han", Muc::Dat, "Còn hạn", "Không thời hạn").tai(trang, doan));
        return;
    }
    let (trang, doan) = g.nguon("het_han");
    let Some(het) = g.so_lieu.het_han else {
        kq.push(NghiVan::moi(
            "con_han",
            Muc::Xam,
            "Còn hạn",
            "Không đọc được ngày hết hạn",
        ));
        return;
    };
    let con = het >= dong_thau;
    kq.push(
        NghiVan::moi(
            "con_han",
            if con { Muc::Dat } else { Muc::Do },
            "Còn hạn",
            format!("Hết hạn {}, đóng thầu {}", ngay(het), ngay(dong_thau)),
        )
        .tai(trang, doan.clone()),
    );
    if con {
        let du = (het - dong_thau).num_days();
        kq.push(
            doi_dong_thau(g.goi, |moi| {
                (het < moi).then(|| {
                    format!(
                        "hết hạn trước đóng thầu {} ngày. Hiện chỉ dư {du} ngày",
                        (moi - het).num_days()
                    )
                })
            })
            .tai(trang, doan),
        );
    }
}

fn nhan_su(g: &GiayNop, kq: &mut Vec<NghiVan>) {
    let can = &g.goi.nhan_su_can;
    if can.is_empty() {
        kq.push(NghiVan::moi(
            "du_nguoi",
            Muc::Xam,
            "Đủ người theo vai trò",
            "Chưa nhập số người cần theo vai trò",
        ));
        return;
    }
    let thieu = |dong_thau| {
        let x = xep_nhan_su(g.nhan_su, can, dong_thau);
        let ds: Vec<String> = x
            .dong
            .iter()
            .filter(|d| d.thieu() > 0)
            .map(|d| format!("{} {}", d.thieu(), d.vai_tro))
            .collect();
        (x, ds.join(", "))
    };
    let (xep, ds) = thieu(g.goi.ngay_dong_thau);
    let chu = match xep.ket_luan {
        KetLuan::Dat => "Đủ người cho mọi vai trò".to_string(),
        KetLuan::Thieu => format!("Còn thiếu {ds}"),
        _ => format!("Còn thiếu {ds}. Có người chưa đủ số định danh hoặc hạn chứng chỉ để tính"),
    };
    kq.push(NghiVan::moi(
        "du_nguoi",
        xep.ket_luan.into(),
        "Đủ người theo vai trò",
        chu,
    ));
    if xep.ket_luan == KetLuan::Dat {
        kq.push(doi_dong_thau(g.goi, |moi| {
            let (x, ds) = thieu(moi);
            (x.ket_luan != KetLuan::Dat).then(|| format!("có chứng chỉ hết hạn, thiếu {ds}"))
        }));
    }
    if g.co_chu() {
        let chu = khoa_ten(&g.trang.join(" "));
        let vang: Vec<&str> = xep
            .nguoi
            .iter()
            .filter(|n| n.xep_vao.is_some() && !chu.contains(&khoa_ten(&n.nguoi.ho_ten)))
            .map(|n| n.nguoi.ho_ten.as_str())
            .collect();
        kq.push(if vang.is_empty() {
            NghiVan::moi(
                "du_ten",
                Muc::Dat,
                "Tên trong tệp",
                "Mọi người được xếp đều có tên trong tệp",
            )
        } else {
            NghiVan::moi(
                "du_ten",
                Muc::Xam,
                "Tên trong tệp",
                format!("Không thấy trong tệp: {}", vang.join(", ")),
            )
        });
    }
}

static CHUC_DANH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:^|[^\p{L}])(?:[Ôô]ng|[Bb]à|[Kk]ỹ sư|KS\.)\s*:?\s*((?:\p{Lu}\p{Ll}*\s+){1,4}\p{Lu}\p{Ll}*)",
    )
    .expect("regex hợp lệ")
});

/// Các phần mà nội dung yêu cầu nêu, tách ở “và”, dấu phẩy, dấu chấm phẩy.
fn cac_phan(yc: &YeuCau) -> Vec<String> {
    let nd = yc.noi_dung.replace(" và ", ",");
    nd.split([',', ';'])
        .map(gon)
        .filter(|p| tu(p).len() >= 2)
        .collect()
}

fn ke_hoach(g: &GiayNop, kq: &mut Vec<NghiVan>) {
    if !g.co_chu() {
        return;
    }
    let tu_trang: Vec<HashSet<String>> = g
        .trang
        .iter()
        .map(|t| tu(t).into_iter().collect())
        .collect();
    for (n, phan) in cac_phan(g.yc).iter().enumerate() {
        let cum = tu(phan);
        // Các từ phải nằm cùng một trang, không gom từ rải rác cả tệp.
        let cho = tu_trang.iter().position(|t| ty_le(&cum, t) >= 0.8);
        let ma = format!("phan_{}", n + 1);
        let tieu_de = "Phần hồ sơ yêu cầu";
        kq.push(match cho {
            Some(i) => NghiVan::moi(&ma, Muc::Dat, tieu_de, format!("Có nhắc “{phan}”"))
                .tai(g.so_trang(i), String::new()),
            None => NghiVan::moi(
                &ma,
                Muc::Xam,
                tieu_de,
                format!(
                    "Không thấy phần “{phan}” mà hồ sơ mời thầu yêu cầu ở trang {}",
                    g.yc.trang
                ),
            ),
        });
    }

    let ben = khoa_ten(&g.goi.ben_moi_thau);
    let cho = g.trang.iter().position(|t| khoa_ten(t).contains(&ben));
    kq.push(match cho {
        Some(i) => NghiVan::moi("ben_moi_thau", Muc::Dat, "Tên bên mời thầu", "Ghi đúng tên")
            .tai(g.so_trang(i), String::new()),
        None => NghiVan::moi(
            "ben_moi_thau",
            Muc::Xam,
            "Tên bên mời thầu",
            format!(
                "Không thấy tên “{}”, có thể chép từ hồ sơ của gói khác",
                g.goi.ben_moi_thau
            ),
        ),
    });

    let lech = g.trang.iter().enumerate().find_map(|(i, t)| {
        let t = t.replace('\n', " ");
        let (vt, d) = cac_ngay(&t).into_iter().find(|(vt, d)| {
            let truoc: String = t[..*vt].chars().rev().take(40).collect();
            let truoc: String = khoa_ten(&truoc.chars().rev().collect::<String>());
            truoc.contains("đóng thầu") && *d != g.goi.ngay_dong_thau
        })?;
        Some((g.so_trang(i), d, doan_quanh(&t, vt, vt)))
    });
    kq.push(match lech {
        Some((trang, d, doan)) => NghiVan::moi(
            "ngay_dong_thau",
            Muc::Xam,
            "Ngày đóng thầu",
            format!(
                "Tệp ghi {}, gói đóng thầu {}",
                ngay(d),
                ngay(g.goi.ngay_dong_thau)
            ),
        )
        .tai(trang, doan),
        None => NghiVan::moi(
            "ngay_dong_thau",
            Muc::Dat,
            "Ngày đóng thầu",
            "Không thấy ngày đóng thầu nào trái với gói",
        ),
    });

    if g.nhan_su.is_empty() {
        return;
    }
    let co: HashSet<String> = g.nhan_su.iter().map(|n| khoa_ten(&n.ho_ten)).collect();
    let mut la: Vec<(Option<i32>, String)> = Vec::new();
    for (i, t) in g.trang.iter().enumerate() {
        for c in CHUC_DANH.captures_iter(&t.replace('\n', " ")) {
            let ten = gon(&c[1]);
            if !co.contains(&khoa_ten(&ten)) && !la.iter().any(|(_, x)| *x == ten) {
                la.push((g.so_trang(i), ten));
            }
        }
    }
    let ten: Vec<&str> = la.iter().take(10).map(|(_, t)| t.as_str()).collect();
    kq.push(if la.is_empty() {
        NghiVan::moi(
            "ten_nguoi",
            Muc::Dat,
            "Tên người",
            "Không thấy tên nào ngoài danh sách nhân sự",
        )
    } else {
        NghiVan::moi(
            "ten_nguoi",
            Muc::Xam,
            "Tên người",
            format!("Không có trong danh sách nhân sự: {}", ten.join(", ")),
        )
        .tai(la[0].0, String::new())
    });
}

#[cfg(test)]
mod kiem_thu {
    use super::*;
    use crate::kho::nap_ho_so_mau;
    use crate::quy_tac::doc_so_lieu::{doc_bao_lanh, doc_han};

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn chay(ma: &str, trang: &[&str], sl: SoLieu) -> Vec<NghiVan> {
        let hs = nap_ho_so_mau();
        let trang: Vec<String> = trang.iter().map(|s| s.to_string()).collect();
        soi(&GiayNop {
            yc: hs.goi.yeu_cau.iter().find(|y| y.ma == ma).unwrap(),
            goi: &hs.goi,
            nhan_su: &hs.nhan_su,
            so_lieu: &sl,
            trang: &trang,
            co_so_trang: true,
        })
    }

    fn muc<'a>(kq: &'a [NghiVan], ma: &str) -> &'a NghiVan {
        kq.iter()
            .find(|n| n.ma == ma)
            .unwrap_or_else(|| panic!("thiếu {ma}: {kq:#?}"))
    }

    fn thu(het_han: &str) -> SoLieu {
        SoLieu {
            bao_lanh: Some(ThuBaoLanh {
                ngay_het_han: Some(d(het_han)),
                ..nap_ho_so_mau().bao_lanh
            }),
            ..SoLieu::default()
        }
    }

    /// Đóng thầu 19/01/2027, 120 ngày: cần đến 18/05/2027.
    #[test]
    fn bao_lanh_du_bon_ngay_thi_vang() {
        let kq = chay("YC-01", &["x"], thu("2027-05-22"));
        assert_eq!(muc(&kq, "het_han").muc, Muc::Dat);
        let v = muc(&kq, "doi_dong_thau");
        assert_eq!(v.muc, Muc::Vang);
        assert_eq!(
            v.noi_dung,
            "Dời thêm 7 ngày thì thư thiếu 3 ngày. Hiện chỉ dư 4 ngày"
        );
        assert!(can_tra_loi(v.muc.ma(), v.can_cu));

        let kq = chay("YC-01", &["x"], thu("2027-05-17"));
        assert_eq!(muc(&kq, "het_han").muc, Muc::Do);
        assert!(
            !kq.iter().any(|n| n.ma == "doi_dong_thau"),
            "đã đỏ thì khỏi thử dời"
        );

        let kq = chay("YC-01", &["x"], thu("2027-06-17"));
        assert_eq!(muc(&kq, "doi_dong_thau").muc, Muc::Dat);
        let v = muc(&kq, "tang_so_tien");
        assert!(
            !can_tra_loi(v.muc.ma(), v.can_cu),
            "thử cho chắc thì không bắt trả lời"
        );
    }

    #[test]
    fn chung_nhan() {
        let chu = "Chứng nhận quản lý chất lượng. Có giá trị đến ngày 22/01/2027";
        let kq = chay("YC-11", &[chu], doc_han(&[chu.into()], true));
        assert_eq!(muc(&kq, "dung_giay").muc, Muc::Dat);
        assert_eq!(muc(&kq, "con_han").muc, Muc::Dat);
        let v = muc(&kq, "doi_dong_thau");
        assert_eq!((v.muc, v.trang), (Muc::Vang, Some(1)));
        assert!(v.noi_dung.contains("chỉ dư 3 ngày"));

        let sai = "Hóa đơn tiền điện";
        let kq = chay("YC-11", &[sai], doc_han(&[sai.into()], true));
        assert_eq!(muc(&kq, "dung_giay").muc, Muc::Xam);
        assert_eq!(muc(&kq, "con_han").muc, Muc::Xam);
    }

    #[test]
    fn ban_quet_khong_bao_gio_ra_dat_het() {
        for ma in ["YC-01", "YC-03", "YC-08", "YC-11", "YC-12"] {
            let sl = doc_bao_lanh(&[String::new()], true);
            let kq = chay(
                ma,
                &[""],
                if ma == "YC-01" { sl } else { SoLieu::default() },
            );
            assert_eq!(muc(&kq, "ban_quet").muc, Muc::Xam, "{ma}");
        }
        assert!(
            !chay("YC-03", &["Bản cam kết tư cách"], SoLieu::default())
                .iter()
                .any(|n| n.ma == "ban_quet")
        );
    }

    #[test]
    fn nhan_su_doc_ten() {
        let hs = nap_ho_so_mau();
        let du: Vec<&str> = hs.nhan_su.iter().map(|n| n.ho_ten.as_str()).collect();
        let kq = chay("YC-08", &[&du.join("\n")], SoLieu::default());
        assert_eq!(muc(&kq, "du_ten").muc, Muc::Dat);
        let kq = chay("YC-08", &["Nguyễn Văn An"], SoLieu::default());
        let v = muc(&kq, "du_ten");
        assert_eq!(v.muc, Muc::Xam);
        assert!(!v.noi_dung.contains("Nguyễn Văn An"));
    }

    #[test]
    fn ke_hoach_chep_tu_goi_khac() {
        let tot = "Thuyết minh quy trình số hóa. Bên mời thầu: Trung tâm Lưu trữ Mẫu. \
                   Thời điểm đóng thầu: 19/01/2027. Phụ trách: ông Nguyễn Văn An";
        let kq = chay(
            "YC-12",
            &[tot, "Phương án bảo quản tài liệu"],
            SoLieu::default(),
        );
        assert!(kq.iter().all(|n| n.muc == Muc::Dat), "{kq:#?}");
        assert_eq!(muc(&kq, "phan_2").trang, Some(2));

        let xau = "Thuyết minh quy trình số hóa cho Sở Y tế. Ngày đóng thầu 05/02/2026. \
                   Quản lý: bà Trần Thị Không Có";
        let kq = chay("YC-12", &[xau], SoLieu::default());
        for ma in ["phan_2", "ben_moi_thau", "ngay_dong_thau", "ten_nguoi"] {
            assert_eq!(muc(&kq, ma).muc, Muc::Xam, "{ma}");
        }
        assert!(muc(&kq, "ngay_dong_thau").doan.contains("đóng thầu"));
        assert!(muc(&kq, "ten_nguoi").noi_dung.contains("Trần Thị Không Có"));
    }

    /// Một mã chỉ ra một dòng cho mỗi tệp, đúng ràng buộc của bảng nghi_van.
    #[test]
    fn ma_khong_trung() {
        for y in nap_ho_so_mau().goi.yeu_cau {
            let kq = chay(&y.ma, &["a", ""], thu("2027-05-22"));
            let ma: HashSet<&str> = kq.iter().map(|n| n.ma.as_str()).collect();
            assert_eq!(ma.len(), kq.len(), "{}", y.ma);
        }
    }
}
