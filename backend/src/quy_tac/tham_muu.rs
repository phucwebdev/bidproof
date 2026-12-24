//! So đối thủ, gói tương tự, đối tác và bên mời thầu từ các gói đã công khai.
//!
//! Dữ liệu công khai hầu như chỉ có bên trúng, nên không tính tỷ lệ thắng của ai. Thứ tự đối thủ là
//! "có khả năng dự", không phải "sẽ dự". Không có số thì để trống, không đoán.
use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::nghien_cuu::{DongDuTru, trung_vi};
use crate::dinh_dang::{khoa_ten, pt0, ty};
use crate::mo_hinh::KetLuan;
use crate::tinh_toan::DongBang;

pub const RONG_RAI: &str = "Đấu thầu rộng rãi";
const CHAO_HANG: &str = "Chào hàng cạnh tranh";
pub const HINH_THUC: [&str; 4] = [
    RONG_RAI,
    CHAO_HANG,
    "Chỉ định thầu rút gọn",
    "Chỉ định thầu",
];

/// Ít gói hơn mức này thì nới điều kiện tìm.
const DU_GOI: usize = 10;
/// Ít gói hơn mức này thì không nói khoảng, chỉ nói mức giữa.
const DU_KHOANG: usize = 5;
const TOI_DA_GOI: usize = 100;
const TOI_DA_NHA_THAU: usize = 20;
const TOI_DA_DOI_TAC: usize = 12;
const SO_GOI_HIEN: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow)]
pub struct GoiCongKhai {
    pub ma: String,
    pub ten: String,
    pub ben_moi_thau: String,
    pub tinh: String,
    pub loai_viec: String,
    pub hinh_thuc: String,
    pub gia_goi: i64,
    pub gia_trung: Option<i64>,
    pub ngay_dang: NaiveDate,
    pub so_nha_thau: Option<i32>,
    pub huy: bool,
    pub nguon: String,
    /// Bên trúng, gồm từng thành viên liên danh.
    pub nha_thau: Vec<String>,
}

impl GoiCongKhai {
    fn giam(&self) -> Option<f64> {
        self.gia_trung.map(|t| 1.0 - t as f64 / self.gia_goi as f64)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow)]
pub struct HoSoNhaThau {
    pub ten: String,
    pub tinh: String,
    pub chung_nhan: Vec<String>,
    pub la_minh: bool,
    pub nguon: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow)]
pub struct LienHe {
    #[serde(default)]
    pub id: i64,
    pub ben_moi_thau: String,
    pub viec: String,
    pub dau_moi: String,
    pub dien_thoai: String,
    pub email: String,
    pub dia_chi: String,
    pub nguon: String,
    pub ngay: NaiveDate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PhuongAn {
    pub ma: String,
    #[serde(default)]
    pub doi_tac: String,
    #[serde(default)]
    pub ty_le: Option<i32>,
    #[serde(default)]
    pub viec: IndexMap<String, Option<i64>>,
    #[serde(default)]
    pub hieu_luc_den: Option<NaiveDate>,
    #[serde(default)]
    pub chon: bool,
}

/// Mọi thứ đọc từ kho cho một gói.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct KhoCongKhai {
    #[serde(rename = "goi_cong_khai")]
    pub goi: Vec<GoiCongKhai>,
    pub nha_thau: Vec<HoSoNhaThau>,
    pub lien_he: Vec<LienHe>,
    /// Tên nhà thầu -> `doi_thu` hoặc `doi_tac`.
    pub danh_dau: IndexMap<String, String>,
    pub phuong_an: Vec<PhuongAn>,
}

impl KhoCongKhai {
    /// Giữ gói cùng nghề hoặc cùng bên mời thầu, như câu truy vấn trên Postgres.
    pub fn loc(mut self, loai: &str, ben: &str) -> Self {
        let (viec, ben) = (viec_cung_nghe(loai), khoa_ten(ben));
        self.goi
            .retain(|g| viec.contains(&g.loai_viec.as_str()) || khoa_ten(&g.ben_moi_thau) == ben);
        self
    }
}

/// Gói đang làm, đủ để so với gói khác.
#[derive(Debug, Clone, Serialize)]
pub struct GoiXet {
    pub ben_moi_thau: String,
    pub tinh: String,
    pub loai_viec: String,
    pub hinh_thuc: String,
    pub gia_goi: i64,
    #[serde(skip)]
    pub ngay_dong_thau: NaiveDate,
}

/// Loại việc suy từ tên gói, cùng cách gọi với dữ liệu công khai. Rỗng khi không nhận ra.
pub fn loai_viec(ten: &str) -> &'static str {
    let t = khoa_ten(ten).replace("số hoá", "số hóa");
    match (
        t.contains("số hóa"),
        t.contains("chỉnh lý"),
        t.contains("phần mềm"),
    ) {
        (true, _, true) => "Phần mềm và số hóa",
        (true, true, _) => "Chỉnh lý và số hóa",
        (true, ..) => "Số hóa",
        (_, true, _) => "Chỉnh lý",
        _ => "",
    }
}

/// Loại việc có phần trùng nhau, kể cả chính nó.
pub fn viec_gan(loai: &str) -> &'static [&'static str] {
    match loai {
        "Số hóa" => &["Số hóa", "Chỉnh lý và số hóa", "Phần mềm và số hóa"],
        "Chỉnh lý" => &["Chỉnh lý", "Chỉnh lý và số hóa"],
        "Chỉnh lý và số hóa" => &["Chỉnh lý và số hóa", "Số hóa", "Chỉnh lý"],
        "Phần mềm và số hóa" => &["Phần mềm và số hóa", "Số hóa"],
        _ => &[],
    }
}

/// Các loại việc cần đọc từ kho: cùng nghề lưu trữ thì đọc hết, vì nhà thầu làm qua lại giữa các loại này.
pub fn viec_cung_nghe(loai: &str) -> &'static [&'static str] {
    if viec_gan(loai).is_empty() {
        &[]
    } else {
        &[
            "Số hóa",
            "Chỉnh lý",
            "Chỉnh lý và số hóa",
            "Phần mềm và số hóa",
        ]
    }
}

/// Tỉnh gặp nhiều nhất trong các gói của bên mời thầu.
pub fn tinh_cua_ben(goi: &[GoiCongKhai], ben: &str) -> String {
    let ben = khoa_ten(ben);
    let mut dem: IndexMap<&str, usize> = IndexMap::new();
    for g in goi
        .iter()
        .filter(|g| !g.tinh.is_empty() && khoa_ten(&g.ben_moi_thau) == ben)
    {
        *dem.entry(&g.tinh).or_default() += 1;
    }
    let nhieu = dem.iter().rev().max_by_key(|(_, n)| **n);
    nhieu.map(|(t, _)| (*t).to_string()).unwrap_or_default()
}

/// Một gói cũ nói lên bao nhiêu về khả năng bên trúng dự gói này. Hệ số thử trên 213 gói mở rộng rãi
/// từ 01/7/2026 biết rõ bên trúng là công ty nào: bên trúng nằm trong 10 tên đầu ở 53% số gói, 20 tên đầu
/// ở 69%. Tính cả 28 gói chỉ ghi tên tắt của liên danh thì là 47% và 61%.
fn trong_so(x: &GoiXet, g: &GoiCongKhai) -> f64 {
    let mut s = 1.0;
    if khoa_ten(&g.ben_moi_thau) == khoa_ten(&x.ben_moi_thau) {
        s *= 20.0;
    }
    if !x.tinh.is_empty() && g.tinh == x.tinh {
        s *= 8.0;
    }
    if !x.loai_viec.is_empty() && g.loai_viec == x.loai_viec {
        s *= 2.0;
    }
    if g.hinh_thuc == x.hinh_thuc {
        s *= 2.0;
    }
    if x.gia_goi > 0 {
        s *= (-1.5 * (g.gia_goi as f64 / x.gia_goi as f64).log10().abs()).exp();
    }
    s
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DongNhaThau {
    pub ten: String,
    pub la_minh: bool,
    pub danh_dau: Option<String>,
    pub tinh: String,
    pub chung_nhan: Vec<String>,
    /// Số gói đã trúng trong dữ liệu.
    pub so_goi: usize,
    pub cung_viec: usize,
    pub cung_ben: usize,
    pub cung_tinh: usize,
    pub lon_nhat: Option<i64>,
    /// Mức giữa của phần giảm so với giá gói khi trúng thầu có cạnh tranh.
    pub giam_giua: Option<f64>,
    pub gan_nhat: Option<NaiveDate>,
    pub tung_lien_danh: bool,
    /// Gói đã trúng, mới trước. Bản gửi ra chỉ giữ vài gói gần nhất (`gon`).
    pub goi: Vec<GoiCongKhai>,
    #[serde(skip)]
    diem: f64,
}

impl DongNhaThau {
    fn gon(&self) -> Self {
        Self {
            goi: self.goi.iter().take(SO_GOI_HIEN).cloned().collect(),
            ..self.clone()
        }
    }
}

/// Nhà thầu từng trúng, khả năng dự cao trước. Có cả công ty mình.
fn cac_nha_thau(x: &GoiXet, k: &KhoCongKhai) -> Vec<DongNhaThau> {
    let ho_so: HashMap<String, &HoSoNhaThau> =
        k.nha_thau.iter().map(|n| (khoa_ten(&n.ten), n)).collect();
    let danh_dau: HashMap<String, &String> =
        k.danh_dau.iter().map(|(t, v)| (khoa_ten(t), v)).collect();
    let mut gom: IndexMap<String, (&str, Vec<&GoiCongKhai>)> = IndexMap::new();
    // Bên chỉ bán hàng khác cho cùng cơ quan thì không phải đối thủ của gói này.
    let nghe = viec_cung_nghe(&x.loai_viec);
    for g in k.goi.iter().filter(|g| {
        !g.huy
            && g.ngay_dang < x.ngay_dong_thau
            && (nghe.is_empty() || nghe.contains(&g.loai_viec.as_str()))
    }) {
        for t in &g.nha_thau {
            let khoa = khoa_ten(t);
            // Tên chung của liên danh không phải một công ty.
            if !khoa.starts_with("liên danh") {
                gom.entry(khoa).or_insert((t, vec![])).1.push(g);
            }
        }
    }
    // Người đã được đánh dấu và công ty mình vẫn hiện dù chưa trúng gói nào trong dữ liệu.
    let them = k.nha_thau.iter().filter(|n| n.la_minh).map(|n| &n.ten);
    for t in them.chain(k.danh_dau.keys()) {
        gom.entry(khoa_ten(t)).or_insert((t, vec![]));
    }
    let minh: HashSet<String> = k
        .nha_thau
        .iter()
        .filter(|n| n.la_minh)
        .map(|n| khoa_ten(&n.ten))
        .collect();
    let (ben, viec) = (khoa_ten(&x.ben_moi_thau), viec_gan(&x.loai_viec));
    let mut kq: Vec<DongNhaThau> = gom
        .into_iter()
        .map(|(khoa, (ten, mut goi))| {
            goi.sort_by(|a, b| b.ngay_dang.cmp(&a.ngay_dang).then(a.ma.cmp(&b.ma)));
            let dem = |f: &dyn Fn(&GoiCongKhai) -> bool| goi.iter().filter(|g| f(g)).count();
            let hs = ho_so.get(&khoa);
            DongNhaThau {
                ten: hs.map_or(ten, |h| &h.ten).to_string(),
                la_minh: minh.contains(&khoa),
                danh_dau: danh_dau.get(&khoa).map(|v| (*v).clone()),
                tinh: hs.map(|h| h.tinh.clone()).unwrap_or_default(),
                chung_nhan: hs.map(|h| h.chung_nhan.clone()).unwrap_or_default(),
                so_goi: goi.len(),
                cung_viec: dem(&|g| viec.contains(&g.loai_viec.as_str())),
                cung_ben: dem(&|g| khoa_ten(&g.ben_moi_thau) == ben),
                cung_tinh: dem(&|g| !x.tinh.is_empty() && g.tinh == x.tinh),
                lon_nhat: goi.iter().map(|g| g.gia_goi).max(),
                giam_giua: trung_vi(
                    goi.iter()
                        .filter(|g| [RONG_RAI, CHAO_HANG].contains(&g.hinh_thuc.as_str()))
                        .filter_map(|g| g.giam())
                        .collect(),
                ),
                gan_nhat: goi.first().map(|g| g.ngay_dang),
                tung_lien_danh: !minh.contains(&khoa)
                    && goi
                        .iter()
                        .any(|g| g.nha_thau.iter().any(|t| minh.contains(&khoa_ten(t)))),
                diem: goi.iter().map(|g| trong_so(x, g)).sum(),
                goi: goi.into_iter().cloned().collect(),
            }
        })
        .collect();
    kq.sort_by(|a, b| b.diem.total_cmp(&a.diem).then_with(|| a.ten.cmp(&b.ten)));
    kq
}

#[derive(Debug, Clone, Serialize)]
pub struct DoiThu {
    pub minh: Option<DongNhaThau>,
    pub ds: Vec<DongNhaThau>,
    /// Tổng số nhà thầu có trong dữ liệu, trước khi lấy các tên đầu.
    pub tong: usize,
}

pub fn doi_thu(nt: &[DongNhaThau]) -> DoiThu {
    let khac: Vec<&DongNhaThau> = nt.iter().filter(|n| !n.la_minh).collect();
    DoiThu {
        minh: nt.iter().find(|n| n.la_minh).map(DongNhaThau::gon),
        tong: khac.len(),
        ds: khac
            .into_iter()
            .enumerate()
            .filter(|(i, n)| *i < TOI_DA_NHA_THAU || n.danh_dau.as_deref() == Some("doi_thu"))
            .map(|(_, n)| n.gon())
            .collect(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DongTuongTu {
    #[serde(flatten)]
    pub goi: GoiCongKhai,
    pub giam: f64,
    /// Người dùng bỏ gói này khỏi phép tính.
    pub bo: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NhomSoNhaThau {
    pub ten: &'static str,
    pub so_goi: usize,
    pub giua: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TuongTu {
    pub ds: Vec<DongTuongTu>,
    /// Đã nới những điều kiện nào vì ít gói.
    pub noi_rong: Vec<String>,
    pub so_tinh: usize,
    pub giua: Option<f64>,
    pub p10: Option<f64>,
    pub p90: Option<f64>,
    pub theo_so_nha_thau: Vec<NhomSoNhaThau>,
}

/// Phân vị, nội suy tuyến tính giữa hai số gần nhất.
fn phan_vi(ds: &[f64], p: f64) -> Option<f64> {
    if ds.len() < DU_KHOANG {
        return None;
    }
    let mut ds = ds.to_vec();
    ds.sort_by(f64::total_cmp);
    let v = p * (ds.len() - 1) as f64;
    let (a, b) = (v.floor() as usize, v.ceil() as usize);
    Some(ds[a] + (ds[b] - ds[a]) * v.fract())
}

/// Gói cùng loại việc, cùng hình thức, giá từ một nửa đến gấp đôi. Ít quá thì nới dần và nói rõ đã nới gì.
/// Không bao giờ trộn chỉ định thầu với đấu thầu có cạnh tranh: mức giảm hai bên khác hẳn nhau.
pub fn tuong_tu(x: &GoiXet, goi: &[GoiCongKhai], bo: &HashSet<String>) -> TuongTu {
    let gan = viec_gan(&x.loai_viec);
    let canh_tranh = [RONG_RAI, CHAO_HANG];
    let tim = |muc: usize| -> Vec<&GoiCongKhai> {
        let lan = if muc >= 1 { 4.0 } else { 2.0 };
        goi.iter()
            .filter(|g| {
                let ty_le = g.gia_goi as f64 / x.gia_goi as f64;
                !g.huy
                    && g.gia_trung.is_some()
                    && g.ngay_dang < x.ngay_dong_thau
                    && (1.0 / lan..=lan).contains(&ty_le)
                    && (g.loai_viec == x.loai_viec
                        || muc >= 2 && gan.contains(&g.loai_viec.as_str()))
                    && (g.hinh_thuc == x.hinh_thuc
                        || muc >= 3
                            && canh_tranh.contains(&x.hinh_thuc.as_str())
                            && canh_tranh.contains(&g.hinh_thuc.as_str()))
            })
            .collect()
    };
    let mut noi_rong = vec![];
    let mut chon = vec![];
    if !gan.is_empty() && x.gia_goi > 0 {
        chon = tim(0);
        let nac = [
            "Giá từ một phần tư đến gấp bốn",
            "Thêm loại việc gần",
            "Thêm hình thức cạnh tranh khác",
        ];
        for (i, ten) in nac.into_iter().enumerate() {
            if chon.len() >= DU_GOI {
                break;
            }
            let moi = tim(i + 1);
            // Nới mà không thêm gói nào thì không kể.
            if moi.len() > chon.len() {
                noi_rong.push(ten.to_string());
                chon = moi;
            }
        }
    }
    let lech = |g: &GoiCongKhai| (g.gia_goi as f64 / x.gia_goi as f64).ln().abs();
    chon.sort_by(|a, b| lech(a).total_cmp(&lech(b)).then_with(|| a.ma.cmp(&b.ma)));
    chon.truncate(TOI_DA_GOI);
    let ds: Vec<DongTuongTu> = chon
        .into_iter()
        .map(|g| DongTuongTu {
            giam: g.giam().unwrap_or_default(),
            bo: bo.contains(&g.ma),
            goi: g.clone(),
        })
        .collect();
    let tinh: Vec<&DongTuongTu> = ds.iter().filter(|d| !d.bo).collect();
    let giam: Vec<f64> = tinh.iter().map(|d| d.giam).collect();
    let nhom = |ten, f: fn(i32) -> bool| {
        let g: Vec<f64> = tinh
            .iter()
            .filter(|d| d.goi.so_nha_thau.is_some_and(f))
            .map(|d| d.giam)
            .collect();
        NhomSoNhaThau {
            ten,
            so_goi: g.len(),
            giua: trung_vi(g),
        }
    };
    TuongTu {
        so_tinh: giam.len(),
        p10: phan_vi(&giam, 0.1),
        p90: phan_vi(&giam, 0.9),
        giua: trung_vi(giam),
        theo_so_nha_thau: vec![
            nhom("1 nhà thầu", |n| n == 1),
            nhom("2 nhà thầu", |n| n == 2),
            nhom("Từ 3 nhà thầu", |n| n >= 3),
        ],
        noi_rong,
        ds,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ChoThieu {
    pub ma: String,
    pub noi_dung: String,
    pub ket_luan: KetLuan,
    /// Bù bằng cách nào. Vẫn phải đối chiếu lại với hồ sơ mời thầu.
    pub cach: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct UngVien {
    #[serde(flatten)]
    pub nha_thau: DongNhaThau,
    /// Mã yêu cầu -> căn cứ cho thấy bên này bù được.
    pub bu: IndexMap<String, String>,
    /// Mã yêu cầu dữ liệu công khai không trả lời được.
    pub hoi: Vec<String>,
}

/// Thuế, báo cáo tài chính, tư cách và bảo lãnh thì từng thành viên liên danh phải tự có,
/// nên không coi là chỗ bên khác bù được. Doanh thu và nguồn lực tài chính thì cộng được.
fn cach_bu(nhom: &str, noi_dung: &str) -> &'static str {
    let t = khoa_ten(noi_dung);
    match nhom {
        "Kinh nghiệm" => "Liên danh",
        "Tài chính" if t.contains("doanh thu") || t.contains("nguồn lực") => "Liên danh",
        "Nhân sự" | "Thiết bị" => "Liên danh hoặc thuê",
        _ => "Tự làm",
    }
}

/// Chứng nhận nào trả lời yêu cầu này.
fn chung_nhan_can(noi_dung: &str) -> Option<&'static str> {
    let t = khoa_ten(noi_dung);
    if t.contains("an toàn thông tin") || t.contains("27001") {
        Some("27001")
    } else if t.contains("quản lý chất lượng") || t.contains("9001") {
        Some("9001")
    } else {
        None
    }
}

pub fn cho_thieu(bang: &[DongBang]) -> Vec<ChoThieu> {
    bang.iter()
        .filter(|d| d.kq.ket_luan != KetLuan::Dat)
        .filter_map(|d| {
            let cach = if chung_nhan_can(&d.yc.noi_dung).is_some() {
                "Liên danh"
            } else {
                cach_bu(&d.yc.nhom, &d.yc.noi_dung)
            };
            (cach != "Tự làm").then(|| ChoThieu {
                ma: d.yc.ma.clone(),
                noi_dung: d.yc.noi_dung.clone(),
                ket_luan: d.kq.ket_luan,
                cach,
            })
        })
        .collect()
}

/// Bên có thể bù chỗ mình đang thiếu. Bên đã đánh dấu là đối thủ không có trong danh sách.
pub fn doi_tac(
    x: &GoiXet,
    nt: &[DongNhaThau],
    thieu: &[ChoThieu],
    bang: &[DongBang],
) -> Vec<UngVien> {
    let nhom: HashMap<&str, &str> = bang
        .iter()
        .map(|d| (d.yc.ma.as_str(), d.yc.nhom.as_str()))
        .collect();
    let gan = viec_gan(&x.loai_viec);
    let mut kq: Vec<UngVien> = nt
        .iter()
        .filter(|n| !n.la_minh && n.danh_dau.as_deref() != Some("doi_thu"))
        .map(|n| {
            let mut bu = IndexMap::new();
            let mut hoi = vec![];
            for t in thieu {
                let can_cu = if let Some(cn) = chung_nhan_can(&t.noi_dung) {
                    n.chung_nhan
                        .iter()
                        .find(|c| c.contains(cn))
                        .map(|c| format!("Có {c}, chưa rõ hạn"))
                } else if nhom.get(t.ma.as_str()) == Some(&"Kinh nghiệm") {
                    // Lấy loại việc nêu trong yêu cầu, không nêu thì theo gói.
                    let viec = match loai_viec(&t.noi_dung) {
                        "" => gan,
                        v => viec_gan(v),
                    };
                    n.goi
                        .iter()
                        .filter(|g| viec.contains(&g.loai_viec.as_str()))
                        .max_by_key(|g| g.gia_goi)
                        .filter(|g| g.gia_goi * 2 >= x.gia_goi)
                        .map(|g| {
                            let chung = if g.nha_thau.len() > 1 {
                                ", liên danh"
                            } else {
                                ""
                            };
                            format!("Đã trúng gói {}{chung}", ty(g.gia_goi as f64))
                        })
                } else {
                    None
                };
                match can_cu {
                    Some(c) => {
                        bu.insert(t.ma.clone(), c);
                    }
                    None => hoi.push(t.ma.clone()),
                }
            }
            UngVien {
                nha_thau: n.gon(),
                bu,
                hoi,
            }
        })
        .filter(|u| {
            !u.bu.is_empty()
                || u.nha_thau.tung_lien_danh
                || u.nha_thau.danh_dau.is_some()
                || u.nha_thau.cung_viec > 0 && u.nha_thau.cung_tinh > 0
        })
        .collect();
    let khoa = |u: &UngVien| {
        let n = &u.nha_thau;
        (
            n.danh_dau.is_some(),
            u.bu.len(),
            n.tung_lien_danh,
            !x.tinh.is_empty() && n.tinh == x.tinh,
            n.cung_viec,
        )
    };
    // Sắp xếp giữ thứ tự cũ khi bằng nhau, nên kết quả không đổi giữa các lần mở.
    kq.sort_by_key(|u| std::cmp::Reverse(khoa(u)));
    kq.truncate(TOI_DA_DOI_TAC);
    kq
}

#[derive(Debug, Clone, Serialize)]
pub struct MucGia {
    pub ten: &'static str,
    pub giam: f64,
    pub gia: i64,
}

/// Các mức giá để thử phương án: đúng giá gói, giảm mức giữa, và khi cạnh tranh gắt (một phần mười gói giảm sâu nhất).
pub fn muc_gia(gia_goi: i64, t: &TuongTu) -> Vec<MucGia> {
    let muc = |ten, giam: f64| MucGia {
        ten,
        giam,
        gia: (gia_goi as f64 * (1.0 - giam)).round() as i64,
    };
    if gia_goi <= 0 {
        return vec![];
    }
    let mut kq = vec![muc("Bằng giá gói", 0.0)];
    kq.extend(t.giua.map(|g| muc("Mức giữa", g)));
    kq.extend(t.p90.map(|g| muc("Cạnh tranh gắt", g)));
    kq
}

#[derive(Debug, Clone, Serialize)]
pub struct KetQuaPhuongAn {
    #[serde(flatten)]
    pub pa: PhuongAn,
    pub ten: &'static str,
    /// Chi phí phần mình chịu, đã gồm dự phòng.
    pub chi_phi: Option<i64>,
    /// Phần giá trị hợp đồng của mình trừ chi phí của mình, theo từng mức giá.
    pub con_lai: Vec<Option<i64>>,
    /// Vì sao chưa ra số.
    pub vuong: Vec<String>,
}

pub fn ten_phuong_an(ma: &str) -> Option<&'static str> {
    Some(match ma {
        "tu_lam" => "Tự làm",
        "lien_danh" => "Liên danh",
        "thue_ngoai" => "Thuê ngoài",
        _ => return None,
    })
}

/// Tính ba phương án. Thiếu bất kỳ số nào thì không ra tổng và nói thiếu gì.
pub fn so_phuong_an(
    pa: &[PhuongAn],
    du_tru: &[DongDuTru],
    du_phong: i64,
    muc: &[MucGia],
    ngay_dong_thau: NaiveDate,
) -> Vec<KetQuaPhuongAn> {
    ["tu_lam", "lien_danh", "thue_ngoai"]
        .into_iter()
        .map(|ma| {
            let p = pa.iter().find(|p| p.ma == ma).cloned().unwrap_or(PhuongAn {
                ma: ma.into(),
                ..Default::default()
            });
            let mut vuong: Vec<String> = vec![];
            if du_tru.is_empty() {
                vuong.push("Chưa lập dự trù".into());
            }
            if ma != "tu_lam" {
                if p.doi_tac.is_empty() {
                    vuong.push("Chưa chọn đối tác".into());
                }
                if p.viec.is_empty() {
                    vuong.push("Chưa chọn hạng mục giao đi".into());
                }
            }
            if ma == "lien_danh" && p.ty_le.is_none() {
                vuong.push("Chưa có tỷ lệ chia".into());
            }
            if ma == "thue_ngoai" && !p.viec.is_empty() {
                match p.hieu_luc_den {
                    None => vuong.push("Báo giá chưa ghi hạn".into()),
                    Some(h) if h < ngay_dong_thau => {
                        vuong.push("Báo giá hết hạn trước ngày đóng thầu".into());
                    }
                    _ => {}
                }
            }
            let mut goc = 0;
            for d in du_tru {
                let h = &d.hang_muc;
                let gia = match (ma, p.viec.get(&h.ten)) {
                    ("lien_danh", Some(_)) => continue,
                    ("thue_ngoai", Some(g)) => *g,
                    _ => d.don_gia,
                };
                match gia {
                    Some(g) => goc += h.khoi_luong * g,
                    None => vuong.push(format!("Thiếu đơn giá: {}", h.ten)),
                }
            }
            for ten in p.viec.keys() {
                if !du_tru.iter().any(|d| d.hang_muc.ten == *ten) {
                    vuong.push(format!("Dự trù không còn hạng mục {ten}"));
                }
            }
            let chi_phi = vuong
                .is_empty()
                .then(|| (goc as f64 * (100 + du_phong) as f64 / 100.0).round_ties_even() as i64);
            let phan_minh = match (ma, p.ty_le) {
                ("lien_danh", Some(t)) => f64::from(100 - t) / 100.0,
                _ => 1.0,
            };
            KetQuaPhuongAn {
                ten: ten_phuong_an(ma).unwrap_or_default(),
                con_lai: muc
                    .iter()
                    .map(|m| chi_phi.map(|c| (m.gia as f64 * phan_minh).round() as i64 - c))
                    .collect(),
                chi_phi,
                vuong,
                pa: p,
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VanDe {
    pub ma: &'static str,
    pub van_de: String,
    pub can_cu: String,
    pub cau_hoi: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NhaThauCuaBen {
    pub ten: String,
    pub so_goi: usize,
    pub tien: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ben {
    pub ten: String,
    pub tinh: String,
    pub so_goi: usize,
    pub tong_trung: i64,
    pub giam_giua: Option<f64>,
    pub so_huy: usize,
    pub nha_thau: Vec<NhaThauCuaBen>,
    pub van_de: Vec<VanDe>,
    pub goi: Vec<GoiCongKhai>,
}

/// Lịch sử mua sắm của bên mời thầu, mọi lĩnh vực. Các điểm nêu ra là để hỏi, không phải kết luận.
pub fn ben_moi_thau(x: &GoiXet, tat_ca: &[GoiCongKhai]) -> Ben {
    let ben = khoa_ten(&x.ben_moi_thau);
    let mut goi: Vec<&GoiCongKhai> = tat_ca
        .iter()
        .filter(|g| khoa_ten(&g.ben_moi_thau) == ben)
        .collect();
    goi.sort_by(|a, b| b.ngay_dang.cmp(&a.ngay_dang).then(a.ma.cmp(&b.ma)));
    let co_kq: Vec<&&GoiCongKhai> = goi
        .iter()
        .filter(|g| !g.huy && !g.nha_thau.is_empty())
        .collect();
    let mut gom: IndexMap<String, NhaThauCuaBen> = IndexMap::new();
    for g in &co_kq {
        // Tiền của gói liên danh không chia được cho từng bên nên tính đủ cho mỗi bên.
        for t in &g.nha_thau {
            let n = gom.entry(khoa_ten(t)).or_insert(NhaThauCuaBen {
                ten: t.clone(),
                so_goi: 0,
                tien: 0,
            });
            n.so_goi += 1;
            n.tien += g.gia_trung.unwrap_or(0);
        }
    }
    let mut nha_thau: Vec<NhaThauCuaBen> = gom.into_values().collect();
    nha_thau.sort_by(|a, b| b.so_goi.cmp(&a.so_goi).then(b.tien.cmp(&a.tien)));

    let mut van_de = vec![];
    let huy: Vec<&&GoiCongKhai> = goi.iter().filter(|g| g.huy).collect();
    if let Some(h) = huy.first() {
        van_de.push(VanDe {
            ma: "huy",
            van_de: format!("Từng hủy {} gói", huy.len()),
            can_cu: format!(
                "Gần nhất: {}, đăng {}",
                h.ten,
                h.ngay_dang.format("%d/%m/%Y")
            ),
            cau_hoi: "Vì sao hủy, và hồ sơ mời thầu lần này đã sửa điểm đó chưa?".into(),
        });
    }
    let biet_so: Vec<i32> = co_kq.iter().filter_map(|g| g.so_nha_thau).collect();
    let mot = biet_so.iter().filter(|n| **n == 1).count();
    if biet_so.len() >= 3 && mot * 2 >= biet_so.len() {
        van_de.push(VanDe {
            ma: "it_nha_thau",
            van_de: "Thường chỉ một nhà thầu dự".into(),
            can_cu: format!("{mot} trong {} gói biết số nhà thầu", biet_so.len()),
            cau_hoi: "Yêu cầu nào trong hồ sơ mời thầu ít nhà thầu đáp ứng được?".into(),
        });
    }
    if let Some(n) = nha_thau.first()
        && co_kq.len() >= 3
        && n.so_goi * 2 >= co_kq.len()
    {
        van_de.push(VanDe {
            ma: "tap_trung",
            van_de: format!("{} trúng phần lớn gói", n.ten),
            can_cu: format!(
                "{} trong {} gói ({}). Đây chưa phải dấu hiệu sai phạm",
                n.so_goi,
                co_kq.len(),
                pt0(n.so_goi as f64 / co_kq.len() as f64)
            ),
            cau_hoi: "Có yêu cầu nào hẹp hơn mức cần thiết, nên gửi câu hỏi làm rõ không?".into(),
        });
    }
    if ben.starts_with("công ty") || ben.contains("tư vấn") {
        van_de.push(VanDe {
            ma: "tu_van",
            van_de: "Bên mời thầu có thể là đơn vị tư vấn".into(),
            can_cu: format!("Tên trong hồ sơ: {}", x.ben_moi_thau),
            cau_hoi: "Chủ đầu tư là ai, và ai trả lời câu hỏi làm rõ?".into(),
        });
    }
    if goi.is_empty() {
        van_de.push(VanDe {
            ma: "chua_co",
            van_de: "Chưa thấy gói nào trước đây".into(),
            can_cu: "Không có bên mời thầu này trong dữ liệu".into(),
            cau_hoi: "Đơn vị này đã đổi tên hoặc sáp nhập chưa?".into(),
        });
    }
    Ben {
        ten: x.ben_moi_thau.clone(),
        tinh: x.tinh.clone(),
        so_goi: goi.len(),
        tong_trung: co_kq.iter().filter_map(|g| g.gia_trung).sum(),
        giam_giua: trung_vi(co_kq.iter().filter_map(|g| g.giam()).collect()),
        so_huy: huy.len(),
        nha_thau,
        van_de,
        goi: goi.into_iter().take(TOI_DA_GOI).cloned().collect(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DoiTac {
    pub thieu: Vec<ChoThieu>,
    pub ung_vien: Vec<UngVien>,
    pub muc_gia: Vec<MucGia>,
    pub phuong_an: Vec<KetQuaPhuongAn>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThamMuu {
    pub goi: GoiXet,
    /// Ngày đăng của gói mới nhất trong dữ liệu.
    pub den_ngay: Option<NaiveDate>,
    pub doi_thu: DoiThu,
    pub tuong_tu: TuongTu,
    pub doi_tac: DoiTac,
    pub ben: Ben,
}

/// Phần của hồ sơ gói mà tham mưu cần.
pub struct HoSoXet<'a> {
    pub bang: &'a [DongBang],
    pub du_tru: &'a [DongDuTru],
    pub du_phong: i64,
}

pub fn tham_muu(x: GoiXet, k: &KhoCongKhai, hs: &HoSoXet, bo: &HashSet<String>) -> ThamMuu {
    let nt = cac_nha_thau(&x, k);
    let tuong_tu = tuong_tu(&x, &k.goi, bo);
    let thieu = cho_thieu(hs.bang);
    let muc_gia = muc_gia(x.gia_goi, &tuong_tu);
    ThamMuu {
        den_ngay: k.goi.iter().map(|g| g.ngay_dang).max(),
        doi_thu: doi_thu(&nt),
        doi_tac: DoiTac {
            ung_vien: doi_tac(&x, &nt, &thieu, hs.bang),
            phuong_an: so_phuong_an(
                &k.phuong_an,
                hs.du_tru,
                hs.du_phong,
                &muc_gia,
                x.ngay_dong_thau,
            ),
            thieu,
            muc_gia,
        },
        ben: ben_moi_thau(&x, &k.goi),
        tuong_tu,
        goi: x,
    }
}
