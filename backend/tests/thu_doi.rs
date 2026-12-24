//! Sáu tình huống thử trên gói mẫu. Số mong đợi tính tay từ ngày trên giấy tờ mẫu.
use bidproof::kho::nap_ho_so_mau;
use bidproof::mo_hinh::{HoSo, SuaDoi};
use bidproof::quy_tac::thu_doi::{KetQuaSoi, Mau, kich_ban, so_sanh, soi};
use chrono::NaiveDate;

fn mau() -> (HoSo, KetQuaSoi) {
    let hs = nap_ho_so_mau();
    let k = soi(&hs, &hs.goi);
    (hs, k)
}

fn ly_do(k: &KetQuaSoi, ma: &str) -> String {
    let kb = k.kich_ban.iter().find(|x| x.ma == ma).unwrap();
    kb.doi
        .iter()
        .filter(|d| d.xau_di)
        .map(|d| format!("{}: {}", d.ten, d.ly_do_sau))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn sau_tinh_huong_tren_goi_mau() {
    let (_, k) = mau();
    assert_eq!(k.kich_ban.len(), 6);
    for (ma, chu, so_cho) in [
        ("gia_han_7", "thư thiếu 3 ngày", 3),
        ("gia_han_14", "thư thiếu 10 ngày", 3),
        ("gia_han_30", "thư thiếu 26 ngày", 3),
        ("bao_lanh_ngay", "thư thiếu 26 ngày", 1),
        ("bao_lanh_tien", "cần từ 180.000.000", 1),
        ("nhan_su", "Còn thiếu", 1),
    ] {
        let l = ly_do(&k, ma);
        assert!(l.contains(chu), "{ma}: {l}");
        assert_eq!(l.lines().count(), so_cho, "{ma}: {l}");
    }
    let hong: Vec<usize> = k.kich_ban.iter().map(|x| x.doi.len()).collect();
    assert!(hong.is_sorted_by(|a, b| a >= b), "{hong:?}");
}

#[test]
fn soi_ra_mau_va_so_ngay_chiu_duoc() {
    let (_, k) = mau();
    let vang: Vec<(&str, Option<i64>)> = k
        .diem
        .iter()
        .filter(|d| d.mau == Mau::Vang)
        .map(|d| (d.cho.ten.as_str(), d.chiu_them))
        .collect();
    assert!(vang.contains(&("Bảo lãnh: hạn", Some(4))), "{vang:?}");
    assert!(
        vang.contains(&("Chứng chỉ của Võ Thanh Sang", Some(3))),
        "{vang:?}"
    );
    assert_eq!(
        vang.iter().filter(|v| v.1 == Some(3)).count(),
        2,
        "{vang:?}"
    );
    assert!(k.diem.iter().any(|d| d.mau == Mau::Do));
    assert!(k.diem.is_sorted_by_key(|d| d.mau));
}

#[test]
fn ba_viec_chuan_bi_do_duoc_bon_tinh_huong() {
    let (_, k) = mau();
    assert_eq!(k.chuan_bi.len(), 3);
    assert_eq!(k.chuan_bi[0].giup.len(), 4);
    assert!(
        k.chuan_bi[0].ten.contains("17/06/2027"),
        "{:?}",
        k.chuan_bi[0]
    );
    assert_eq!(k.yen_sau_chuan_bi, 4);
}

#[test]
fn han_hoi_bo_cuoi_tuan() {
    // Đóng thầu thứ ba 19/01/2027: lùi thứ hai 18, thứ sáu 15, thứ năm 14.
    let (_, k) = mau();
    assert_eq!(k.han_hoi, NaiveDate::from_ymd_opt(2027, 1, 14).unwrap());
}

#[test]
fn khong_doi_thi_khong_co_dong_nao() {
    let (hs, _) = mau();
    assert!(so_sanh(&hs, &hs.goi, &SuaDoi::default()).is_empty());
}

#[test]
fn goi_moi_chua_nhap_gi_van_soi_duoc() {
    let (mut hs, _) = mau();
    hs.goi.yeu_cau.clear();
    hs.goi.nhan_su_can.clear();
    hs.goi.bao_lanh_so_ngay = 0;
    hs.goi.bao_lanh_so_tien = 0;
    assert_eq!(kich_ban(&hs, &hs.goi).len(), 3);
    assert!(soi(&hs, &hs.goi).diem.is_empty());
}
