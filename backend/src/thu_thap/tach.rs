//! Tách loại tin, tỉnh/thành, giá trị và tên nhà thầu từ tiêu đề và tóm tắt một bản tin.
//!
//! Đây là quy tắc đọc chữ, không phải dữ liệu đã xác nhận: chỗ nào không chắc thì để `None`
//! (loại thì để `Khac`). Mọi hàm ở đây thuần, không gọi mạng hay cơ sở dữ liệu.
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use super::linh_vuc::{LinhVuc, xep_linh_vuc};

/// Tăng số này khi đổi quy tắc, máy chủ tự tách lại tin cũ khi khởi động (hoặc `bidproof tach-lai`).
pub const PHIEN_BAN: i16 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiTin {
    TrungThau,
    MoiThau,
    ChiDinh,
    DauGia,
    Khac,
}

impl LoaiTin {
    pub const TAT_CA: [LoaiTin; 5] = [
        Self::TrungThau,
        Self::MoiThau,
        Self::ChiDinh,
        Self::DauGia,
        Self::Khac,
    ];

    pub fn ma(self) -> &'static str {
        match self {
            Self::TrungThau => "trung_thau",
            Self::MoiThau => "moi_thau",
            Self::ChiDinh => "chi_dinh",
            Self::DauGia => "dau_gia",
            Self::Khac => "khac",
        }
    }

    pub fn tu_ma(ma: &str) -> Option<Self> {
        Self::TAT_CA.into_iter().find(|l| l.ma() == ma)
    }
}

/// Kết quả tách một bản tin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KetQuaTach {
    pub loai: LoaiTin,
    pub linh_vuc: LinhVuc,
    pub tinh: Option<&'static str>,
    pub gia_tri_dong: Option<i64>,
    pub nha_thau: Option<String>,
}

pub fn tach(tieu_de: &str, tom_tat: &str, chuyen_muc: &str) -> KetQuaTach {
    let tieu_de = chuan_hoa(tieu_de);
    let tom_tat = chuan_hoa(tom_tat);
    let loai = tach_loai(&tieu_de, &tom_tat, &chuan_hoa(chuyen_muc));
    let nha_thau = match loai {
        LoaiTin::TrungThau | LoaiTin::ChiDinh => tach_nha_thau(&tieu_de),
        _ => None,
    };
    KetQuaTach {
        loai,
        linh_vuc: xep_linh_vuc(&tieu_de, loai),
        tinh: tach_tinh(&tieu_de, &tom_tat),
        // Bài tổng hợp, đầu tư: số trong tóm tắt thường là tổng vốn, không phải giá gói thầu.
        gia_tri_dong: tach_gia_tri(&tieu_de, if loai == LoaiTin::Khac { "" } else { &tom_tat }),
        nha_thau,
    }
}

/// NFC (một số nguồn gửi dấu tổ hợp rời), đổi khoảng trắng không ngắt thành dấu cách,
/// gộp khoảng trắng liên tiếp.
pub fn chuan_hoa(s: &str) -> String {
    let s: String = s.nfc().collect();
    s.split(|c: char| c.is_whitespace() || c == '\u{a0}')
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------- Loại tin ----------

fn co_tu(chu: &str, tu: &str) -> bool {
    tim_tu(chu, tu).next().is_some()
}

/// Vị trí `tu` trong `chu` mà hai bên không dính chữ hay số (so trên chữ thường).
pub(super) fn tim_tu<'a>(chu: &'a str, tu: &'a str) -> impl Iterator<Item = usize> + 'a {
    chu.match_indices(tu).filter_map(move |(i, _)| {
        let truoc = chu[..i].chars().next_back();
        let sau = chu[i + tu.len()..].chars().next();
        let ngoai = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        (ngoai(truoc) && ngoai(sau)).then_some(i)
    })
}

static NGAY_DAU_GIA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ngày \d{1,2}/\d{1,2}/\d{4}, (?:bán )?đấu giá").unwrap());

fn tach_loai(tieu_de: &str, tom_tat: &str, chuyen_muc: &str) -> LoaiTin {
    let t = tieu_de.to_lowercase();
    let s = tom_tat.to_lowercase();
    let than = bo_tien_to(&t);
    // Bài điểm tin, bài phân tích, tin hủy thầu hay bị loại: không thuộc loại nào.
    if ["điểm tin", "cùng đọc"].iter().any(|d| t.starts_with(d))
        || co_tu(&t, "hủy thầu")
        || co_tu(&t, "bị loại")
    {
        return LoaiTin::Khac;
    }
    if than.starts_with("chỉ định ") || co_tu(&t, "được chỉ định") {
        return LoaiTin::ChiDinh;
    }
    if ["trúng", "về tay", "có chủ", "được chọn"]
        .iter()
        .any(|d| co_tu(&t, d))
    {
        return if co_tu(&s, "chỉ định thầu") {
            LoaiTin::ChiDinh
        } else {
            LoaiTin::TrungThau
        };
    }
    const MOI: [&str; 6] = [
        "mời thầu",
        "mời quan tâm",
        "mời sơ tuyển",
        "mời chào giá",
        "gọi đầu tư",
        "tìm kiếm nhà đầu tư",
    ];
    if MOI.iter().any(|d| co_tu(&t, d)) {
        return LoaiTin::MoiThau;
    }
    let dau_gia_trong_tieu_de = tim_tu(&t, "đấu giá").any(|i| !t[..i].trim_end().ends_with("khu"));
    if chuyen_muc.to_lowercase() == "đấu giá" || NGAY_DAU_GIA.is_match(&t) || dau_gia_trong_tieu_de
    {
        return LoaiTin::DauGia;
    }
    const MOI_TOM_TAT: [&str; 4] = [
        "đang tổ chức đấu thầu",
        "đang lựa chọn nhà thầu",
        "phát hành hồ sơ mời thầu",
        "đang mời thầu",
    ];
    if MOI_TOM_TAT.iter().any(|d| co_tu(&s, d)) {
        return LoaiTin::MoiThau;
    }
    LoaiTin::Khac
}

/// Phần tiêu đề sau tiền tố địa danh "Hà Nội: ...". Không có tiền tố thì trả cả tiêu đề.
pub(super) fn bo_tien_to(t: &str) -> &str {
    match tien_to(t) {
        Some(tt) => t[tt.len() + 1..].trim_start(),
        None => t,
    }
}

/// Phần trước dấu hai chấm đầu tiên nếu nó ngắn và giống tên nơi chốn, không phải nửa câu.
fn tien_to(t: &str) -> Option<&str> {
    let i = t.find(':')?;
    let tt = &t[..i];
    let ngan = tt.chars().count() <= 60;
    let la_cau = ["trúng", "chỉ định", "về tay"]
        .iter()
        .any(|d| co_tu(&tt.to_lowercase(), d));
    (ngan && !la_cau && !tt.trim().is_empty()).then_some(tt)
}

// ---------- Tỉnh, thành ----------

/// 34 tỉnh, thành phố trực thuộc trung ương sau sắp xếp năm 2025.
pub const TINH_THANH: [&str; 34] = [
    "Hà Nội",
    "Huế",
    "Hải Phòng",
    "Đà Nẵng",
    "TP.HCM",
    "Cần Thơ",
    "Tuyên Quang",
    "Cao Bằng",
    "Lai Châu",
    "Lào Cai",
    "Thái Nguyên",
    "Điện Biên",
    "Lạng Sơn",
    "Sơn La",
    "Phú Thọ",
    "Bắc Ninh",
    "Quảng Ninh",
    "Hưng Yên",
    "Ninh Bình",
    "Thanh Hóa",
    "Nghệ An",
    "Hà Tĩnh",
    "Quảng Trị",
    "Quảng Ngãi",
    "Gia Lai",
    "Khánh Hòa",
    "Lâm Đồng",
    "Đắk Lắk",
    "Đồng Nai",
    "Tây Ninh",
    "Vĩnh Long",
    "Đồng Tháp",
    "Cà Mau",
    "An Giang",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum KieuTen {
    /// Tên đứng một mình cũng tính.
    TuDo,
    /// Tự nó đã rõ là tỉnh/thành ("TP.HCM").
    RoRang,
    /// Chỉ tính khi đứng sau "tỉnh", "TP.", "thành phố" ("Hồ Chí Minh": còn có đường Hồ Chí Minh).
    SauTienTo,
    /// Tên tỉnh cũ: chỉ tính khi đứng sau "tỉnh", vì thường trùng tên phường, xã, công ty.
    TinhCu,
}

/// (cách viết thường gặp, chữ thường; tên chuẩn; kiểu).
const TEN_GOI: &[(&str, &str, KieuTen)] = {
    use KieuTen::*;
    &[
        ("hà nội", "Hà Nội", TuDo),
        ("huế", "Huế", TuDo),
        ("thừa thiên huế", "Huế", TuDo),
        ("thừa thiên - huế", "Huế", TuDo),
        ("hải phòng", "Hải Phòng", TuDo),
        ("đà nẵng", "Đà Nẵng", TuDo),
        ("tp.hcm", "TP.HCM", RoRang),
        ("tphcm", "TP.HCM", RoRang),
        ("hcm", "TP.HCM", SauTienTo),
        ("hồ chí minh", "TP.HCM", SauTienTo),
        ("cần thơ", "Cần Thơ", TuDo),
        ("tuyên quang", "Tuyên Quang", TuDo),
        ("cao bằng", "Cao Bằng", TuDo),
        ("lai châu", "Lai Châu", TuDo),
        ("lào cai", "Lào Cai", TuDo),
        ("thái nguyên", "Thái Nguyên", TuDo),
        ("điện biên", "Điện Biên", TuDo),
        ("lạng sơn", "Lạng Sơn", TuDo),
        ("sơn la", "Sơn La", TuDo),
        ("phú thọ", "Phú Thọ", TuDo),
        ("bắc ninh", "Bắc Ninh", TuDo),
        ("quảng ninh", "Quảng Ninh", TuDo),
        ("hưng yên", "Hưng Yên", TuDo),
        ("ninh bình", "Ninh Bình", TuDo),
        ("thanh hóa", "Thanh Hóa", TuDo),
        ("thanh hoá", "Thanh Hóa", TuDo),
        ("nghệ an", "Nghệ An", TuDo),
        ("hà tĩnh", "Hà Tĩnh", TuDo),
        ("quảng trị", "Quảng Trị", TuDo),
        ("quảng ngãi", "Quảng Ngãi", TuDo),
        ("gia lai", "Gia Lai", TuDo),
        ("khánh hòa", "Khánh Hòa", TuDo),
        ("khánh hoà", "Khánh Hòa", TuDo),
        ("lâm đồng", "Lâm Đồng", TuDo),
        ("đắk lắk", "Đắk Lắk", TuDo),
        ("đắc lắc", "Đắk Lắk", TuDo),
        ("đăk lăk", "Đắk Lắk", TuDo),
        ("đồng nai", "Đồng Nai", TuDo),
        ("tây ninh", "Tây Ninh", TuDo),
        ("vĩnh long", "Vĩnh Long", TuDo),
        ("đồng tháp", "Đồng Tháp", TuDo),
        ("cà mau", "Cà Mau", TuDo),
        ("an giang", "An Giang", TuDo),
        // Tỉnh cũ đã sáp nhập năm 2025 -> tỉnh/thành mới.
        ("hà giang", "Tuyên Quang", TinhCu),
        ("yên bái", "Lào Cai", TinhCu),
        ("bắc kạn", "Thái Nguyên", TinhCu),
        ("vĩnh phúc", "Phú Thọ", TinhCu),
        ("hòa bình", "Phú Thọ", TinhCu),
        ("hoà bình", "Phú Thọ", TinhCu),
        ("bắc giang", "Bắc Ninh", TinhCu),
        ("thái bình", "Hưng Yên", TinhCu),
        ("hải dương", "Hải Phòng", TinhCu),
        ("hà nam", "Ninh Bình", TinhCu),
        ("nam định", "Ninh Bình", TinhCu),
        ("quảng bình", "Quảng Trị", TinhCu),
        ("quảng nam", "Đà Nẵng", TinhCu),
        ("kon tum", "Quảng Ngãi", TinhCu),
        ("bình định", "Gia Lai", TinhCu),
        ("phú yên", "Đắk Lắk", TinhCu),
        ("ninh thuận", "Khánh Hòa", TinhCu),
        ("đắk nông", "Lâm Đồng", TinhCu),
        ("bình thuận", "Lâm Đồng", TinhCu),
        ("bình phước", "Đồng Nai", TinhCu),
        ("bình dương", "TP.HCM", TinhCu),
        ("bà rịa - vũng tàu", "TP.HCM", TinhCu),
        ("bà rịa vũng tàu", "TP.HCM", TinhCu),
        ("long an", "Tây Ninh", TinhCu),
        ("tiền giang", "Đồng Tháp", TinhCu),
        ("bến tre", "Vĩnh Long", TinhCu),
        ("trà vinh", "Vĩnh Long", TinhCu),
        ("sóc trăng", "Cần Thơ", TinhCu),
        ("hậu giang", "Cần Thơ", TinhCu),
        ("bạc liêu", "Cà Mau", TinhCu),
        ("kiên giang", "An Giang", TinhCu),
    ]
};

/// Từ đứng trước cho biết đây là tên phường, xã, đường... trùng tên tỉnh.
const DON_VI_NHO: [&str; 16] = [
    "xã",
    "phường",
    "đường",
    "phố",
    "quận",
    "huyện",
    "thị trấn",
    "thị xã",
    "sông",
    "cầu",
    "chợ",
    "thôn",
    "ấp",
    "đảo",
    "đèo",
    "núi",
];

/// Mức chắc chắn của một lần gặp tên tỉnh.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Muc {
    /// Tên đứng một mình, có thể là tên công ty.
    Tran,
    /// "tại X".
    Tai,
    /// "tỉnh X", "TP. X", "thành phố X", "(X)", "TP.HCM".
    Ro,
}

fn ket_thuc_bang_tu(truoc: &str, tu: &str) -> bool {
    truoc.ends_with(tu)
        && truoc[..truoc.len() - tu.len()]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric())
}

/// Mọi lần gặp tên tỉnh trong `chu` (chữ thường), kèm mức chắc chắn.
fn gap_tinh(chu: &str) -> Vec<(&'static str, Muc)> {
    let mut ket_qua = Vec::new();
    for &(ten, chuan, kieu) in TEN_GOI {
        for i in tim_tu(chu, ten) {
            let truoc = chu[..i].trim_end();
            let sau = chu[i + ten.len()..].trim_start();
            let sau_tinh = ket_thuc_bang_tu(truoc, "tỉnh");
            let sau_tp = sau_tinh
                || truoc.ends_with("tp.")
                || ket_thuc_bang_tu(truoc, "tp")
                || ket_thuc_bang_tu(truoc, "thành phố");
            let muc = match kieu {
                KieuTen::RoRang => Some(Muc::Ro),
                KieuTen::SauTienTo => sau_tp.then_some(Muc::Ro),
                KieuTen::TinhCu => sau_tinh.then_some(Muc::Ro),
                KieuTen::TuDo => {
                    if sau_tp || (truoc.ends_with('(') && sau.starts_with(')')) {
                        Some(Muc::Ro)
                    } else if DON_VI_NHO.iter().any(|d| ket_thuc_bang_tu(truoc, d)) {
                        None
                    } else if ket_thuc_bang_tu(truoc, "tại") {
                        Some(Muc::Tai)
                    } else {
                        Some(Muc::Tran)
                    }
                }
            };
            if let Some(m) = muc {
                ket_qua.push((chuan, m));
            }
        }
    }
    ket_qua
}

/// Tên duy nhất trong các lần gặp đạt mức `toi_thieu`; nhiều tên khác nhau thì `Err`.
fn duy_nhat(gap: &[(&'static str, Muc)], toi_thieu: Muc) -> Result<Option<&'static str>, ()> {
    let mut ten = None;
    for &(t, m) in gap {
        if m < toi_thieu {
            continue;
        }
        match ten {
            None => ten = Some(t),
            Some(cu) if cu != t => return Err(()),
            _ => {}
        }
    }
    Ok(ten)
}

fn tach_tinh(tieu_de: &str, tom_tat: &str) -> Option<&'static str> {
    let t = tieu_de.to_lowercase();
    // 1. Tiền tố "Hà Nội: ...", "Xã Vật Lại (Hà Nội): ...": báo dùng để ghi nơi chốn.
    if let Some(tt) = tien_to(&t) {
        let gap = gap_tinh(tt);
        match duy_nhat(&gap, Muc::Tran) {
            Ok(Some(ten)) => return Some(ten),
            Ok(None) => {}
            Err(()) => return duy_nhat(&gap, Muc::Ro).ok().flatten(),
        }
    }
    // 2. Tiêu đề có tên rõ ràng ("tỉnh X", "TP. X", "(X)").
    let gap = gap_tinh(&t);
    match duy_nhat(&gap, Muc::Ro) {
        Ok(Some(ten)) => return Some(ten),
        Ok(None) => {}
        Err(()) => return None,
    }
    // 3. "tại X" hoặc tên trần: nhiều tên khác nhau ("tại Vĩnh Long và Cà Mau") thì không đoán.
    let tran = match duy_nhat(&gap, Muc::Tran) {
        Ok(ten) => ten,
        Err(()) => return None,
    };
    if let Some(ten) = tran
        && gap.iter().any(|&(_, m)| m == Muc::Tai)
    {
        return Some(ten);
    }
    // 4. Tóm tắt có tên rõ ràng, ví dụ "Ban Quản lý dự án ... (TP. Hà Nội)".
    match duy_nhat(&gap_tinh(&tom_tat.to_lowercase()), Muc::Ro) {
        Ok(Some(ten)) => Some(ten),
        Ok(None) => tran,
        Err(()) => None,
    }
}

// ---------- Giá trị ----------

static TIEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(\d{1,3}(?:\.\d{3})+|\d+)(?:,(\d+))?\s*(nghìn tỷ|ngàn tỷ|tỷ|triệu)\s*(?:đồng|vnđ|vnd)\b",
    )
    .unwrap()
});

/// Mọi số tiền (đồng) trong `chu`, theo cách viết Việt Nam: "26,546 tỷ đồng", "6.900 tỷ đồng".
pub fn doc_so_tien(chu: &str) -> Vec<i64> {
    let mut ds = Vec::new();
    for c in TIEN.captures_iter(chu) {
        let khop = c.get(0).expect("cả cụm");
        // Không bắt nửa sau của số viết kiểu khác, ví dụ "1.5 tỷ" hay "12/500 tỷ".
        if chu[..khop.start()]
            .chars()
            .next_back()
            .is_some_and(|ch| ch.is_ascii_digit() || matches!(ch, '.' | ',' | '/'))
        {
            continue;
        }
        let nguyen: i128 = match c[1].replace('.', "").parse() {
            Ok(n) => n,
            Err(_) => continue,
        };
        let don_vi: i128 = match c[3].to_lowercase().as_str() {
            "triệu" => 1_000_000,
            "tỷ" => 1_000_000_000,
            _ => 1_000_000_000_000,
        };
        let mut dong = nguyen * don_vi;
        if let Some(le) = c.get(2) {
            let le = le.as_str();
            if le.len() > 12 {
                continue;
            }
            let Ok(so) = le.parse::<i128>() else { continue };
            dong += so * don_vi / 10i128.pow(le.len() as u32);
        }
        if let Ok(v) = i64::try_from(dong) {
            ds.push(v);
        }
    }
    ds
}

/// Một số tiền duy nhất trong tiêu đề; không có thì một số duy nhất trong tóm tắt.
/// "hơn 12 tỷ", "gần 300 tỷ" lấy đúng con số được nêu.
fn tach_gia_tri(tieu_de: &str, tom_tat: &str) -> Option<i64> {
    let mot = |mut ds: Vec<i64>| {
        ds.dedup();
        (ds.len() == 1).then(|| ds[0])
    };
    let ds = doc_so_tien(tieu_de);
    if ds.is_empty() {
        mot(doc_so_tien(tom_tat))
    } else {
        mot(ds)
    }
}

// ---------- Nhà thầu ----------

static NHA_THAU: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    [
        r"(?i)^(.+?)\s+(?:đã\s+)?trúng\s+(?:thầu|gói)",
        r"(?i)^(.+?)\s+được\s+chỉ\s+định",
        r"(?i)^chỉ\s+định\s+(.+?)\s+thực\s+hiện",
        r"(?i)về\s+tay\s+(.+?)\s*$",
    ]
    .map(|r| Regex::new(r).unwrap())
});

static CHUNG_CHUNG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:(?:liên danh|nhà thầu)(?:\s+(?:\d+|hai|ba|bốn|năm|sáu|bảy|tám|chín|mười)\s+thành viên)?|(?:\d+|hai|ba|bốn|năm)\s+(?:liên danh|nhà thầu))$",
    )
    .unwrap()
});

/// Tiêu đề (đã bỏ tiền tố địa danh) sau khi cắt tên nhà thầu, để tên công ty không lẫn vào tên gói.
pub(super) fn bo_ten_nha_thau(than: &str) -> String {
    match NHA_THAU.iter().find_map(|r| r.captures(than)) {
        Some(c) => {
            let ten = c.get(1).expect("nhóm 1");
            format!("{} {}", &than[..ten.start()], &than[ten.end()..])
        }
        None => than.to_string(),
    }
}

fn tach_nha_thau(tieu_de: &str) -> Option<String> {
    let than = bo_tien_to(tieu_de);
    let ten = NHA_THAU
        .iter()
        .find_map(|r| r.captures(than).map(|c| c[1].to_string()))?;
    let ten = ten
        .trim()
        .trim_end_matches(['.', ',', ';', '?', '!'])
        .trim();
    let thap = ten.to_lowercase();
    let hop_le = (2..=150).contains(&ten.chars().count())
        && !CHUNG_CHUNG.is_match(ten)
        && !thap.contains("gói thầu")
        && !thap.contains("tỷ đồng")
        && !ten.starts_with(|c: char| c.is_ascii_digit());
    hop_le.then(|| ten.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(tieu_de: &str) -> KetQuaTach {
        tach(tieu_de, "", "Đấu thầu")
    }

    #[test]
    fn trung_thau_co_ten_tinh_va_gia() {
        let k = t(
            "Đầu tư Kinh doanh Điện lực TP.HCM trúng gói thầu cải tạo lưới điện trung thế 26,546 tỷ đồng",
        );
        assert_eq!(k.loai, LoaiTin::TrungThau);
        assert_eq!(k.tinh, Some("TP.HCM"));
        assert_eq!(k.gia_tri_dong, Some(26_546_000_000));
        assert_eq!(
            k.nha_thau.as_deref(),
            Some("Đầu tư Kinh doanh Điện lực TP.HCM")
        );
    }

    #[test]
    fn moi_thau_tinh_trong_ngoac_cua_tien_to() {
        let k = t(
            "Xã Vật Lại (Hà Nội): Mời thầu lần 2 gói chiếu sáng hơn 12 tỷ đồng, tiếp tục cuộc đua của 2 nhà thầu",
        );
        assert_eq!(k.loai, LoaiTin::MoiThau);
        assert_eq!(k.tinh, Some("Hà Nội"));
        assert_eq!(k.gia_tri_dong, Some(12_000_000_000));
        assert_eq!(k.nha_thau, None);
    }

    #[test]
    fn duoc_chi_dinh() {
        let k = t(
            "Liên danh Biển Xanh - Lộc Việt được chỉ định thực hiện gói thầu cải tạo nghĩa trang 40,49 tỷ đồng",
        );
        assert_eq!(k.loai, LoaiTin::ChiDinh);
        assert_eq!(k.gia_tri_dong, Some(40_490_000_000));
        assert_eq!(
            k.nha_thau.as_deref(),
            Some("Liên danh Biển Xanh - Lộc Việt")
        );
        assert_eq!(k.tinh, None, "không có tên tỉnh thì không đoán");
    }

    #[test]
    fn chi_dinh_sau_tien_to_tinh() {
        let k = t(
            "Quảng Trị: Chỉ định Xây dựng Tuấn Tiến thực hiện gói thầu xây dựng trường nội trú hơn 21 tỷ đồng",
        );
        assert_eq!(k.loai, LoaiTin::ChiDinh);
        assert_eq!(k.tinh, Some("Quảng Trị"));
        assert_eq!(k.nha_thau.as_deref(), Some("Xây dựng Tuấn Tiến"));
        assert_eq!(k.gia_tri_dong, Some(21_000_000_000));
    }

    #[test]
    fn dau_gia_theo_ngay() {
        let k = tach(
            "Ngày 14/01/2027, đấu giá quyền sử dụng đất và tài sản gắn liền với đất tại phường Bãi Cháy, TP. Quảng Ninh",
            "(BĐT) - Trung tâm Dịch vụ đấu giá tài sản thông báo đấu giá như sau:",
            "Đấu giá",
        );
        assert_eq!(k.loai, LoaiTin::DauGia);
        assert_eq!(k.tinh, Some("Quảng Ninh"));
        assert_eq!(k.gia_tri_dong, None);
        assert_eq!(k.nha_thau, None);
    }

    #[test]
    fn dau_gia_ten_phuong_trung_ten_tinh() {
        // "Phú Thọ Hòa" là phường của TP.HCM, không phải tỉnh Phú Thọ.
        let k = t("Ngày 31/1/2027, đấu giá quyền sử dụng đất tại phường Phú Thọ Hòa, TP.HCM");
        assert_eq!(k.loai, LoaiTin::DauGia);
        assert_eq!(k.tinh, Some("TP.HCM"));
    }

    #[test]
    fn khu_dau_gia_van_la_trung_thau() {
        let k = t(
            "Xã An Khánh: Liên danh 4 thành viên trúng gói thầu xây dựng hạ tầng kỹ thuật khu đấu giá đất 44,466 tỷ đồng",
        );
        assert_eq!(k.loai, LoaiTin::TrungThau);
        assert_eq!(
            k.nha_thau, None,
            "\"Liên danh 4 thành viên\" không phải tên"
        );
        assert_eq!(k.gia_tri_dong, Some(44_466_000_000));
    }

    #[test]
    fn tien_to_thang_ten_cong_ty() {
        let k = t(
            "Phường Tiền Phong (TP. Bắc Ninh): Công ty Vạn Thành Hà Nội trúng gói thầu xây dựng tuyến đường hơn 23 tỷ đồng",
        );
        assert_eq!(k.tinh, Some("Bắc Ninh"));
        assert_eq!(k.nha_thau.as_deref(), Some("Công ty Vạn Thành Hà Nội"));
    }

    #[test]
    fn ve_tay() {
        let k = t(
            "Gói thầu đường giao thông trục xã Liên Bão trị giá 69,206 tỷ đồng về tay Liên danh Vạn Xuân - Minh Triết",
        );
        assert_eq!(k.loai, LoaiTin::TrungThau);
        assert_eq!(
            k.nha_thau.as_deref(),
            Some("Liên danh Vạn Xuân - Minh Triết")
        );
        assert_eq!(k.gia_tri_dong, Some(69_206_000_000));
    }

    #[test]
    fn hai_tinh_thi_khong_doan() {
        let k = t(
            "Đầu tư hơn 122 tỷ đồng nâng cao khả năng chống chịu với biến đổi khí hậu tại Vĩnh Long và Cà Mau",
        );
        assert_eq!(k.tinh, None);
        assert_eq!(k.gia_tri_dong, Some(122_000_000_000));
    }

    #[test]
    fn duong_ho_chi_minh_khong_phai_tphcm() {
        let k = t("Liên danh 3 thành viên trúng gói thầu 600 tỷ đồng mở rộng đường Hồ Chí Minh");
        assert_eq!(k.tinh, None);
        assert_eq!(k.gia_tri_dong, Some(600_000_000_000));
    }

    #[test]
    fn tom_tat_bo_sung_tinh() {
        // "Hải Dương" ở đây là tên vùng biển ở Huế; chỉ tên tỉnh cũ đứng sau "tỉnh" mới tính.
        let k = tach(
            "Liên danh Lũng Lô - Long Đại Thịnh trúng gói thầu kè chắn cát bờ biển Hải Dương 49,941 tỷ đồng",
            "(BĐT) - Ban Quản lý dự án giao thông và nông nghiệp thành phố Huế vừa phê duyệt kết quả lựa chọn nhà thầu",
            "Đấu thầu",
        );
        assert_eq!(k.tinh, Some("Huế"));
        assert_eq!(
            k.nha_thau.as_deref(),
            Some("Liên danh Lũng Lô - Long Đại Thịnh")
        );
    }

    #[test]
    fn tinh_cu_sau_chu_tinh() {
        assert_eq!(
            tach_tinh("Mời thầu gói xây lắp tại tỉnh Bắc Giang", ""),
            Some("Bắc Ninh")
        );
        assert_eq!(
            tach_tinh("Trường Cao đẳng Công nghệ Việt - Hàn Bắc Giang", ""),
            None
        );
    }

    #[test]
    fn chi_dinh_trong_tom_tat() {
        let k = tach(
            "Liên danh Tân Phát trúng gói thầu 26,284 tỷ đồng",
            "(BĐT) - Ban Quản lý dự án vừa công bố kết quả chỉ định thầu Gói số 04",
            "",
        );
        assert_eq!(k.loai, LoaiTin::ChiDinh);
    }

    #[test]
    fn tin_khac_khong_lay_so_trong_tom_tat() {
        let k = tach(
            "Lào Cai: Nhiều gói thầu lớn có kết quả trong ngày mở thầu",
            "(BĐT) - Gói thầu có giá 125,019 tỷ đồng vừa có kết quả",
            "Đấu thầu",
        );
        assert_eq!(k.loai, LoaiTin::Khac);
        assert_eq!(k.gia_tri_dong, None);
        let k = tach(
            "Thái Nguyên: 182 tỷ đồng xây dựng Khu tái định cư tập trung Hồng Tiến",
            "(BĐT) - Ban Quản lý dự án phường Phổ Yên đang lựa chọn nhà thầu thực hiện Dự án, với tổng mức đầu tư 182,314 tỷ đồng",
            "Dự án đầu tư",
        );
        assert_eq!(k.loai, LoaiTin::MoiThau);
        assert_eq!(
            k.gia_tri_dong,
            Some(182_000_000_000),
            "số trong tiêu đề được ưu tiên"
        );
    }

    #[test]
    fn bai_tong_hop_la_khac() {
        assert_eq!(
            t("Cùng đọc hồ sơ mời thầu ngày 23/12/2026").loai,
            LoaiTin::Khac
        );
        assert_eq!(
            t("Điểm tin kế hoạch lựa chọn nhà thầu một số gói thầu lớn ngày 21/12/2026").loai,
            LoaiTin::Khac
        );
        assert_eq!(
            t("Hủy thầu gói nâng cấp và thoát nước đường Nguyễn Thị Quá 23,1 tỷ đồng tại xã Thái Mỹ")
                .loai,
            LoaiTin::Khac
        );
        assert_eq!(
            t("Gói thầu giao thông 327 tỷ đồng tại Ninh Bình: Vì sao Liên danh Thi Sơn - Cầu 7 Thăng Long bị loại?")
                .loai,
            LoaiTin::Khac
        );
    }

    #[test]
    fn so_tien_nhieu_cach_viet() {
        assert_eq!(doc_so_tien("26,546 tỷ đồng"), vec![26_546_000_000]);
        assert_eq!(doc_so_tien("hơn 6.900 tỷ đồng"), vec![6_900_000_000_000]);
        assert_eq!(
            doc_so_tien("gần 127 nghìn tỷ đồng"),
            vec![127_000_000_000_000]
        );
        assert_eq!(doc_so_tien("850 triệu đồng"), vec![850_000_000]);
        assert_eq!(doc_so_tien("1,5 triệu đồng"), vec![1_500_000]);
        assert_eq!(doc_so_tien("18.471,6 tỷ VNĐ"), vec![18_471_600_000_000]);
        assert!(doc_so_tien("tỷ lệ 1/500, đạt 86,9%").is_empty());
        assert!(doc_so_tien("12 tỷ USD").is_empty());
    }

    #[test]
    fn dau_to_hop_roi_van_nhan() {
        // "Hòa" viết bằng dấu tổ hợp rời (NFD) như một số mục trong RSS thật.
        let nfd: String = "Ngày 15/1/2027, đấu giá quyền sử dụng đất tại phường Hiệp Bình, TP.HCM"
            .nfd()
            .collect();
        let k = tach(&nfd, "", "Đấu giá");
        assert_eq!(k.tinh, Some("TP.HCM"));
        assert_eq!(k.loai, LoaiTin::DauGia);
    }

    #[test]
    fn du_34_tinh_va_ten_goi_tro_ve_ten_chuan() {
        let mut ds = TINH_THANH.to_vec();
        ds.sort_unstable();
        ds.dedup();
        assert_eq!(ds.len(), 34);
        for (_, chuan, _) in TEN_GOI {
            assert!(TINH_THANH.contains(chuan), "{chuan}");
        }
        for ten in TINH_THANH {
            assert!(TEN_GOI.iter().any(|(_, c, _)| *c == ten), "{ten}");
        }
    }
}
