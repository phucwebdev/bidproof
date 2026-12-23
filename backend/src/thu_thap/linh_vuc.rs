//! Xếp tin thầu vào một lĩnh vực từ tiêu đề.
//!
//! Quy tắc đọc chữ, không phải dữ liệu đã xác nhận. Tên nhà thầu ("Xây dựng Thủy lợi Trường Sơn")
//! và nơi chốn ("tại Bệnh viện ...") không nói lên gói thầu làm gì, nên bỏ trước khi xét.
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use super::tach::{LoaiTin, bo_ten_nha_thau, bo_tien_to, tim_tu};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinhVuc {
    SoHoa,
    Cntt,
    GiaoThong,
    TruongHoc,
    YTe,
    Dien,
    NuocMoiTruong,
    HaTangDoThi,
    XayDung,
    HangHoa,
    TuVan,
    DauGiaDat,
    DauGiaKhac,
    ChuaRo,
}

use LinhVuc::*;

impl LinhVuc {
    pub const TAT_CA: [LinhVuc; 14] = [
        SoHoa,
        Cntt,
        GiaoThong,
        TruongHoc,
        YTe,
        Dien,
        NuocMoiTruong,
        HaTangDoThi,
        XayDung,
        HangHoa,
        TuVan,
        DauGiaDat,
        DauGiaKhac,
        ChuaRo,
    ];

    pub fn ma(self) -> &'static str {
        match self {
            SoHoa => "so_hoa",
            Cntt => "cntt",
            GiaoThong => "giao_thong",
            TruongHoc => "truong_hoc",
            YTe => "y_te",
            Dien => "dien",
            NuocMoiTruong => "nuoc_moi_truong",
            HaTangDoThi => "ha_tang_do_thi",
            XayDung => "xay_dung",
            HangHoa => "hang_hoa",
            TuVan => "tu_van",
            DauGiaDat => "dau_gia_dat",
            DauGiaKhac => "dau_gia_khac",
            ChuaRo => "chua_ro",
        }
    }

    pub fn tu_ma(ma: &str) -> Option<Self> {
        Self::TAT_CA.into_iter().find(|l| l.ma() == ma)
    }
}

/// Từ chỉ rõ công trình hay hàng hóa. Nhiều từ cùng khớp thì từ đứng trước thắng.
const TU_RO: &[(LinhVuc, &[&str])] = &[
    (
        SoHoa,
        &[
            "số hóa",
            "số hoá",
            "chỉnh lý tài liệu",
            "tài liệu lưu trữ",
            "hồ sơ lưu trữ",
            "kho lưu trữ",
        ],
    ),
    (
        Cntt,
        &[
            "chuyển đổi số",
            "công nghệ thông tin",
            "cntt",
            "phần mềm",
            "cơ sở dữ liệu",
            "trung tâm dữ liệu",
            "an toàn thông tin",
            "an ninh mạng",
            "công nghệ số",
            "viễn thông",
        ],
    ),
    (
        YTe,
        &[
            "bệnh viện",
            "trung tâm y tế",
            "trạm y tế",
            "y tế",
            "thuốc",
            "vắc xin",
            "xét nghiệm",
        ],
    ),
    (
        TruongHoc,
        &[
            "trường học",
            "trường thpt",
            "trường thcs",
            "trường tiểu học",
            "trường mầm non",
            "trường nội trú",
            "trường cao đẳng",
            "trường đại học",
            "trường đào tạo",
            "trường phổ thông",
            "nhà lớp học",
            "phòng học",
            "ký túc xá",
            "giáo dục",
        ],
    ),
    (
        Dien,
        &[
            "điện gió",
            "điện mặt trời",
            "điện rác",
            "điện khí",
            "thủy điện",
            "nhiệt điện",
            "lưới điện",
            "đường dây",
            "đường điện",
            "đóng điện",
            "trạm biến áp",
            "máy biến áp",
            "quy hoạch điện",
            "chiếu sáng",
            "năng lượng",
            "lọc hóa dầu",
            "bess",
            "evn",
        ],
    ),
    (
        GiaoThong,
        &[
            "đường",
            "quốc lộ",
            "cao tốc",
            "vành đai",
            "giao thông",
            "nút giao",
            "vỉa hè",
            "mặt hẻm",
            "cầu vượt",
            "xây cầu",
            "xây dựng cầu",
            "đường sắt",
            "metro",
            "xe buýt",
            "sân bay",
            "cảng",
        ],
    ),
    (
        NuocMoiTruong,
        &[
            "thoát nước",
            "cấp nước",
            "nước sạch",
            "nước thô",
            "trạm bơm",
            "chống ngập",
            "ngập lụt",
            "thoát lũ",
            "thủy lợi",
            "kè",
            "đê",
            "nạo vét",
            "suối",
            "chất thải",
            "rác thải",
            "nước thải",
            "biến đổi khí hậu",
            "cải tạo hồ",
        ],
    ),
    (
        HaTangDoThi,
        &[
            "hạ tầng kỹ thuật",
            "htkt",
            "hạ tầng đô thị",
            "hạ tầng khu",
            "tái định cư",
            "khu đô thị",
            "khu dân cư",
            "khu công nghiệp",
            "cụm công nghiệp",
            "nhà ở",
            "logistics",
        ],
    ),
    (
        XayDung,
        &[
            "trụ sở",
            "nghĩa trang",
            "di tích",
            "sân vận động",
            "công viên",
            "nhà khách",
            "nhà văn hóa",
            "trung tâm hội nghị",
            "hội nghị apec",
        ],
    ),
    (TuVan, &["tư vấn", "kiểm toán", "thẩm định giá", "bảo hiểm"]),
];

/// Từ chung chung, chỉ xét khi không có từ nào ở trên.
const TU_CHUNG: &[(LinhVuc, &[&str])] = &[
    (
        HangHoa,
        &["mua sắm", "nội thất", "cung cấp", "vật tư", "thiết bị"],
    ),
    (XayDung, &["xây lắp", "thi công", "xây dựng", "xây mới"]),
];

const DAT: [&str; 5] = [
    "sử dụng đất",
    "lô đất",
    "thửa đất",
    "nhà ở",
    "gắn liền với đất",
];

static TAI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s(?:tại|của)\s.*$").unwrap());
/// "điểm tin", "cùng đọc hồ sơ mời thầu": bài gom nhiều gói, không có một lĩnh vực.
const BAI_GOM: [&str; 2] = ["điểm tin", "cùng đọc"];

fn dung_truoc(chu: &str, bang: &[(LinhVuc, &[&str])]) -> Option<LinhVuc> {
    bang.iter()
        .flat_map(|(lv, tu)| {
            tu.iter().filter_map(|t| {
                tim_tu(chu, t)
                    .next()
                    .map(|i| (i, usize::MAX - t.len(), *lv))
            })
        })
        .min_by_key(|&(i, dai, _)| (i, dai))
        .map(|(_, _, lv)| lv)
}

/// `tieu_de` đã chuẩn hóa bằng `tach::chuan_hoa`.
pub fn xep_linh_vuc(tieu_de: &str, loai: LoaiTin) -> LinhVuc {
    let thap = tieu_de.to_lowercase();
    if BAI_GOM.iter().any(|d| thap.starts_with(d)) {
        return ChuaRo;
    }
    if loai == LoaiTin::DauGia {
        let la_xe_hay_no = ["xe ô tô", "khoản nợ", "vốn góp", "vật tư", "phế liệu"]
            .iter()
            .any(|t| tim_tu(&thap, t).next().is_some());
        let la_dat = DAT.iter().any(|t| tim_tu(&thap, t).next().is_some());
        return if la_dat && !la_xe_hay_no {
            DauGiaDat
        } else {
            DauGiaKhac
        };
    }
    let than = bo_ten_nha_thau(bo_tien_to(tieu_de)).to_lowercase();
    let than = than.replace("mở đường cho", "");
    let chinh = TAI.replace(&than, "");
    dung_truoc(&chinh, TU_RO)
        .or_else(|| dung_truoc(&than, TU_RO))
        // Phần trước dấu hai chấm không phải lúc nào cũng là nơi chốn: "Dự án giao thông ...: ...".
        .or_else(|| dung_truoc(&thap, TU_RO))
        .or_else(|| dung_truoc(&chinh, TU_CHUNG))
        .unwrap_or(ChuaRo)
}

#[cfg(test)]
mod tests {
    use super::super::tach::tach;
    use super::*;

    fn lv(tieu_de: &str) -> LinhVuc {
        tach(tieu_de, "", "Đấu thầu").linh_vuc
    }

    #[test]
    fn theo_viec_cua_goi_khong_theo_ten_nha_thau() {
        assert_eq!(
            lv(
                "Đầu tư Kinh doanh Điện lực TP.HCM trúng gói thầu cải tạo lưới điện trung thế 26,546 tỷ đồng"
            ),
            Dien
        );
        assert_eq!(
            lv(
                "Xây lắp điện Quang Huy trúng gói thầu giao thông 136 tỷ đồng tại xã Ngãi Giao, TP.HCM"
            ),
            GiaoThong
        );
        assert_eq!(
            lv(
                "Chỉ định Xây dựng Thủy lợi Trường Sơn thực hiện gói thầu cải tạo nghĩa trang 30,406 tỷ đồng"
            ),
            XayDung
        );
        assert_eq!(
            lv(
                "Gói thầu tuyến đường điện chiếu sáng 27,353 tỷ đồng tại Thái Nguyên về tay Liên danh Giao thông A"
            ),
            Dien
        );
    }

    #[test]
    fn tu_dung_truoc_thang() {
        assert_eq!(
            lv(
                "Liên danh A trúng gói thầu xây dựng hệ thống thoát nước đường Lê Thị Siêng 27,641 tỷ đồng"
            ),
            NuocMoiTruong
        );
        assert_eq!(
            lv(
                "Tấn Sang trúng gói thầu đường giao thông, rãnh thoát nước 28,151 tỷ đồng tại xã Hạ Bằng"
            ),
            GiaoThong
        );
    }

    #[test]
    fn dau_gia_tach_dat_va_tai_san_khac() {
        assert_eq!(
            lv("Ngày 6/1/2027, đấu giá quyền sử dụng đất tại xã Dầu Tiếng, TP.HCM"),
            DauGiaDat
        );
        assert_eq!(
            lv("Ngày 8/1/2027, đấu giá xe ô tô Mazda đã qua sử dụng"),
            DauGiaKhac
        );
    }

    #[test]
    fn so_hoa_va_chua_ro() {
        assert_eq!(
            lv("EEMC trúng gói thầu cung cấp máy biến áp 104 tỷ đồng tại EVNHANOI"),
            Dien
        );
        assert_eq!(
            lv("Dự án PPP giao thông hơn 6.900 tỷ đồng tại TP.HCM: 4 doanh nghiệp chờ gọi tên"),
            GiaoThong
        );
        assert_eq!(
            lv("Mời thầu gói số hóa tài liệu lưu trữ 60 tỷ đồng tại Đắk Lắk"),
            SoHoa
        );
        assert_eq!(lv("Cùng đọc hồ sơ mời thầu ngày 23/12/2026"), ChuaRo);
        assert_eq!(
            lv("Liên danh Đức Nhì - Delta trúng gói thầu hơn 136 tỷ đồng tại Đà Nẵng"),
            ChuaRo
        );
        // "Điện Biên" là tên tỉnh, không phải ngành điện.
        assert_eq!(lv("Đổi mới giám sát đấu thầu tại Điện Biên"), ChuaRo);
    }

    #[test]
    fn ma_khong_trung() {
        for l in LinhVuc::TAT_CA {
            assert_eq!(LinhVuc::tu_ma(l.ma()), Some(l));
        }
    }
}
