//! Mở mọi trang, gọi API và xuất bản demo, dùng dữ liệu mẫu trong bộ nhớ.
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use bidproof::kho::{Kho, nap_ho_so_mau};
use bidproof::vnpt::{SmartBot, SmartBotMau, tao_dich_vu};
use bidproof::web::{AppState, TRANG, app};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn trang_thai() -> AppState {
    AppState::moi(Kho::bo_nho(), tao_dich_vu(None).unwrap())
}

fn may() -> Router {
    app(Arc::new(trang_thai()))
}

async fn goi(
    app: &Router,
    method: &str,
    url: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, String) {
    let mut req = Request::builder().method(method).uri(url);
    let body = match body {
        Some(b) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let ma = r.status();
    (
        ma,
        String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap(),
    )
}

#[tokio::test]
async fn moi_trang_deu_mo_duoc() {
    let app = may();
    for (url, _) in TRANG {
        for (q, ngay) in [("", "19/01/2027"), ("?sua_doi=true", "26/01/2027")] {
            let (ma, html) = goi(&app, "GET", &format!("/{url}{q}"), None).await;
            assert_eq!(ma, StatusCode::OK, "/{url}{q}: {html}");
            assert!(html.contains(ngay), "/{url}{q} thiếu {ngay}");
            assert!(html.contains(r#"<div class="app""#));
        }
    }
}

#[tokio::test]
async fn trang_khong_co_va_goc() {
    let app = may();
    assert_eq!(
        goi(&app, "GET", "/khong-co", None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(goi(&app, "GET", "/", None).await.0, StatusCode::SEE_OTHER);
    assert_eq!(
        goi(&app, "GET", "/healthz", None).await,
        (StatusCode::OK, "ok".into())
    );
    assert_eq!(goi(&app, "GET", "/readyz", None).await.0, StatusCode::OK);
    let (ma, css) = goi(&app, "GET", "/static/kieu.css", None).await;
    assert_eq!(ma, StatusCode::OK);
    assert!(!css.is_empty());
}

#[tokio::test]
async fn so_lieu_tren_trang_dung_nhu_ban_python() {
    let app = may();
    let (_, html) = goi(&app, "GET", "/yeu-cau", None).await;
    assert!(
        html.contains("Trang 31"),
        "hỏi đáp mẫu phải trỏ về trang 31"
    );
    let (_, html) = goi(&app, "GET", "/ra-soat?sua_doi=true", None).await;
    assert!(html.contains("thư thiếu 4 ngày"));
    let (_, html) = goi(&app, "GET", "/nhan-su", None).await;
    assert!(html.contains("vị trí"));
    let (_, html) = goi(&app, "GET", "/du-tru", None).await;
    assert!(html.contains("4.000 đồng"), "giá gói trên mỗi trang");
}

#[tokio::test]
async fn luu_trang_thai_qua_api_va_hien_lai_tren_trang() {
    let app = may();
    let ma = nap_ho_so_mau().goi.ma;
    let url = format!("/api/goi/{ma}/trang-thai");
    let (c, _) = goi(
        &app,
        "PUT",
        &url,
        Some(serde_json::json!({"khoa": "YC-03", "gia_tri": "Đã gửi"})),
    )
    .await;
    assert_eq!(c, StatusCode::NO_CONTENT);
    let (_, html) = goi(&app, "GET", "/viec", None).await;
    assert!(
        html.contains(r#"data-phong="Đấu thầu" data-tt="Đã gửi""#),
        "trạng thái YC-03 phải là Đã gửi"
    );

    let sai = serde_json::json!({"khoa": "YC-03", "gia_tri": "Bừa"});
    assert_eq!(
        goi(&app, "PUT", &url, Some(sai)).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let khong_co = serde_json::json!({"khoa": "x", "gia_tri": "Đã gửi"});
    assert_eq!(
        goi(&app, "PUT", "/api/goi/KHONG-CO/trang-thai", Some(khong_co))
            .await
            .0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn them_giay_to_qua_api() {
    let app = may();
    let g = serde_json::json!({"ten": "Giấy phép mới", "loai": "Pháp lý", "cua_ai": "Công ty", "het_han": "2028-01-01"});
    let (c, body) = goi(&app, "POST", "/api/giay-to", Some(g)).await;
    assert_eq!(c, StatusCode::CREATED, "{body}");
    assert!(body.contains("Nhập tay, chưa xác nhận"));
    let (_, html) = goi(&app, "GET", "/kho", None).await;
    assert!(html.contains("Giấy phép mới"));

    let sai_ngay = serde_json::json!({"ten": "A", "cua_ai": "B", "het_han": "01/01/2028"});
    assert_eq!(
        goi(&app, "POST", "/api/giay-to", Some(sai_ngay)).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let thieu_ten = serde_json::json!({"ten": "  ", "cua_ai": "B"});
    assert_eq!(
        goi(&app, "POST", "/api/giay-to", Some(thieu_ten)).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn api_goi_tra_ket_qua_tinh_san() {
    let app = may();
    let (c, body) = goi(&app, "GET", "/api/goi", None).await;
    assert_eq!(c, StatusCode::OK);
    let ds: serde_json::Value = serde_json::from_str(&body).unwrap();
    let ma = ds[0]["ma"].as_str().unwrap().to_string();
    let (_, body) = goi(&app, "GET", &format!("/api/goi/{ma}?sua_doi=true"), None).await;
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["goi"]["ngay_dong_thau"], "2027-01-26");
    assert_eq!(v["ra_soat"][3]["ket_luan"], "Thiếu");
    assert!(v["nghi_van"].as_array().unwrap().len() >= 7);
}

#[test]
fn hoi_dap_co_so_trang_hoac_khong_tra_loi() {
    let yeu_cau = nap_ho_so_mau().goi.yeu_cau;
    assert_eq!(
        SmartBotMau.hoi("nhân sự cần chứng chỉ gì", &yeu_cau).trang,
        vec![31]
    );
    assert!(
        SmartBotMau
            .hoi("thời tiết hôm nay", &yeu_cau)
            .trang
            .is_empty()
    );
}

#[tokio::test]
async fn xuat_demo_khong_con_lien_ket_noi_bo() {
    let html = bidproof::xuat_demo::xuat(&trang_thai()).await.unwrap();
    assert_eq!(html.matches(r#"class="app""#).count(), 2 * TRANG.len());
    assert!(!html.contains(r#"href="/"#) && !html.contains(r#"src="/"#));
    assert!(!html.contains("data-api="), "bản demo không có máy chủ");
}

#[test]
fn api_that_chua_viet_thi_bao_ro() {
    assert!(tao_dich_vu(Some("that")).is_err());
}
