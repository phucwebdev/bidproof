//! Dự trù, báo giá và điểm nghi vấn trên dữ liệu mẫu.
use bidproof::kho::{nap_cong_khai, nap_nghien_cuu_mau};
use bidproof::quy_tac::nghien_cuu::{
    BaoGia, NghienCuu, lap_du_tru, so_bao_gia, tim_nghi_van, tong_du_tru,
};
use chrono::NaiveDate;

fn goc() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 19).unwrap()
}
fn moi() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 26).unwrap()
}

fn chon(nc: &NghienCuu, ngay: NaiveDate, hang_muc: &str) -> Option<String> {
    so_bao_gia(nc, ngay)[hang_muc]
        .iter()
        .find(|d| d.chon)
        .map(|d| d.bao_gia.doi_tac.clone())
}

fn tong(nc: &NghienCuu, ngay: NaiveDate) -> Option<i64> {
    tong_du_tru(nc, &lap_du_tru(nc, &so_bao_gia(nc, ngay)))
}

fn nghi_van(nc: &NghienCuu, ngay: NaiveDate) -> String {
    let bg = so_bao_gia(nc, ngay);
    let t = tong_du_tru(nc, &lap_du_tru(nc, &bg));
    tim_nghi_van(nc, &bg, t, &[])
        .iter()
        .map(|n| n.van_de.as_str())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn bao_gia(gom_thue: Option<bool>, thue_suat: Option<i64>) -> BaoGia {
    BaoGia {
        hang_muc: "x".into(),
        doi_tac: "y".into(),
        don_gia: 1000,
        gom_thue,
        thue_suat,
        hieu_luc_den: None,
        giao_ngay: 1,
        bao_hanh_thang: 1,
    }
}

#[test]
fn quy_doi_thue_va_khong_doan() {
    assert_eq!(bao_gia(Some(true), None).gia_gom_thue(), Some(1000));
    assert_eq!(bao_gia(Some(false), Some(8)).gia_gom_thue(), Some(1080));
    assert_eq!(bao_gia(None, None).gia_gom_thue(), None);
}

#[test]
fn doi_ngay_dong_thau_lam_bao_gia_het_han_va_du_tru_doi() {
    let nc = nap_nghien_cuu_mau();
    assert_eq!(
        chon(&nc, goc(), "Thuê máy quét A3").as_deref(),
        Some("Đối tác Mẫu 1")
    );
    assert_eq!(
        chon(&nc, moi(), "Thuê máy quét A3").as_deref(),
        Some("Đối tác Mẫu 2")
    );
    // 18 máy-tháng, chênh 14.256.000 - 13.000.000, cộng dự phòng 8%
    let chenh = tong(&nc, moi()).unwrap() - tong(&nc, goc()).unwrap();
    assert_eq!(chenh, (18.0 * 1_256_000.0 * 1.08_f64).round() as i64);
}

#[test]
fn thieu_don_gia_thi_khong_ra_tong() {
    let mut nc = nap_nghien_cuu_mau();
    nc.bao_gia.retain(|b| b.hang_muc != "Ổ lưu trữ dữ liệu");
    assert_eq!(tong(&nc, goc()), None);
    assert!(nghi_van(&nc, goc()).contains("Chưa lập được tổng dự trù"));
}

#[test]
fn neu_du_diem_nghi_van() {
    let nv = nghi_van(&nap_nghien_cuu_mau(), goc());
    for cau in [
        "mỗi trang thấp hơn",
        "Tiến độ nhanh hơn",
        "trúng phần lớn",
        "thấp hơn mức giữa 32%",
        "chưa rõ đã gồm thuế",
        "mới có 2 báo giá",
        "thiếu số trang",
    ] {
        assert!(nv.contains(cau), "thiếu “{cau}” trong: {nv}");
    }
}

#[test]
fn so_lieu_binh_thuong_thi_khong_nghi_van_oan() {
    let mut nc = nap_nghien_cuu_mau();
    nc.quy_mo.gia_goi = 11_200_000_000;
    nc.quy_mo.so_ngay = 180;
    let ten_ben = nc.ben_moi_thau.ten.clone();
    nc.goi_tuong_tu
        .retain(|g| g.so_trang.is_some() && g.ben_moi_thau != ten_ben);
    nc.ben_moi_thau.tam_ung = Some("20%".into());
    nc.ben_moi_thau.ngay_thanh_toan = Some(30);
    let mut hang_muc: Vec<String> = nc.bao_gia.iter().map(|b| b.hang_muc.clone()).collect();
    hang_muc.sort();
    hang_muc.dedup();
    let mau: Vec<BaoGia> = nc.bao_gia[..3].to_vec();
    nc.bao_gia = hang_muc
        .iter()
        .flat_map(|t| {
            mau.iter().enumerate().map(move |(i, b)| BaoGia {
                don_gia: 100,
                gom_thue: Some(true),
                hieu_luc_den: Some(moi()),
                doi_tac: i.to_string(),
                hang_muc: t.clone(),
                ..b.clone()
            })
        })
        .collect();
    assert_eq!(nghi_van(&nc, moi()), "");
}

#[test]
fn hai_noi_ban_ghi_cong_suat_lech_nhau() {
    let (nc, ck) = (nap_nghien_cuu_mau(), nap_cong_khai());
    let bg = so_bao_gia(&nc, goc());
    let lech: Vec<_> = tim_nghi_van(&nc, &bg, Some(1), &ck.may_quet)
        .into_iter()
        .filter(|n| n.van_de.contains("công suất"))
        .collect();
    assert_eq!(lech.len(), 1);
    assert!(
        lech[0].can_cu.contains("44.000") && lech[0].can_cu.contains("91.000"),
        "{}",
        lech[0].can_cu
    );
}

#[test]
fn so_lieu_that_deu_co_nguon() {
    let ck = nap_cong_khai();
    let nguon = ck
        .goi_tuong_tu
        .iter()
        .map(|x| &x.nguon)
        .chain(ck.don_gia_trang.iter().map(|x| &x.nguon))
        .chain(ck.may_quet.iter().map(|x| &x.nguon));
    assert!(nguon.into_iter().all(|n| n.starts_with("https://")));
    assert_eq!(
        ck.goi_tuong_tu
            .iter()
            .filter(|g| g.loai_gia == "trúng")
            .count(),
        4
    );
}
