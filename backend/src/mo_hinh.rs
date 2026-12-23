//! Kiểu dữ liệu dùng chung. Trường nào có thể đọc thiếu thì để `None`, không đoán.
use chrono::NaiveDate;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KetLuan {
    #[serde(rename = "Đạt")]
    Dat,
    #[serde(rename = "Thiếu")]
    Thieu,
    #[serde(rename = "Cần người xem")]
    CanNguoiXem,
    #[serde(rename = "Chưa kiểm được")]
    ChuaKiemDuoc,
}

impl KetLuan {
    pub const TAT_CA: [KetLuan; 4] = [
        Self::Dat,
        Self::Thieu,
        Self::CanNguoiXem,
        Self::ChuaKiemDuoc,
    ];

    pub fn chu(self) -> &'static str {
        match self {
            Self::Dat => "Đạt",
            Self::Thieu => "Thiếu",
            Self::CanNguoiXem => "Cần người xem",
            Self::ChuaKiemDuoc => "Chưa kiểm được",
        }
    }

    /// Lớp CSS của nhãn kết luận.
    pub fn lop(self) -> &'static str {
        match self {
            Self::Dat => "dat",
            Self::Thieu => "thieu",
            Self::CanNguoiXem => "xem",
            Self::ChuaKiemDuoc => "chua",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GiayTo {
    /// Chỉ có khi đọc từ Postgres.
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub nguoi_them_id: Option<i64>,
    pub ten: String,
    #[serde(default)]
    pub loai: String,
    pub cua_ai: String,
    #[serde(default)]
    pub het_han: Option<NaiveDate>,
    #[serde(default)]
    pub ghi_chu: String,
    /// Nhân viên đã đọc và xác nhận.
    #[serde(default)]
    pub da_xem: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NhanSu {
    pub ho_ten: String,
    #[serde(default)]
    pub so_dinh_danh: Option<String>,
    pub vai_tro: Vec<String>,
    #[serde(default)]
    pub chung_chi_het_han: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ThuBaoLanh {
    #[serde(default)]
    pub ben_thu_huong: Option<String>,
    #[serde(default)]
    pub so_tien: Option<i64>,
    #[serde(default)]
    pub ngay_hieu_luc: Option<NaiveDate>,
    #[serde(default)]
    pub ngay_het_han: Option<NaiveDate>,
    /// Số tiền viết bằng chữ, chép đúng như trên thư.
    #[serde(default)]
    pub so_tien_chu: Option<String>,
    #[serde(default)]
    pub ngay_ky: Option<NaiveDate>,
    /// Ngày phát hành hồ sơ mời thầu, để so với ngày ký thư.
    #[serde(default)]
    pub ngay_phat_hanh: Option<NaiveDate>,
    /// Ba mục dưới do nhân viên trả lời, `None` là chưa rõ.
    #[serde(default)]
    pub du_cam_ket: Option<bool>,
    #[serde(default)]
    pub nguoi_ky_co_uy_quyen: Option<bool>,
    /// Công ty phải nộp gấp 3 lần vì vi phạm trước đó.
    #[serde(default)]
    pub nop_gap_ba: Option<bool>,
}

fn bay() -> i64 {
    7
}

fn chua_lam() -> String {
    "Chưa làm".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YeuCau {
    pub ma: String,
    /// "bao_lanh", "nhan_su", "han" (chỉ xét hạn giấy tờ) hoặc "khac".
    pub loai: String,
    #[serde(default)]
    pub nhom: String,
    pub noi_dung: String,
    pub trang: i64,
    pub phong: String,
    #[serde(default)]
    pub nguoi: String,
    /// Tài khoản nhận việc, `None` khi chưa giao cho tài khoản nào.
    #[serde(default)]
    pub nguoi_dung_id: Option<i64>,
    #[serde(default)]
    pub giay_to: String,
    /// Việc phải xong trước ngày đóng thầu bao nhiêu ngày.
    #[serde(default = "bay")]
    pub truoc_dong_thau: i64,
    #[serde(default = "chua_lam")]
    pub trang_thai: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GoiThau {
    pub ten: String,
    #[serde(default)]
    pub ma: String,
    pub ben_moi_thau: String,
    pub ngay_dong_thau: NaiveDate,
    pub bao_lanh_so_ngay: i64,
    pub bao_lanh_so_tien: i64,
    pub nhan_su_can: IndexMap<String, i64>,
    pub yeu_cau: Vec<YeuCau>,
}

/// Văn bản sửa đổi hồ sơ mời thầu. Trường `None` nghĩa là không đổi.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SuaDoi {
    #[serde(default)]
    pub ngay_dong_thau: Option<NaiveDate>,
    #[serde(default)]
    pub bao_lanh_so_ngay: Option<i64>,
    #[serde(default)]
    pub bao_lanh_so_tien: Option<i64>,
    #[serde(default)]
    pub nhan_su_can: Option<IndexMap<String, i64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HoSo {
    pub goi: GoiThau,
    pub sua_doi: SuaDoi,
    pub giay_to: Vec<GiayTo>,
    pub nhan_su: Vec<NhanSu>,
    pub bao_lanh: ThuBaoLanh,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KetQua {
    pub muc: String,
    pub ket_luan: KetLuan,
    pub ly_do: String,
    #[serde(default)]
    pub trong_ho_so: String,
    #[serde(default)]
    pub phai_la: String,
}

pub fn ap_dung_sua_doi(goi: &GoiThau, sd: &SuaDoi) -> GoiThau {
    let mut moi = goi.clone();
    if let Some(d) = sd.ngay_dong_thau {
        moi.ngay_dong_thau = d;
    }
    if let Some(n) = sd.bao_lanh_so_ngay {
        moi.bao_lanh_so_ngay = n;
    }
    if let Some(t) = sd.bao_lanh_so_tien {
        moi.bao_lanh_so_tien = t;
    }
    if let Some(c) = &sd.nhan_su_can {
        moi.nhan_su_can = c.clone();
    }
    moi
}

/// Serialize cả trường lẫn thuộc tính tính ra, để giao diện đọc như trường thường.
macro_rules! serialize_kem_thuoc_tinh {
    ($t:ty { $($f:ident),* $(,)? } + { $($p:ident),* $(,)? }) => {
        impl serde::Serialize for $t {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeMap;
                let mut m = s.serialize_map(None)?;
                $( m.serialize_entry(stringify!($f), &self.$f)?; )*
                $( m.serialize_entry(stringify!($p), &self.$p())?; )*
                m.end()
            }
        }
    };
}
pub(crate) use serialize_kem_thuoc_tinh;
