//! Tìm hiểu gói thầu: so với gói tương tự, lập dự trù, so báo giá và nêu điểm nghi vấn.
//!
//! Các ngưỡng dưới đây là mức đội tự đặt để nhắc người đọc, không phải quy định pháp luật.
//! Một điểm nghi vấn chỉ nói rằng cần xác minh, không kết luận ai làm sai.
use chrono::NaiveDate;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::dinh_dang::{pt0, so};
use crate::mo_hinh::serialize_kem_thuoc_tinh;

/// Giá gói trên mỗi trang thấp hơn mức giữa của các gói cũ.
pub const LECH_DON_GIA: f64 = 0.10;
/// Báo giá thấp hơn mức giữa của cùng hạng mục.
pub const LECH_BAO_GIA: f64 = 0.25;
/// Một nhà thầu trúng từ nửa số gói của bên mời thầu trở lên.
pub const TY_LE_TRUNG: f64 = 0.5;
/// Hai nơi bán ghi công suất khác nhau cho cùng một máy.
pub const LECH_CONG_SUAT: f64 = 0.20;
pub const SO_GOI_TOI_THIEU: usize = 3;
pub const SO_BAO_GIA_TOI_THIEU: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuyMo {
    pub gia_goi: i64,
    pub so_trang: i64,
    pub so_ngay: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenMoiThau {
    pub ten: String,
    pub loai: String,
    pub dia_ban: String,
    pub nguoi_lien_he: String,
    pub nguon_von: String,
    #[serde(default)]
    pub tam_ung: Option<String>,
    #[serde(default)]
    pub ngay_thanh_toan: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GoiTuongTu {
    pub ten: String,
    pub ben_moi_thau: String,
    pub nam: i64,
    pub gia_goi: i64,
    pub gia_trung: i64,
    #[serde(default)]
    pub so_trang: Option<i64>,
    pub so_ngay: i64,
    pub so_nha_thau: i64,
    pub trung_thau: String,
    pub nguon: String,
}

impl GoiTuongTu {
    fn trang(&self) -> Option<f64> {
        self.so_trang.filter(|&t| t != 0).map(|t| t as f64)
    }
    pub fn don_gia(&self) -> Option<f64> {
        self.trang().map(|t| self.gia_trung as f64 / t)
    }
    pub fn trang_moi_ngay(&self) -> Option<f64> {
        self.trang().map(|t| t / self.so_ngay as f64)
    }
    pub fn giam_gia(&self) -> f64 {
        1.0 - self.gia_trung as f64 / self.gia_goi as f64
    }
}
serialize_kem_thuoc_tinh!(GoiTuongTu {
    ten, ben_moi_thau, nam, gia_goi, gia_trung, so_trang, so_ngay, so_nha_thau, trung_thau, nguon
} + { don_gia, trang_moi_ngay, giam_gia });

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BaoGia {
    pub hang_muc: String,
    pub doi_tac: String,
    pub don_gia: i64,
    #[serde(default)]
    pub gom_thue: Option<bool>,
    #[serde(default)]
    pub thue_suat: Option<i64>,
    #[serde(default)]
    pub hieu_luc_den: Option<NaiveDate>,
    pub giao_ngay: i64,
    pub bao_hanh_thang: i64,
}

impl BaoGia {
    /// `None` khi chưa rõ thuế: không đoán để so.
    pub fn gia_gom_thue(&self) -> Option<i64> {
        match (self.gom_thue, self.thue_suat) {
            (Some(true), _) => Some(self.don_gia),
            (None, _) | (_, None) => None,
            (Some(false), Some(t)) => {
                Some((self.don_gia as f64 * (100 + t) as f64 / 100.0).round_ties_even() as i64)
            }
        }
    }
}
serialize_kem_thuoc_tinh!(
    BaoGia {
        hang_muc,
        doi_tac,
        don_gia,
        gom_thue,
        thue_suat,
        hieu_luc_den,
        giao_ngay,
        bao_hanh_thang
    } + { gia_gom_thue }
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HangMuc {
    pub ten: String,
    pub don_vi: String,
    pub khoi_luong: i64,
    #[serde(default)]
    pub don_gia: Option<i64>,
    /// Lấy đơn giá từ báo giá của hạng mục này.
    #[serde(default)]
    pub bao_gia: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CauHoiChung {
    pub cau_hoi: String,
    pub vi_sao: String,
    pub hoi_ai: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NghienCuu {
    pub quy_mo: QuyMo,
    pub ben_moi_thau: BenMoiThau,
    pub goi_tuong_tu: Vec<GoiTuongTu>,
    pub bao_gia: Vec<BaoGia>,
    pub du_tru: Vec<HangMuc>,
    pub du_phong_phan_tram: i64,
    #[serde(default)]
    pub cau_hoi_chung: Vec<CauHoiChung>,
}

/// Gói thầu thật do báo đăng. `loai_gia` cho biết đó là giá trúng hay mới là giá dự thầu.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GoiCongKhai {
    pub goi: String,
    pub gia_goi_ty: f64,
    pub gia_nha_thau_ty: f64,
    pub loai_gia: String,
    pub so_nha_thau: i64,
    pub nha_thau: String,
    pub nguon: String,
}

impl GoiCongKhai {
    pub fn giam_gia(&self) -> f64 {
        1.0 - self.gia_nha_thau_ty / self.gia_goi_ty
    }
}
serialize_kem_thuoc_tinh!(
    GoiCongKhai {
        goi,
        gia_goi_ty,
        gia_nha_thau_ty,
        loai_gia,
        so_nha_thau,
        nha_thau,
        nguon
    } + { giam_gia }
);

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DonGiaTrang {
    pub nguon_so_lieu: String,
    pub tong_dong: i64,
    pub so_trang: i64,
    pub nguon: String,
}

impl DonGiaTrang {
    pub fn dong_moi_trang(&self) -> f64 {
        self.tong_dong as f64 / self.so_trang as f64
    }
}
serialize_kem_thuoc_tinh!(
    DonGiaTrang {
        nguon_so_lieu,
        tong_dong,
        so_trang,
        nguon
    } + { dong_moi_trang }
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MayQuet {
    pub may: String,
    pub nha_ban: String,
    pub gia_dong: i64,
    pub vat: String,
    #[serde(default)]
    pub cong_suat_to_ngay: Option<i64>,
    pub nguon: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CongKhai {
    pub ngay_tra: NaiveDate,
    pub goi_tuong_tu: Vec<GoiCongKhai>,
    pub don_gia_trang: Vec<DonGiaTrang>,
    pub may_quet: Vec<MayQuet>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DongBaoGia {
    pub bao_gia: BaoGia,
    pub vuong: Vec<String>,
    pub chon: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DongDuTru {
    pub hang_muc: HangMuc,
    pub don_gia: Option<i64>,
    pub nguon: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NghiVan {
    pub ma: String,
    pub quan_trong: bool,
    pub van_de: String,
    pub can_cu: String,
    pub hoi_ai: String,
    pub cau_hoi: String,
    /// Trang có số liệu gốc.
    pub trang: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TheoNhaThau {
    pub ten: String,
    pub so_goi: usize,
    pub tien: i64,
}

/// Mức giữa như `statistics.median`.
pub fn trung_vi(mut ds: Vec<f64>) -> Option<f64> {
    if ds.is_empty() {
        return None;
    }
    ds.sort_by(f64::total_cmp);
    let n = ds.len();
    Some(if n % 2 == 1 {
        ds[n / 2]
    } else {
        (ds[n / 2 - 1] + ds[n / 2]) / 2.0
    })
}

/// Chọn giá thấp nhất trong các báo giá không vướng gì.
pub fn so_bao_gia(nc: &NghienCuu, ngay_dong_thau: NaiveDate) -> IndexMap<String, Vec<DongBaoGia>> {
    let mut nhom: IndexMap<&str, Vec<&BaoGia>> = IndexMap::new();
    for b in &nc.bao_gia {
        nhom.entry(b.hang_muc.as_str()).or_default().push(b);
    }
    let mut kq = IndexMap::new();
    for (ten, ds) in nhom {
        let gia: Vec<f64> = ds
            .iter()
            .filter_map(|b| b.gia_gom_thue())
            .map(|g| g as f64)
            .collect();
        let giua = if gia.len() >= SO_BAO_GIA_TOI_THIEU {
            trung_vi(gia)
        } else {
            None
        };
        let mut dong: Vec<DongBaoGia> = ds
            .into_iter()
            .map(|b| {
                let mut vuong = Vec::new();
                match (b.gia_gom_thue(), giua) {
                    (None, _) => vuong.push("Chưa rõ đã gồm thuế chưa".to_string()),
                    (Some(g), Some(m)) if m != 0.0 && (g as f64) < m * (1.0 - LECH_BAO_GIA) => {
                        vuong.push(format!("Thấp hơn mức giữa {}", pt0(1.0 - g as f64 / m)));
                    }
                    _ => {}
                }
                match b.hieu_luc_den {
                    None => vuong.push("Không ghi hạn báo giá".into()),
                    Some(h) if h < ngay_dong_thau => {
                        vuong.push("Hết hạn trước ngày đóng thầu".into())
                    }
                    _ => {}
                }
                DongBaoGia {
                    bao_gia: b.clone(),
                    vuong,
                    chon: false,
                }
            })
            .collect();
        if let Some(re_nhat) = dong
            .iter_mut()
            .filter(|d| d.vuong.is_empty())
            .min_by_key(|d| d.bao_gia.gia_gom_thue())
        {
            re_nhat.chon = true;
        }
        kq.insert(ten.to_string(), dong);
    }
    kq
}

pub fn lap_du_tru(nc: &NghienCuu, bao_gia: &IndexMap<String, Vec<DongBaoGia>>) -> Vec<DongDuTru> {
    nc.du_tru
        .iter()
        .map(|h| match &h.bao_gia {
            None => DongDuTru {
                hang_muc: h.clone(),
                don_gia: h.don_gia,
                nguon: "Định mức công ty".into(),
            },
            Some(hm) => {
                let chon = bao_gia
                    .get(hm)
                    .and_then(|ds| ds.iter().find(|d| d.chon))
                    .map(|d| &d.bao_gia);
                DongDuTru {
                    hang_muc: h.clone(),
                    don_gia: chon.and_then(BaoGia::gia_gom_thue),
                    nguon: chon.map_or("Chưa có báo giá dùng được".into(), |c| {
                        format!("Báo giá {}", c.doi_tac)
                    }),
                }
            }
        })
        .collect()
}

/// `None` khi chưa có dòng nào hoặc còn dòng chưa có đơn giá: không cộng thiếu rồi coi là đủ.
pub fn tong_du_tru(nc: &NghienCuu, dong: &[DongDuTru]) -> Option<i64> {
    if dong.is_empty() {
        return None;
    }
    let goc = dong
        .iter()
        .map(|d| d.don_gia.map(|g| d.hang_muc.khoi_luong * g))
        .sum::<Option<i64>>()?;
    Some((goc as f64 * (100 + nc.du_phong_phan_tram) as f64 / 100.0).round_ties_even() as i64)
}

pub fn don_gia_giua(ds: &[GoiTuongTu]) -> Option<f64> {
    trung_vi(
        ds.iter()
            .filter_map(GoiTuongTu::don_gia)
            .filter(|&g| g != 0.0)
            .collect(),
    )
}

/// Nhà thầu, số gói trúng, tổng giá trúng; nhiều tiền trước.
pub fn theo_nha_thau(ds: &[&GoiTuongTu]) -> Vec<TheoNhaThau> {
    let mut gom: IndexMap<&str, Vec<i64>> = IndexMap::new();
    for g in ds {
        gom.entry(g.trung_thau.as_str())
            .or_default()
            .push(g.gia_trung);
    }
    let mut kq: Vec<TheoNhaThau> = gom
        .into_iter()
        .map(|(t, v)| TheoNhaThau {
            ten: t.to_string(),
            so_goi: v.len(),
            tien: v.iter().sum(),
        })
        .collect();
    kq.sort_by_key(|x| std::cmp::Reverse(x.tien));
    kq
}

fn viet_thuong_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|d| d.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

pub fn tim_nghi_van(
    nc: &NghienCuu,
    bao_gia: &IndexMap<String, Vec<DongBaoGia>>,
    tong: Option<i64>,
    may_quet: &[MayQuet],
) -> Vec<NghiVan> {
    let mut kq: Vec<NghiVan> = Vec::new();
    let mut neu = |quan_trong: bool,
                   van_de: String,
                   can_cu: String,
                   hoi_ai: &str,
                   cau_hoi: String,
                   trang: &str| {
        let ma = format!("NV-{:02}", kq.len() + 1);
        kq.push(NghiVan {
            ma,
            quan_trong,
            van_de,
            can_cu,
            hoi_ai: hoi_ai.into(),
            cau_hoi,
            trang: trang.into(),
        });
    };

    let (q, ben) = (&nc.quy_mo, &nc.ben_moi_thau);
    let gia_trang = q.gia_goi as f64 / q.so_trang as f64;
    if let Some(giua) = don_gia_giua(&nc.goi_tuong_tu).filter(|&g| g != 0.0)
        && gia_trang < giua * (1.0 - LECH_DON_GIA)
    {
        neu(
            true,
            "Giá gói tính trên mỗi trang thấp hơn các gói trước".into(),
            format!(
                "Gói này {} đồng/trang, mức giữa các gói cũ {} đồng/trang, thấp hơn {}",
                so(gia_trang),
                so(giua),
                pt0(1.0 - gia_trang / giua)
            ),
            "Bên mời thầu",
            "Đơn giá mỗi trang của gói đã gồm chỉnh lý, biên mục và kiểm tra chất lượng chưa? \
             Khối lượng trang được xác định bằng cách nào?"
                .into(),
            "du-tru",
        );
    }

    let nhanh_nhat = nc
        .goi_tuong_tu
        .iter()
        .filter_map(GoiTuongTu::trang_moi_ngay)
        .filter(|&t| t != 0.0)
        .reduce(f64::max);
    let can = q.so_trang as f64 / q.so_ngay as f64;
    if let Some(nhanh) = nhanh_nhat
        && can > nhanh
    {
        neu(
            true,
            "Tiến độ nhanh hơn mọi gói tương tự đang có".into(),
            format!(
                "Cần {} trang/ngày, gói nhanh nhất trước đây {} trang/ngày",
                so(can),
                so(nhanh)
            ),
            "Phòng Kỹ thuật, bên mời thầu",
            format!(
                "Có thể quét và nhập {} trang mỗi ngày trong {} ngày không? Bên mời thầu có cho bàn giao từng đợt không?",
                so(can),
                q.so_ngay
            ),
            "du-tru",
        );
    }

    match tong {
        None => neu(
            true,
            "Chưa lập được tổng dự trù".into(),
            if nc.du_tru.is_empty() {
                "Chưa nhập hạng mục dự trù nào".into()
            } else {
                "Còn hạng mục chưa có báo giá dùng được".into()
            },
            "Phòng Kinh doanh",
            "Xin thêm báo giá còn hạn cho hạng mục đang trống.".into(),
            "du-tru",
        ),
        Some(t) if t > q.gia_goi => neu(
            true,
            "Dự trù vượt giá gói thầu".into(),
            format!(
                "Dự trù {} đồng, giá gói {} đồng",
                so(t as f64),
                so(q.gia_goi as f64)
            ),
            "Phòng Kỹ thuật, Kế toán",
            "Hạng mục nào trong dự trù có thể giảm mà vẫn đạt yêu cầu?".into(),
            "du-tru",
        ),
        _ => {}
    }

    let cua_ben: Vec<&GoiTuongTu> = nc
        .goi_tuong_tu
        .iter()
        .filter(|g| g.ben_moi_thau == ben.ten)
        .collect();
    if cua_ben.len() >= SO_GOI_TOI_THIEU {
        // Lấy nhà thầu đầu tiên có nhiều gói nhất, như max() của Python.
        let nt = theo_nha_thau(&cua_ben);
        let nhieu = nt.iter().rev().max_by_key(|x| x.so_goi).expect("có gói");
        if nhieu.so_goi as f64 / cua_ben.len() as f64 >= TY_LE_TRUNG {
            neu(
                true,
                "Một nhà thầu trúng phần lớn gói của bên mời thầu".into(),
                format!(
                    "{} trúng {} trong {} gói đã biết. Đây chưa phải dấu hiệu sai phạm",
                    nhieu.ten,
                    nhieu.so_goi,
                    cua_ben.len()
                ),
                "Người phụ trách đấu thầu của công ty",
                "Hồ sơ mời thầu có yêu cầu nào hẹp hơn mức cần thiết, nên gửi câu hỏi làm rõ không?".into(),
                "ben-moi-thau",
            );
        }
    }
    if ben.ngay_thanh_toan.is_none() || ben.tam_ung.is_none() {
        neu(
            false,
            "Chưa rõ tạm ứng và thời gian thanh toán".into(),
            "Không tìm thấy trong dữ liệu về bên mời thầu".into(),
            "Nhà thầu từng làm với bên mời thầu, dự thảo hợp đồng",
            "Mức tạm ứng là bao nhiêu, sau nghiệm thu bao lâu thì được thanh toán?".into(),
            "ben-moi-thau",
        );
    }

    for (ten, ds) in bao_gia {
        let co_chon = ds.iter().any(|x| x.chon);
        for d in ds {
            for v in &d.vuong {
                let b = &d.bao_gia;
                let han = b.hieu_luc_den.map_or("không ghi hạn".into(), |h| {
                    format!("báo giá đến {}", h.format("%d/%m/%Y"))
                });
                neu(
                    !co_chon,
                    format!("{ten}: {}", viet_thuong_dau(v)),
                    format!("{}, {} đồng, {han}", b.doi_tac, so(b.don_gia as f64)),
                    &b.doi_tac,
                    "Nhờ xác nhận lại cấu hình, phạm vi, thuế và gia hạn báo giá đến sau ngày đóng thầu.".into(),
                    "bao-gia",
                );
            }
        }
        if ds.len() < SO_BAO_GIA_TOI_THIEU {
            neu(
                false,
                format!("{ten}: mới có {} báo giá", ds.len()),
                format!("Nên có ít nhất {SO_BAO_GIA_TOI_THIEU} để so"),
                "Phòng Kinh doanh",
                format!("Xin thêm báo giá cho hạng mục “{ten}”."),
                "bao-gia",
            );
        }
    }

    let mut theo_may: IndexMap<&str, Vec<&MayQuet>> = IndexMap::new();
    for m in may_quet {
        theo_may.entry(m.may.as_str()).or_default().push(m);
    }
    for (may, ds) in theo_may {
        let mut co: Vec<(&MayQuet, i64)> = ds
            .into_iter()
            .filter_map(|m| m.cong_suat_to_ngay.filter(|&c| c != 0).map(|c| (m, c)))
            .collect();
        co.sort_by_key(|&(_, c)| c);
        if let (Some(&(thap, a)), Some(&(cao, b))) = (co.first(), co.last())
            && (a as f64) < b as f64 * (1.0 - LECH_CONG_SUAT)
        {
            neu(
                false,
                format!("{may}: hai nơi bán ghi công suất khác nhau"),
                format!(
                    "{} ghi {} tờ/ngày; {} ghi {} tờ/ngày",
                    thap.nha_ban,
                    so(a as f64),
                    cao.nha_ban,
                    so(b as f64)
                ),
                "Hãng sản xuất, nơi bán",
                format!("Công suất quét mỗi ngày của {may} theo tài liệu của hãng là bao nhiêu?"),
                "bao-gia",
            );
        }
    }

    let thieu: Vec<&str> = nc
        .goi_tuong_tu
        .iter()
        .filter(|g| g.so_trang.is_none_or(|t| t == 0))
        .map(|g| g.ten.as_str())
        .collect();
    if !thieu.is_empty() {
        neu(
            false,
            format!(
                "{} gói tương tự thiếu số trang nên chưa so được đơn giá",
                thieu.len()
            ),
            thieu.join(", "),
            "Trang công bố kết quả đấu thầu",
            "Khối lượng của gói này là bao nhiêu trang?".into(),
            "du-tru",
        );
    }
    kq.sort_by_key(|n| !n.quan_trong);
    kq
}
