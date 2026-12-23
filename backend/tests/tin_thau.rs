//! API tin đấu thầu. Phần bộ nhớ luôn chạy; phần Postgres chỉ chạy khi có `TEST_DATABASE_URL`
//! và XÓA SẠCH bảng `tin_thau`, `lan_thu` trong database đó. Không gọi mạng.
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use bidproof::kho::{self, Kho};
use bidproof::thu_thap::luu;
use bidproof::thu_thap::nguon::{FeedRss, tin_tu_rss};
use bidproof::thu_thap::rss::doc_feed;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::{AppState, app};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn lay(app: &Router, url: &str) -> (StatusCode, Value) {
    let r = app
        .clone()
        .oneshot(Request::get(url).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let ma = r.status();
    let than = r.into_body().collect().await.unwrap().to_bytes();
    (ma, serde_json::from_slice(&than).unwrap())
}

#[tokio::test]
async fn bo_nho_tra_rong_hop_le() {
    let may = app(Arc::new(AppState::moi(
        Kho::bo_nho(),
        tao_dich_vu(None).unwrap(),
    )));
    let (ma, ds) = lay(&may, "/api/tin-thau?q=cầu&loai=trung_thau&so=500").await;
    assert_eq!(ma, StatusCode::OK);
    assert_eq!(ds["tong"], 0);
    assert_eq!(ds["trang"], 1);
    assert_eq!(ds["so"], 100, "so bị giới hạn ở 100");
    assert_eq!(ds["muc"], serde_json::json!([]));
    assert_eq!(ds["co_csdl"], false);

    let (ma, tk) = lay(&may, "/api/tin-thau/thong-ke").await;
    assert_eq!(ma, StatusCode::OK);
    assert_eq!(tk["tong"], 0);
    assert_eq!(tk["hom_nay"], 0);
    assert_eq!(tk["theo_loai"], serde_json::json!([]));
    assert_eq!(tk["theo_tinh"], serde_json::json!([]));
    assert_eq!(tk["theo_ngay"].as_array().unwrap().len(), 14);
    assert_eq!(tk["lan_thu_cuoi"], Value::Null);
    assert_eq!(tk["dang_thu"], false);
    assert_eq!(tk["chu_ky_giay"], 300);
    assert_eq!(tk["co_csdl"], false);
    assert_eq!(tk["tu_thu"], false);

    for sai in [
        "/api/tin-thau?loai=bua",
        "/api/tin-thau?tu=23-12-2026",
        "/api/tin-thau?trang=0",
        "/api/tin-thau?tu=2026-12-24&den=2026-12-01",
    ] {
        let (ma, loi) = lay(&may, sai).await;
        assert_eq!(ma, StatusCode::UNPROCESSABLE_ENTITY, "{sai}");
        assert!(loi["loi"].is_string());
    }
}

#[tokio::test]
async fn su_kien_la_luong_sse() {
    let may = app(Arc::new(AppState::moi(
        Kho::bo_nho(),
        tao_dich_vu(None).unwrap(),
    )));
    let r = may
        .oneshot(
            Request::get("/api/tin-thau/su-kien")
                .header(header::ACCEPT_ENCODING, "gzip, br")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers()[header::CONTENT_TYPE], "text/event-stream");
    assert!(
        r.headers().get(header::CONTENT_ENCODING).is_none(),
        "SSE không được nén, nén thì trình duyệt nhận chậm"
    );
    let mut than = r.into_body();
    let khung = tokio::time::timeout(Duration::from_secs(2), than.frame())
        .await
        .expect("phải gửi ngay khung mở đầu")
        .unwrap()
        .unwrap();
    let chu = String::from_utf8(khung.into_data().unwrap().to_vec()).unwrap();
    assert!(chu.contains("retry:"), "{chu}");
}

const FEED: &str = r#"<rss version="2.0"><channel><title>Đấu thầu</title><ttl>5</ttl>
<item><title><![CDATA[Hà Nội: Liên danh A - B trúng gói thầu 69,8 tỷ đồng xây đường]]></title>
<link>https://vi-du.test/a</link><pubDate>Wed, 23 Dec 2026 10:00:00 +07:00</pubDate>
<description><![CDATA[<p>(BĐT) - Ban QLDA vừa công bố kết quả.</p>]]></description></item>
<item><title><![CDATA[Ngày 8/1/2027, đấu giá quyền sử dụng đất tại xã Mỹ Yên, tỉnh Tây Ninh]]></title>
<link>https://vi-du.test/b</link><pubDate>Tue, 22 Dec 2026 09:00:00 +07:00</pubDate></item>
</channel></rss>"#;

#[tokio::test]
async fn postgres_luu_loc_thong_ke_va_bao() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = Kho::ket_noi(&url, 2).await.unwrap();
    kho::chay_migration(&pool).await.unwrap();
    sqlx::query("truncate tin_thau, lan_thu restart identity")
        .execute(&pool)
        .await
        .unwrap();

    let f = FeedRss {
        ma: "thu/feed",
        trang: "vi-du.test",
        chuyen_muc: "Đấu thầu",
        url: "https://vi-du.test/rss",
    };
    let tin: Vec<_> = doc_feed(FEED)
        .unwrap()
        .muc
        .into_iter()
        .map(|m| tin_tu_rss(&f, m))
        .collect();

    let mut nghe = sqlx::postgres::PgListener::connect_with(&pool)
        .await
        .unwrap();
    nghe.listen("tin_thau_moi").await.unwrap();

    let ids = luu::luu_tin(&pool, &tin).await.unwrap();
    assert_eq!(ids.len(), 2);
    assert!(
        luu::luu_tin(&pool, &tin).await.unwrap().is_empty(),
        "trùng link thì bỏ qua"
    );
    let bao = tokio::time::timeout(Duration::from_secs(5), nghe.recv())
        .await
        .unwrap()
        .unwrap();
    assert!(ids.contains(&bao.payload().parse().unwrap()));

    let st = AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    );
    let mut rx = st.thu_thap.dang_ky();
    let may = app(Arc::new(st));
    let (ma, ds) = lay(&may, "/api/tin-thau").await;
    assert_eq!(ma, StatusCode::OK);
    assert_eq!(ds["tong"], 2);
    assert_eq!(ds["co_csdl"], true);
    let dau = &ds["muc"][0];
    assert_eq!(dau["link"], "https://vi-du.test/a", "mới nhất trước");
    assert_eq!(dau["loai"], "trung_thau");
    assert_eq!(dau["tinh"], "Hà Nội");
    assert_eq!(dau["gia_tri_dong"], 69_800_000_000i64);
    assert_eq!(dau["nha_thau"], "Liên danh A - B");
    assert_eq!(dau["tom_tat"], "Ban QLDA vừa công bố kết quả.");
    assert_eq!(dau["tach_tu_dong"], true);
    assert_eq!(dau["dang_luc"], "2026-12-23T03:00:00Z");

    for (q, so) in [
        ("loai=dau_gia", 1),
        ("linh_vuc=giao_thong", 1),
        ("linh_vuc=dau_gia_dat", 1),
        ("linh_vuc=y_te", 0),
        ("tinh=T%C3%A2y%20Ninh", 1),
        ("q=LI%C3%8AN%20DANH", 1),
        ("q=100%25", 0),
        ("tu=2026-12-23", 1),
        ("den=2026-12-22", 1),
        ("tu=2026-12-22&den=2026-12-23&so=1&trang=2", 2),
    ] {
        let (_, ds) = lay(&may, &format!("/api/tin-thau?{q}")).await;
        assert_eq!(ds["tong"], so, "{q}");
    }
    let (_, ds) = lay(&may, "/api/tin-thau?so=1&trang=2").await;
    assert_eq!(ds["muc"][0]["link"], "https://vi-du.test/b");

    luu::ghi_lan_thu(
        &pool,
        &luu::LanThu {
            nguon: "thu/feed".into(),
            bat_dau: chrono::Utc::now(),
            ket_thuc: chrono::Utc::now(),
            so_doc: 2,
            so_moi: 2,
            loi: None,
        },
    )
    .await
    .unwrap();
    let (_, tk) = lay(&may, "/api/tin-thau/thong-ke").await;
    assert_eq!(tk["tong"], 2);
    assert_eq!(tk["theo_linh_vuc"].as_array().unwrap().len(), 2);
    assert_eq!(tk["theo_ngay"].as_array().unwrap().len(), 14);
    assert_eq!(tk["lan_thu_cuoi"]["so_moi"], 2);
    let theo_tinh = tk["theo_tinh"].as_array().unwrap();
    let ha_noi = theo_tinh.iter().find(|t| t["tinh"] == "Hà Nội").unwrap();
    assert_eq!(ha_noi["tong_gia_tri"], 69_800_000_000i64);
    // Máy chủ trong kiểm thử không LISTEN nên kênh SSE vẫn trống.
    assert!(matches!(
        rx.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty)
    ));
    assert_eq!(luu::tach_lai(&pool).await.unwrap(), 0);
    sqlx::query("update tin_thau set phien_ban_tach = 1, linh_vuc = 'chua_ro'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(luu::tach_lai(&pool).await.unwrap(), 2, "tin của quy tắc cũ");
    let (_, ds) = lay(&may, "/api/tin-thau?linh_vuc=giao_thong").await;
    assert_eq!(ds["tong"], 1);

    let sai = sqlx::query(
        "insert into tin_thau (nguon, tieu_de, link, dang_luc, loai) values ('x', 'x', 'x', now(), 'dat')",
    )
    .execute(&pool)
    .await;
    assert!(sai.is_err(), "loai lạ bị Postgres chặn");
}
