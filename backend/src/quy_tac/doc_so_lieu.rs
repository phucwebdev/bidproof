//! Đọc ngày, số tiền và tên từ chữ của giấy tờ bằng mẫu câu. Không chắc thì để trống cho người nhập,
//! không đoán. Mỗi số kèm trang và đoạn gốc để người nộp kiểm lại.
use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate};
use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::dinh_dang::gon;
use crate::mo_hinh::ThuBaoLanh;

/// Chỗ đọc được một số liệu trong tệp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nguon {
    /// `None` với DOCX.
    pub trang: Option<i32>,
    pub doan: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SoLieu {
    /// Chỉ có với thư bảo lãnh.
    #[serde(default)]
    pub bao_lanh: Option<ThuBaoLanh>,
    /// Hạn của chứng nhận, chứng chỉ.
    #[serde(default)]
    pub het_han: Option<NaiveDate>,
    #[serde(default)]
    pub khong_thoi_han: bool,
    /// Tên trường -> chỗ đọc được. Người nộp sửa số thì bỏ nguồn của số đó.
    #[serde(default)]
    pub nguon: IndexMap<String, Nguon>,
}

const NGAY: &str =
    r"(?:ngày\s*)?(\d{1,2})(?:\s*tháng\s*|\s*[/.\-]\s*)(\d{1,2})(?:\s*năm\s*|\s*[/.\-]\s*)(\d{4})";

fn mau(s: &str) -> Regex {
    Regex::new(&s.replace("{NGAY}", NGAY)).expect("regex hợp lệ")
}

static NGAY_BAT_KY: LazyLock<Regex> = LazyLock::new(|| mau(r"(?i)\b{NGAY}"));
static THU_HUONG: LazyLock<Regex> = LazyLock::new(|| {
    mau(
        r"(?im)^\W*(?:kính gửi|(?:tên )?(?:bên|đơn vị|người) thụ hưởng)\s*(?:\([^)]*\))?\s*:\s*([^\n]+)$",
    )
});
static SO_TIEN: LazyLock<Regex> =
    LazyLock::new(|| mau(r"(?i)(\d{1,3}(?:\.\d{3})+|\d{1,3}(?:,\d{3})+)\s*(?:đồng|vnđ|vnd)"));
static BANG_CHU: LazyLock<Regex> =
    LazyLock::new(|| mau(r"(?i)bằng chữ\s*:?\s*([^().;:/]*?đồng(?:\s+việt nam)?(?:\s+chẵn)?)"));
static HIEU_LUC: LazyLock<Regex> =
    LazyLock::new(|| mau(r"(?i)(?:có )?hiệu lực\s*(?:kể\s*)?(?:từ|bắt đầu từ)\s*:?\s*{NGAY}"));
static HET_HAN: LazyLock<Regex> = LazyLock::new(|| {
    mau(
        r"(?i)(?:hết hạn|hết hiệu lực|(?:hiệu lực|giá trị|thời hạn|có hiệu lực[^.;]{0,60}?)\s*(?:cho\s*)?đến(?:\s*hết)?|đến hết|valid until|expiry date)\s*(?:vào\s*)?:?\s*(?:hết\s*)?{NGAY}",
    )
});
static NGAY_KY: LazyLock<Regex> = LazyLock::new(|| {
    mau(
        r"(?im)(?:ngày ký\s*:?\s*{NGAY}|^[^\n\d]{2,40},\s*ngày\s*(\d{1,2})\s*tháng\s*(\d{1,2})\s*năm\s*(\d{4}))",
    )
});
static KHONG_THOI_HAN: LazyLock<Regex> =
    LazyLock::new(|| mau(r"(?i)(?:không thời hạn|vô thời hạn|không xác định thời hạn)"));

/// Ngày ở ba nhóm liền nhau, tính từ nhóm đầu tiên có chữ.
fn ngay_tu(c: &regex::Captures) -> Option<NaiveDate> {
    let mut so = c.iter().skip(1).flatten().map(|m| m.as_str());
    let (d, m, y) = (so.next()?, so.next()?, so.next()?);
    NaiveDate::from_ymd_opt(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
        .filter(|d| (1990..=2100).contains(&d.year()))
}

/// Mọi ngày trong một đoạn chữ, kèm vị trí byte.
pub fn cac_ngay(s: &str) -> Vec<(usize, NaiveDate)> {
    NGAY_BAT_KY
        .captures_iter(s)
        .filter_map(|c| Some((c.get(0)?.start(), ngay_tu(&c)?)))
        .collect()
}

/// Đoạn quanh vị trí `[tu, den)`, cắt đúng ranh giới chữ.
pub fn doan_quanh(s: &str, tu: usize, den: usize) -> String {
    let dau = s[..tu].char_indices().rev().nth(59).map_or(0, |(i, _)| i);
    let cuoi = s[den..]
        .char_indices()
        .nth(60)
        .map_or(s.len(), |(i, _)| den + i);
    gon(&s[dau..cuoi])
}

struct Tep<'a> {
    trang: &'a [String],
    co_so_trang: bool,
}

impl Tep<'_> {
    /// Kết quả đầu tiên đọc được theo thứ tự trang. Câu bị ngắt dòng nên thử thêm bản đã nối dòng.
    fn tim<T>(
        &self,
        re: &Regex,
        noi_dong: bool,
        doc: impl Fn(&regex::Captures) -> Option<T>,
    ) -> Option<(T, Nguon)> {
        self.trang.iter().enumerate().find_map(|(i, t)| {
            let t = if noi_dong {
                t.replace('\n', " ")
            } else {
                t.clone()
            };
            re.captures_iter(&t).find_map(|c| {
                let cho = c.get(0)?;
                Some((
                    doc(&c)?,
                    Nguon {
                        trang: self.co_so_trang.then_some(i as i32 + 1),
                        doan: doan_quanh(&t, cho.start(), cho.end()),
                    },
                ))
            })
        })
    }
}

fn ghi<T>(nguon: &mut IndexMap<String, Nguon>, ten: &str, kq: Option<(T, Nguon)>) -> Option<T> {
    let (v, n) = kq?;
    nguon.insert(ten.into(), n);
    Some(v)
}

pub fn doc_bao_lanh(trang: &[String], co_so_trang: bool) -> SoLieu {
    let t = Tep { trang, co_so_trang };
    let mut n = IndexMap::new();
    let thu = ThuBaoLanh {
        ben_thu_huong: ghi(
            &mut n,
            "ben_thu_huong",
            t.tim(&THU_HUONG, false, |c| {
                let s = gon(c.get(1)?.as_str());
                let s = s.trim_end_matches(['.', ',', ';']);
                (!s.is_empty() && s.chars().count() <= 200).then(|| s.to_string())
            }),
        ),
        so_tien: ghi(
            &mut n,
            "so_tien",
            t.tim(&SO_TIEN, true, |c| {
                c[1].replace(['.', ','], "").parse().ok()
            }),
        ),
        so_tien_chu: ghi(
            &mut n,
            "so_tien_chu",
            t.tim(&BANG_CHU, true, |c| {
                let s = gon(&c[1]);
                (s.chars().count() <= 300).then_some(s)
            }),
        ),
        ngay_hieu_luc: ghi(&mut n, "ngay_hieu_luc", t.tim(&HIEU_LUC, true, ngay_tu)),
        ngay_het_han: ghi(&mut n, "ngay_het_han", t.tim(&HET_HAN, true, ngay_tu)),
        ngay_ky: ghi(&mut n, "ngay_ky", t.tim(&NGAY_KY, false, ngay_tu)),
        // Ba câu trả lời và ngày phát hành hồ sơ mời thầu không có trong chữ của thư.
        ..ThuBaoLanh::default()
    };
    SoLieu {
        bao_lanh: Some(thu),
        nguon: n,
        ..SoLieu::default()
    }
}

pub fn doc_han(trang: &[String], co_so_trang: bool) -> SoLieu {
    let t = Tep { trang, co_so_trang };
    let mut n = IndexMap::new();
    let het_han = ghi(&mut n, "het_han", t.tim(&HET_HAN, true, ngay_tu));
    let khong = ghi(
        &mut n,
        "khong_thoi_han",
        t.tim(&KHONG_THOI_HAN, true, |_| Some(true)),
    );
    SoLieu {
        het_han,
        khong_thoi_han: het_han.is_none() && khong.is_some(),
        nguon: n,
        ..SoLieu::default()
    }
}

#[cfg(test)]
mod kiem_thu {
    use super::*;

    fn d(s: &str) -> Option<NaiveDate> {
        Some(s.parse().unwrap())
    }

    #[test]
    fn thu_bao_lanh_thuong_gap() {
        let t = ["Hà Nội, ngày 10 tháng 01 năm 2027\nTHƯ BẢO LÃNH DỰ THẦU\n\
            Bên thụ hưởng: Trung tâm Lưu trữ Mẫu\n\
            Bảo lãnh cho nhà thầu một khoản tiền là 150.000.000 đồng (Bằng chữ: Một trăm năm\n\
            mươi triệu đồng).\nBảo lãnh này có hiệu lực từ ngày 15 tháng 01 năm 2027 đến hết ngày 22/05/2027."
            .to_string()];
        let s = doc_bao_lanh(&t, true);
        let b = s.bao_lanh.unwrap();
        assert_eq!(b.ben_thu_huong.as_deref(), Some("Trung tâm Lưu trữ Mẫu"));
        assert_eq!(b.so_tien, Some(150_000_000));
        assert_eq!(
            b.so_tien_chu.as_deref(),
            Some("Một trăm năm mươi triệu đồng")
        );
        assert_eq!(b.ngay_ky, d("2027-01-10"));
        assert_eq!(b.ngay_hieu_luc, d("2027-01-15"));
        assert_eq!(b.ngay_het_han, d("2027-05-22"));
        assert_eq!(s.nguon["ngay_het_han"].trang, Some(1));
        assert!(s.nguon["ngay_het_han"].doan.contains("22/05/2027"));
    }

    /// Thư chỉ ghi số ngày thì không tự cộng ra ngày hết hạn: cách đếm có thể khác nhau.
    #[test]
    fn khong_doan() {
        let t =
            ["Thư có hiệu lực trong vòng 120 ngày kể từ ngày 19/01/2027. Số: 31/02/2027".into()];
        let b = doc_bao_lanh(&t, true).bao_lanh.unwrap();
        assert_eq!(b.ngay_het_han, None);
        assert_eq!(b.so_tien, None);
        assert_eq!(b.ben_thu_huong, None);
        assert_eq!(doc_bao_lanh(&[], true).nguon.len(), 0);
    }

    #[test]
    fn han_chung_nhan() {
        for (chu, han) in [
            ("Có giá trị đến ngày 22/01/2027", "2027-01-22"),
            ("Ngày hết hạn: 05.03.2028", "2028-03-05"),
            (
                "Chứng nhận có hiệu lực từ 01/02/2025 đến 31/01/2028",
                "2028-01-31",
            ),
            ("Valid until: 01-02-2029", "2029-02-01"),
        ] {
            assert_eq!(doc_han(&[chu.into()], true).het_han, d(han), "{chu}");
        }
        assert!(doc_han(&["Chứng chỉ này có giá trị không thời hạn".into()], true).khong_thoi_han);
        assert_eq!(
            doc_han(&["Cấp ngày 01/02/2025".into()], true),
            SoLieu::default()
        );
    }
}
