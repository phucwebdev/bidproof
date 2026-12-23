//! Kết luận từng dòng của bảng yêu cầu và danh sách việc còn thiếu.
use crate::dinh_dang::{khoa_ten, ngay};
use crate::mo_hinh::{GiayTo, GoiThau, HoSo, KetLuan, KetQua, YeuCau};
use crate::quy_tac::bao_lanh::ra_bao_lanh;
use crate::quy_tac::nhan_su::xep_nhan_su;

/// Lấy kết luận xấu nhất, nêu mọi mục chưa đạt. Không ra Đạt khi còn mục chưa kiểm được.
fn gop(ds: &[KetQua]) -> (KetLuan, String) {
    let vuong: Vec<&KetQua> = ds.iter().filter(|k| k.ket_luan != KetLuan::Dat).collect();
    if vuong.is_empty() {
        return (KetLuan::Dat, "Khớp với hồ sơ mời thầu".into());
    }
    const THU_TU: [KetLuan; 3] = [KetLuan::Thieu, KetLuan::ChuaKiemDuoc, KetLuan::CanNguoiXem];
    let xau_nhat = vuong
        .iter()
        .map(|k| k.ket_luan)
        .min_by_key(|k| THU_TU.iter().position(|t| t == k))
        .expect("có ít nhất một mục");
    let ly_do = vuong
        .iter()
        .map(|k| format!("{}: {}", k.muc, k.ly_do))
        .collect::<Vec<_>>()
        .join("; ");
    (xau_nhat, ly_do)
}

/// Giấy tờ dùng cho một yêu cầu. Trùng tên thì lấy bản nhập sau cùng, bản cũ chỉ để tra lại.
fn ban_moi_nhat<'a>(ds: &'a [GiayTo], ten: &str) -> Option<&'a GiayTo> {
    let khoa = khoa_ten(ten);
    ds.iter().rev().find(|g| khoa_ten(&g.ten) == khoa)
}

pub fn ket_luan_dong(yc: &YeuCau, goi: &GoiThau, hs: &HoSo) -> KetQua {
    let (kl, ly_do) = match yc.loai.as_str() {
        "bao_lanh" => gop(&ra_bao_lanh(&hs.bao_lanh, goi)),
        // Chưa nhập số người cần thì không được coi là đủ người.
        "nhan_su" if goi.nhan_su_can.is_empty() => (
            KetLuan::ChuaKiemDuoc,
            "Chưa nhập số người cần theo vai trò".into(),
        ),
        "nhan_su" => {
            let xep = xep_nhan_su(&hs.nhan_su, &goi.nhan_su_can, goi.ngay_dong_thau);
            let thieu = xep.tong_thieu();
            let ly_do = if thieu != 0 {
                format!("Còn thiếu {thieu} vị trí")
            } else {
                "Đủ người cho mọi vai trò".into()
            };
            (xep.ket_luan, ly_do)
        }
        loai => match ban_moi_nhat(&hs.giay_to, &yc.giay_to) {
            None => (KetLuan::Thieu, "Chưa có giấy tờ trong kho".into()),
            Some(g) if loai == "han" => match g.het_han {
                Some(het) => {
                    let con_han = het >= goi.ngay_dong_thau;
                    (
                        if con_han {
                            KetLuan::Dat
                        } else {
                            KetLuan::Thieu
                        },
                        format!(
                            "Hết hạn {}, {} ngày đóng thầu {}",
                            ngay(het),
                            if con_han { "sau" } else { "trước" },
                            ngay(goi.ngay_dong_thau)
                        ),
                    )
                }
                None => (KetLuan::ChuaKiemDuoc, "Không đọc được ngày hết hạn".into()),
            },
            Some(g) if g.da_xem => (KetLuan::Dat, "Nhân viên đã xem và xác nhận".into()),
            // Chưa có quy tắc cho loại này nên để người đọc kết luận.
            Some(g) => (
                KetLuan::CanNguoiXem,
                if g.ghi_chu.is_empty() {
                    "Đã có giấy tờ, chưa có quy tắc tự kiểm".into()
                } else {
                    g.ghi_chu.clone()
                },
            ),
        },
    };
    KetQua {
        muc: yc.noi_dung.clone(),
        ket_luan: kl,
        ly_do,
        trong_ho_so: String::new(),
        phai_la: String::new(),
    }
}

pub fn bang_yeu_cau<'a>(goi: &'a GoiThau, hs: &HoSo) -> Vec<(&'a YeuCau, KetQua)> {
    goi.yeu_cau
        .iter()
        .map(|yc| (yc, ket_luan_dong(yc, goi, hs)))
        .collect()
}
