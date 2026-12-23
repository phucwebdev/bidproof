//! Rà bảo lãnh, xếp nhân sự và bảng yêu cầu trên gói thầu mẫu.
use bidproof::kho::nap_ho_so_mau;
use bidproof::mo_hinh::{GoiThau, HoSo, KetLuan, NhanSu, ThuBaoLanh, ap_dung_sua_doi};
use bidproof::quy_tac::bao_lanh::{han_toi_thieu, ra_bao_lanh};
use bidproof::quy_tac::doi_chieu::bang_yeu_cau;
use bidproof::quy_tac::nhan_su::xep_nhan_su;
use chrono::NaiveDate;
use indexmap::IndexMap;

fn ngay(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

const DONG_THAU: (i32, u32, u32) = (2027, 1, 26);

fn nap(sua_doi: bool) -> (HoSo, GoiThau) {
    let hs = nap_ho_so_mau();
    let goi = if sua_doi {
        ap_dung_sua_doi(&hs.goi, &hs.sua_doi)
    } else {
        hs.goi.clone()
    };
    (hs, goi)
}

fn nguoi(ma: &str, vai_tro: &[&str], han: Option<NaiveDate>) -> NhanSu {
    NhanSu {
        ho_ten: format!("Người {ma}"),
        so_dinh_danh: Some(ma.into()),
        vai_tro: vai_tro.iter().map(|s| s.to_string()).collect(),
        chung_chi_het_han: han,
    }
}

fn can(ds: &[(&str, i64)]) -> IndexMap<String, i64> {
    ds.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

fn thu_dung(goi: &GoiThau) -> ThuBaoLanh {
    ThuBaoLanh {
        ben_thu_huong: Some(goi.ben_moi_thau.clone()),
        so_tien: Some(goi.bao_lanh_so_tien),
        ngay_hieu_luc: Some(goi.ngay_dong_thau),
        ngay_het_han: Some(han_toi_thieu(goi)),
        so_tien_chu: Some("Một trăm năm mươi triệu đồng".into()),
        ngay_ky: Some(ngay(2027, 1, 12)),
        ngay_phat_hanh: Some(ngay(2027, 1, 12)),
        du_cam_ket: Some(true),
        nguoi_ky_co_uy_quyen: Some(true),
        nop_gap_ba: Some(false),
    }
}

#[test]
fn doi_ngay_dong_thau_thi_han_bao_lanh_doi_theo() {
    let (_, goc) = nap(false);
    let (hs, moi) = nap(true);
    assert_eq!(han_toi_thieu(&goc), ngay(2027, 5, 18));
    assert_eq!(han_toi_thieu(&moi), ngay(2027, 5, 25));
    let han_goc = ra_bao_lanh(&hs.bao_lanh, &goc).swap_remove(3);
    let han_moi = ra_bao_lanh(&hs.bao_lanh, &moi).swap_remove(3);
    assert_eq!(han_goc.ket_luan, KetLuan::Dat);
    assert_eq!(han_moi.ket_luan, KetLuan::Thieu);
    assert!(han_moi.ly_do.contains("thiếu 3 ngày"), "{}", han_moi.ly_do);
}

#[test]
fn thu_bao_lanh_dung_het_thi_dat() {
    let (_, goi) = nap(true);
    assert!(
        ra_bao_lanh(&thu_dung(&goi), &goi)
            .iter()
            .all(|k| k.ket_luan == KetLuan::Dat)
    );
}

#[test]
fn thieu_du_lieu_thi_khong_bao_gio_ghi_dat() {
    let (_, goi) = nap(true);
    let xoa: [fn(&mut ThuBaoLanh); 9] = [
        |t| t.ben_thu_huong = None,
        |t| t.ngay_hieu_luc = None,
        |t| t.ngay_het_han = None,
        |t| t.so_tien_chu = None,
        |t| t.ngay_ky = None,
        |t| t.ngay_phat_hanh = None,
        |t| t.du_cam_ket = None,
        |t| t.nguoi_ky_co_uy_quyen = None,
        |t| t.nop_gap_ba = None,
    ];
    for f in xoa {
        let mut t = thu_dung(&goi);
        f(&mut t);
        let kq = ra_bao_lanh(&t, &goi);
        assert_eq!(
            kq.iter()
                .filter(|k| k.ket_luan == KetLuan::ChuaKiemDuoc)
                .count(),
            1
        );
    }
}

#[test]
fn nguoi_hai_vai_chi_duoc_tinh_mot_lan() {
    let c = can(&[("Biên mục", 1), ("Quét", 1)]);
    let (y, m, d) = DONG_THAU;
    let han = Some(ngay(2028, 1, 1));
    assert_eq!(
        xep_nhan_su(&[nguoi("1", &["Biên mục", "Quét"], han)], &c, ngay(y, m, d)).tong_thieu(),
        1
    );
    // Phải đổi chỗ người 1 sang Quét thì mới đủ.
    let du = [
        nguoi("1", &["Biên mục", "Quét"], han),
        nguoi("2", &["Biên mục"], han),
    ];
    assert_eq!(xep_nhan_su(&du, &c, ngay(y, m, d)).ket_luan, KetLuan::Dat);
}

#[test]
fn trung_so_dinh_danh_la_mot_nguoi() {
    let (y, m, d) = DONG_THAU;
    let han = Some(ngay(2028, 1, 1));
    let kq = xep_nhan_su(
        &[nguoi("1", &["Quét"], han), nguoi("1", &["Quét"], han)],
        &can(&[("Quét", 2)]),
        ngay(y, m, d),
    );
    assert_eq!(kq.ket_luan, KetLuan::Thieu);
    assert_eq!(kq.tong_thieu(), 1);
}

#[test]
fn chung_chi_het_han_va_thieu_ngay() {
    let (y, m, d) = DONG_THAU;
    let c = can(&[("Quét", 1)]);
    let het = nguoi("1", &["Quét"], Some(ngay(2027, 1, 25)));
    let chua_ro = nguoi("2", &["Quét"], None);
    assert_eq!(
        xep_nhan_su(&[het], &c, ngay(y, m, d)).ket_luan,
        KetLuan::Thieu
    );
    assert_eq!(
        xep_nhan_su(&[chua_ro], &c, ngay(y, m, d)).ket_luan,
        KetLuan::ChuaKiemDuoc
    );
}

#[test]
fn chung_nhan_het_han_khi_doi_ngay_dong_thau() {
    let kq: Vec<KetLuan> = [false, true]
        .into_iter()
        .map(|sd| {
            let (hs, goi) = nap(sd);
            bang_yeu_cau(&goi, &hs)
                .into_iter()
                .find(|(yc, _)| yc.giay_to == "Chứng nhận quản lý chất lượng")
                .unwrap()
                .1
                .ket_luan
        })
        .collect();
    assert_eq!(kq, [KetLuan::Dat, KetLuan::Thieu]);
}

#[test]
fn chi_xac_nhan_tay_moi_dat_khi_chua_co_quy_tac() {
    let (hs, goi) = nap(true);
    for (yc, k) in bang_yeu_cau(&goi, &hs) {
        if yc.loai == "khac" {
            let da_xem = hs
                .giay_to
                .iter()
                .find(|g| g.ten == yc.giay_to)
                .is_some_and(|g| g.da_xem);
            assert_eq!(k.ket_luan == KetLuan::Dat, da_xem, "{}", yc.ma);
        }
    }
}

#[test]
fn ten_ben_thu_huong_khac_hoa_thuong_thi_can_nguoi_xem() {
    let (_, goi) = nap(true);
    let ra = |ten: &str| {
        let mut t = thu_dung(&goi);
        t.ben_thu_huong = Some(ten.into());
        ra_bao_lanh(&t, &goi)[0].ket_luan
    };
    assert_eq!(ra("Trung ta\u{302}m Lưu trữ  Mẫu"), KetLuan::Dat);
    assert_eq!(ra("TRUNG TÂM LƯU TRỮ MẪU"), KetLuan::CanNguoiXem);
    assert_eq!(ra("Trung tâm Lưu Mẫu"), KetLuan::Thieu);
}

#[test]
fn mat_so_tien_thi_ca_so_lan_chu_chua_kiem_duoc() {
    let (_, goi) = nap(true);
    let mut t = thu_dung(&goi);
    t.so_tien = None;
    let kq = ra_bao_lanh(&t, &goi);
    assert_eq!(kq[1].ket_luan, KetLuan::ChuaKiemDuoc);
    assert_eq!(kq[4].ket_luan, KetLuan::ChuaKiemDuoc);
}

#[test]
fn so_dinh_danh_thua_khoang_trang_van_la_mot_nguoi() {
    let (y, m, d) = DONG_THAU;
    let han = Some(ngay(2028, 1, 1));
    let hai = [
        nguoi("MAU-001", &["Quét"], han),
        nguoi(" MAU-001 ", &["Quét"], han),
    ];
    let kq = xep_nhan_su(&hai, &can(&[("Quét", 2)]), ngay(y, m, d));
    assert_eq!(kq.tong_thieu(), 1);
    let trong = xep_nhan_su(
        &[nguoi("  ", &["Quét"], han)],
        &can(&[("Quét", 1)]),
        ngay(y, m, d),
    );
    assert_eq!(trong.ket_luan, KetLuan::ChuaKiemDuoc);
}

#[test]
fn giay_to_trung_ten_lay_ban_nhap_sau() {
    let (mut hs, goi) = nap(true);
    let ten = "Chứng nhận quản lý chất lượng";
    let ra = |hs: &HoSo| {
        bang_yeu_cau(&goi, hs)
            .into_iter()
            .find(|(yc, _)| yc.giay_to == ten)
            .unwrap()
            .1
            .ket_luan
    };
    assert_eq!(ra(&hs), KetLuan::Thieu);
    let mut moi = hs.giay_to.iter().find(|g| g.ten == ten).unwrap().clone();
    moi.ten = "chứng nhận  quản lý chất lượng".into();
    moi.het_han = Some(ngay(2030, 1, 1));
    hs.giay_to.push(moi);
    assert_eq!(ra(&hs), KetLuan::Dat);
}
