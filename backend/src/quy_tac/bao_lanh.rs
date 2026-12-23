//! Rà thư bảo lãnh dự thầu so với hồ sơ mời thầu.
use chrono::{Duration, NaiveDate};

use crate::dinh_dang::{dong, ngay};
use crate::mo_hinh::{GoiThau, KetLuan, KetQua, ThuBaoLanh};

pub fn han_toi_thieu(goi: &GoiThau) -> NaiveDate {
    // Ngày đóng thầu là ngày thứ 1 (khoản 32 Điều 4 Luật Đấu thầu 22/2023/QH15), nên trừ đi 1.
    goi.ngay_dong_thau + Duration::days((goi.bao_lanh_so_ngay - 1).max(0))
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn ra_bao_lanh(thu: &ThuBaoLanh, goi: &GoiThau) -> Vec<KetQua> {
    let mut kq = Vec::with_capacity(4);
    let mut ghi =
        |muc: &str, trong_thu: Option<String>, dat: bool, phai_la: String, ly_do: String| {
            let trong_thu = trong_thu.filter(|s| !s.is_empty());
            let (ket_luan, ly_do) = match &trong_thu {
                None => (
                    KetLuan::ChuaKiemDuoc,
                    "Không đọc được trong thư".to_string(),
                ),
                Some(_) if dat => (KetLuan::Dat, ly_do),
                Some(_) => (KetLuan::Thieu, ly_do),
            };
            kq.push(KetQua {
                muc: muc.into(),
                ket_luan,
                ly_do,
                trong_ho_so: trong_thu.unwrap_or_else(|| "Không đọc được".into()),
                phai_la,
            });
        };

    let ten = gon(thu.ben_thu_huong.as_deref().unwrap_or(""));
    let dung_ten = gon(&goi.ben_moi_thau);
    let khop = ten == dung_ten;
    let ly_do = if khop {
        "Khớp tên bên mời thầu".to_string()
    } else {
        format!("Thư ghi “{ten}”, hồ sơ mời thầu ghi “{dung_ten}”")
    };
    ghi(
        "Tên bên thụ hưởng",
        Some(ten.clone()),
        khop,
        dung_ten,
        ly_do,
    );

    let can_tien = goi.bao_lanh_so_tien;
    ghi(
        "Số tiền",
        thu.so_tien.map(dong),
        thu.so_tien.is_some_and(|t| t >= can_tien),
        format!("từ {}", dong(can_tien)),
        format!(
            "Thư ghi {}, cần từ {}",
            dong(thu.so_tien.unwrap_or(0)),
            dong(can_tien)
        ),
    );

    let dong_thau = goi.ngay_dong_thau;
    ghi(
        "Ngày hiệu lực",
        thu.ngay_hieu_luc.map(ngay),
        thu.ngay_hieu_luc.is_some_and(|hl| hl <= dong_thau),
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
        thu.ngay_het_han.is_some_and(|h| h >= can),
        format!("từ {}", ngay(can)),
        ly_do,
    );
    kq
}
