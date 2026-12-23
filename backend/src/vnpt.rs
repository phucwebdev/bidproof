//! Khung cho ba dịch vụ VNPT AI. Phần còn lại của phần mềm chỉ gọi qua các trait này,
//! nên đổi giữa dữ liệu mẫu và API thật không phải sửa trang hay quy tắc.
use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::mo_hinh::YeuCau;

#[derive(Debug, Clone, Serialize)]
pub struct TrangChu {
    pub trang: i64,
    pub chu: String,
}

/// Chỉ giữ ba trường cần cho xếp nhân sự. Không lưu ảnh căn cước.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CanCuoc {
    pub ho_ten: Option<String>,
    pub ngay_sinh: Option<String>,
    pub so_dinh_danh: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TraLoi {
    pub noi_dung: String,
    /// Rỗng nghĩa là không có nguồn, giao diện không hiện như câu trả lời.
    pub trang: Vec<i64>,
}

pub trait SmartReader: Send + Sync {
    fn doc_chu(&self, tep: &[u8]) -> Vec<TrangChu>;
}

pub trait Ekyc: Send + Sync {
    fn doc_can_cuoc(&self, anh: &[u8]) -> CanCuoc;
}

pub trait SmartBot: Send + Sync {
    fn hoi(&self, cau_hoi: &str, yeu_cau: &[YeuCau]) -> TraLoi;
}

pub struct DichVu {
    pub smartreader: Box<dyn SmartReader>,
    pub ekyc: Box<dyn Ekyc>,
    pub smartbot: Box<dyn SmartBot>,
}

/// Chọn bản mẫu hay API thật theo biến `BIDPROOF_VNPT`.
pub fn tao_dich_vu(che_do: Option<&str>) -> anyhow::Result<DichVu> {
    match che_do.unwrap_or("mau") {
        "mau" => Ok(DichVu {
            smartreader: Box::new(SmartReaderMau),
            ekyc: Box::new(EkycMau),
            smartbot: Box::new(SmartBotMau),
        }),
        khac => anyhow::bail!(
            "BIDPROOF_VNPT={khac}: phần gọi API VNPT thật chưa được viết, xem docs/viec-can-lam.md"
        ),
    }
}

// Bản mẫu, không gọi mạng. Dùng để làm giao diện khi chưa có tài khoản API.

pub struct SmartReaderMau;

impl SmartReader for SmartReaderMau {
    fn doc_chu(&self, _tep: &[u8]) -> Vec<TrangChu> {
        vec![TrangChu {
            trang: 1,
            chu: "Chữ mẫu, không phải kết quả đọc tệp.".into(),
        }]
    }
}

pub struct EkycMau;

impl Ekyc for EkycMau {
    fn doc_can_cuoc(&self, _anh: &[u8]) -> CanCuoc {
        CanCuoc {
            ho_ten: Some("Nguyễn Văn Mẫu".into()),
            ngay_sinh: Some("01/01/1990".into()),
            so_dinh_danh: Some("MAU-000".into()),
        }
    }
}

/// Tìm dòng yêu cầu có nhiều chữ trùng với câu hỏi nhất. Không phải mô hình ngôn ngữ.
pub struct SmartBotMau;

static TU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\w{3,}").expect("regex hợp lệ"));

fn tach_tu(s: &str) -> HashSet<String> {
    TU.find_iter(&s.to_lowercase())
        .map(|m| m.as_str().to_string())
        .collect()
}

impl SmartBot for SmartBotMau {
    fn hoi(&self, cau_hoi: &str, yeu_cau: &[YeuCau]) -> TraLoi {
        let tu = tach_tu(cau_hoi);
        // Lấy dòng đầu tiên có điểm cao nhất.
        let hop = yeu_cau
            .iter()
            .map(|y| (tu.intersection(&tach_tu(&y.noi_dung)).count(), y))
            .rev()
            .max_by_key(|(diem, _)| *diem);
        match hop {
            Some((diem, y)) if diem >= 2 => TraLoi {
                noi_dung: y.noi_dung.clone(),
                trang: vec![y.trang],
            },
            _ => TraLoi {
                noi_dung: "Không tìm thấy trong bảng yêu cầu.".into(),
                trang: vec![],
            },
        }
    }
}
