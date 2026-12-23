//! Rà thư bảo lãnh dự thầu so với hồ sơ mời thầu.
use chrono::{Duration, NaiveDate};

use crate::dinh_dang::{doc_so_chu, dong, gon, ngay};
use crate::mo_hinh::{GoiThau, KetLuan, KetQua, ThuBaoLanh};

/// Nhà thầu đang bị áp mức bảo đảm cao vì vi phạm trước đó phải nộp gấp ngần này lần.
const LAN_KHI_VI_PHAM: i64 = 3;

pub fn han_toi_thieu(goi: &GoiThau) -> NaiveDate {
    // Ngày đóng thầu là ngày thứ 1 (khoản 32 Điều 4 Luật Đấu thầu 22/2023/QH15), nên trừ đi 1.
    goi.ngay_dong_thau + Duration::days((goi.bao_lanh_so_ngay - 1).max(0))
}

/// Mục nhân viên trả lời có hoặc không sau khi đọc thư.
fn co_khong(muc: &str, tra_loi: Option<bool>, co: &str, khong: &str, chua: &str) -> KetQua {
    let (ket_luan, chu) = match tra_loi {
        Some(true) => (KetLuan::Dat, co),
        Some(false) => (KetLuan::Thieu, khong),
        None => (KetLuan::ChuaKiemDuoc, chua),
    };
    KetQua {
        muc: muc.into(),
        ket_luan,
        ly_do: chu.into(),
        trong_ho_so: chu.into(),
        phai_la: co.into(),
    }
}

/// Bốn mục đầu giữ nguyên thứ tự: trang rà soát tô chữ trong thư theo số thứ tự mục.
pub fn ra_bao_lanh(thu: &ThuBaoLanh, goi: &GoiThau) -> Vec<KetQua> {
    let mut kq = Vec::with_capacity(8);
    let mut ghi = |muc: &str,
                   trong_thu: Option<String>,
                   ket_luan: KetLuan,
                   phai_la: String,
                   ly_do: String| {
        let trong_thu = trong_thu.filter(|s| !s.is_empty());
        let (ket_luan, ly_do) = match &trong_thu {
            None => (
                KetLuan::ChuaKiemDuoc,
                "Không đọc được trong thư".to_string(),
            ),
            Some(_) => (ket_luan, ly_do),
        };
        kq.push(KetQua {
            muc: muc.into(),
            ket_luan,
            ly_do,
            trong_ho_so: trong_thu.unwrap_or_else(|| "Không đọc được".into()),
            phai_la,
        });
    };
    let dat = |d: bool| if d { KetLuan::Dat } else { KetLuan::Thieu };

    let ten = gon(thu.ben_thu_huong.as_deref().unwrap_or(""));
    let dung_ten = gon(&goi.ben_moi_thau);
    let (ket_luan, ly_do) = if ten == dung_ten {
        (KetLuan::Dat, "Khớp tên bên mời thầu".to_string())
    } else if ten.to_lowercase() == dung_ten.to_lowercase() {
        (
            KetLuan::CanNguoiXem,
            format!("Chỉ khác chữ hoa, chữ thường với “{dung_ten}”"),
        )
    } else {
        (
            KetLuan::Thieu,
            format!("Thư ghi “{ten}”, hồ sơ mời thầu ghi “{dung_ten}”"),
        )
    };
    ghi("Tên bên thụ hưởng", Some(ten), ket_luan, dung_ten, ly_do);

    let muc_goc = goi.bao_lanh_so_tien;
    let gap = muc_goc.saturating_mul(LAN_KHI_VI_PHAM);
    let can_tien = if thu.nop_gap_ba == Some(true) {
        gap
    } else {
        muc_goc
    };
    let so_tien = thu.so_tien.unwrap_or(0);
    let (ket_luan, ly_do) = if thu.nop_gap_ba.is_none() && (can_tien..gap).contains(&so_tien) {
        (
            KetLuan::ChuaKiemDuoc,
            format!(
                "Chưa rõ công ty có phải nộp gấp {LAN_KHI_VI_PHAM} lần ({}) vì vi phạm trước đó không",
                dong(gap)
            ),
        )
    } else {
        (
            dat(so_tien >= can_tien),
            format!("Thư ghi {}, cần từ {}", dong(so_tien), dong(can_tien)),
        )
    };
    ghi(
        "Số tiền",
        thu.so_tien.map(dong),
        ket_luan,
        format!("từ {}", dong(can_tien)),
        ly_do,
    );

    let dong_thau = goi.ngay_dong_thau;
    ghi(
        "Ngày hiệu lực",
        thu.ngay_hieu_luc.map(ngay),
        dat(thu.ngay_hieu_luc.is_some_and(|hl| hl <= dong_thau)),
        format!("không muộn hơn {}", ngay(dong_thau)),
        thu.ngay_hieu_luc
            .map(|hl| format!("Hiệu lực từ {}, đóng thầu {}", ngay(hl), ngay(dong_thau)))
            .unwrap_or_default(),
    );

    let can = han_toi_thieu(goi);
    let mut ly_do = format!(
        "{} ngày, tính cả ngày đóng thầu {}, là đến {}",
        goi.bao_lanh_so_ngay,
        ngay(dong_thau),
        ngay(can)
    );
    if let Some(het) = thu.ngay_het_han.filter(|&h| h < can) {
        ly_do += &format!(", thư thiếu {} ngày", (can - het).num_days());
    }
    ghi(
        "Hạn bảo lãnh",
        thu.ngay_het_han.map(ngay),
        dat(thu.ngay_het_han.is_some_and(|h| h >= can)),
        format!("từ {}", ngay(can)),
        ly_do,
    );

    let chu = gon(thu.so_tien_chu.as_deref().unwrap_or(""));
    let (ket_luan, ly_do) = match (doc_so_chu(&chu), thu.so_tien) {
        (_, None) => (
            KetLuan::ChuaKiemDuoc,
            "Chưa có số tiền bằng số để so".into(),
        ),
        (None, _) => (
            KetLuan::CanNguoiXem,
            "Không đổi được chữ ra số, cần người so lại".into(),
        ),
        (Some(c), Some(s)) if c == s => (KetLuan::Dat, "Chữ và số khớp nhau".into()),
        (Some(c), Some(s)) => (
            KetLuan::Thieu,
            format!("Chữ ghi {}, số ghi {}", dong(c), dong(s)),
        ),
    };
    ghi(
        "Số tiền bằng chữ",
        Some(chu),
        ket_luan,
        thu.so_tien.map_or("khớp số tiền bằng số".into(), dong),
        ly_do,
    );

    let (ket_luan, phai_la, ly_do) = match (thu.ngay_phat_hanh, thu.ngay_ky) {
        (Some(ph), Some(ky)) => (
            dat(ky >= ph),
            format!("từ {}", ngay(ph)),
            format!("Ký {}, phát hành hồ sơ mời thầu {}", ngay(ky), ngay(ph)),
        ),
        (ph, _) => (
            KetLuan::ChuaKiemDuoc,
            ph.map_or("từ ngày phát hành hồ sơ mời thầu".into(), |d| {
                format!("từ {}", ngay(d))
            }),
            "Chưa có ngày phát hành hồ sơ mời thầu để so".into(),
        ),
    };
    ghi("Ngày ký", thu.ngay_ky.map(ngay), ket_luan, phai_la, ly_do);

    kq.push(co_khong(
        "Cam kết theo mẫu",
        thu.du_cam_ket,
        "Đủ cam kết",
        "Thiếu hoặc khác cam kết trong mẫu",
        "Chưa so với mẫu của hồ sơ mời thầu",
    ));
    kq.push(co_khong(
        "Người ký",
        thu.nguoi_ky_co_uy_quyen,
        "Có thẩm quyền hoặc ủy quyền",
        "Không có ủy quyền hợp lệ",
        "Chưa thấy giấy ủy quyền, cần hỏi ngân hàng",
    ));
    kq
}
