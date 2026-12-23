//! Chạy với Postgres thật khi có `TEST_DATABASE_URL`. Kiểm thử này XÓA SẠCH các bảng của BidProof
//! trong database đó, chỉ trỏ vào database dùng riêng cho kiểm thử, không bao giờ trỏ vào Supabase thật.
use std::time::Duration;

use bidproof::kho::{self, Kho};
use bidproof::mo_hinh::GiayTo;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::{AppState, TRANG};

#[tokio::test]
async fn postgres_cho_ket_qua_nhu_du_lieu_mau() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = Kho::ket_noi(&url, 2).await.unwrap();
    kho::chay_migration(&pool).await.unwrap();
    sqlx::query("truncate goi_thau, giay_to, nhan_su restart identity cascade")
        .execute(&pool)
        .await
        .unwrap();
    assert!(kho::nap_mau(&pool).await.unwrap(), "lần đầu phải nạp");
    assert!(!kho::nap_mau(&pool).await.unwrap(), "lần hai phải bỏ qua");

    let pg = AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    );
    let bo_nho = AppState::moi(Kho::bo_nho(), tao_dich_vu(None).unwrap());
    let ma = pg.kho.goi_mac_dinh().await.unwrap().expect("có gói mẫu");
    let mut a = (*pg.kho.nap(&ma).await.unwrap().unwrap()).clone();
    let b = bo_nho.kho.nap(&ma).await.unwrap().unwrap();
    assert!(a.ho_so.giay_to.iter().all(|g| g.id.is_some()));
    // Tệp mẫu không có id giấy tờ.
    for g in &mut a.ho_so.giay_to {
        g.id = None;
    }
    assert_eq!(
        a.ho_so, b.ho_so,
        "hồ sơ đọc từ Postgres phải giống tệp mẫu, kể cả thứ tự vai trò"
    );
    assert_eq!(a.nghien_cuu, b.nghien_cuu);
    for (url, _) in TRANG {
        for sd in [false, true] {
            let duong = format!("/{url}");
            assert_eq!(
                pg.hien(&a, &duong, sd).unwrap(),
                bo_nho.hien(&b, &duong, sd).unwrap(),
                "{duong} {sd}"
            );
        }
    }

    // Ghi thì bộ đệm phải xóa, lần nạp sau thấy ngay.
    assert!(pg.kho.dat_trang_thai(&ma, "YC-03", "Đã gửi").await.unwrap());
    assert!(
        !pg.kho
            .dat_trang_thai("KHONG-CO", "YC-03", "Đã gửi")
            .await
            .unwrap()
    );
    let sau = pg.kho.nap(&ma).await.unwrap().unwrap();
    let yc = sau
        .ho_so
        .goi
        .yeu_cau
        .iter()
        .find(|y| y.ma == "YC-03")
        .unwrap();
    assert_eq!(yc.trang_thai, "Đã gửi");

    let so_cu = pg.kho.ds_giay_to().await.unwrap().len();
    pg.kho
        .them_giay_to(GiayTo {
            id: None,
            nguoi_them_id: None,
            ten: "Bản cam kết tư cách".into(),
            loai: "Pháp lý".into(),
            cua_ai: "Công ty".into(),
            het_han: None,
            ghi_chu: "Nhập tay, chưa xác nhận".into(),
            da_xem: false,
        })
        .await
        .unwrap();
    assert_eq!(pg.kho.ds_giay_to().await.unwrap().len(), so_cu + 1);
    let html = pg
        .hien(&pg.kho.nap(&ma).await.unwrap().unwrap(), "/kho", false)
        .unwrap();
    assert!(html.contains("Bản cam kết tư cách"));

    // Trạng thái sai bị chính Postgres chặn, kể cả khi ai đó bỏ qua API.
    let sai = sqlx::query("insert into trang_thai (goi_id, khoa, gia_tri) values (1, 'x', 'Bừa')")
        .execute(&pool)
        .await;
    assert!(sai.is_err());
}
