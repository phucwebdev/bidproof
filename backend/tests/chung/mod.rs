//! Máy chủ trên Postgres thật cho các bài thử nộp giấy tờ. XÓA SẠCH bảng trong `TEST_DATABASE_URL`.
#![allow(dead_code)]
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use bidproof::kho::{self, Kho};
use bidproof::nguoi_dung;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::{AppState, app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub const MA: &str = "NOP-1";
pub const THU: &[u8] = include_bytes!("../du_lieu/thu-bao-lanh.pdf");
pub const BAN_QUET: &[u8] = include_bytes!("../du_lieu/ban-quet.pdf");

pub struct May(Router);

impl May {
    pub async fn tho(
        &self,
        ai: &str,
        method: &str,
        url: &str,
        loai: &str,
        than: Vec<u8>,
    ) -> (u16, header::HeaderMap, Vec<u8>) {
        let req = Request::builder()
            .method(method)
            .uri(url)
            .header(header::AUTHORIZATION, format!("Bearer {ai}"))
            .header(header::CONTENT_TYPE, loai)
            .body(Body::from(than))
            .unwrap();
        let r = self.0.clone().oneshot(req).await.unwrap();
        let (ma, h) = (r.status().as_u16(), r.headers().clone());
        let b = r.into_body().collect().await.unwrap().to_bytes().to_vec();
        (ma, h, b)
    }

    pub async fn lam(&self, ai: &str, method: &str, url: &str, body: Value, mong: u16) -> Value {
        let (ma, _, b) = self
            .tho(
                ai,
                method,
                url,
                "application/json",
                body.to_string().into_bytes(),
            )
            .await;
        let v = serde_json::from_slice(&b).unwrap_or(Value::Null);
        assert_eq!(ma, mong, "{method} {url} {body}: {v}");
        v
    }

    pub async fn tai(&self, ai: &str, yc: &str, ten: &str, tep: &[u8], mong: u16) -> i64 {
        let url = format!("/api/goi/{MA}/yeu-cau/{yc}/tep?ten={ten}");
        let (ma, _, b) = self
            .tho(ai, "POST", &url, "application/octet-stream", tep.to_vec())
            .await;
        assert_eq!(ma, mong, "{url}: {}", String::from_utf8_lossy(&b));
        serde_json::from_slice::<Value>(&b).unwrap()["id"]
            .as_i64()
            .unwrap_or(0)
    }

    /// Đầu giấy tờ `yc`, chờ máy đọc xong tệp.
    pub async fn giay(&self, ai: &str, yc: &str) -> Value {
        for _ in 0..200 {
            let v = self
                .lam(ai, "GET", &format!("/api/goi/{MA}/nop"), Value::Null, 200)
                .await;
            let g = v["giay_to"]
                .as_array()
                .unwrap()
                .iter()
                .find(|g| g["ma"] == yc)
                .unwrap_or_else(|| panic!("không thấy {yc}"))
                .clone();
            if g["trang_thai"] != "dang_doc" {
                return g;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{yc}: đọc mãi không xong");
    }
}

pub fn docx(doan: &[&str]) -> Vec<u8> {
    use std::io::Write;
    let than: String = doan
        .iter()
        .map(|d| format!("<w:p><w:r><w:t>{d}</w:t></w:r></w:p>"))
        .collect();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file(
        "word/document.xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    write!(
        z,
        "<w:document xmlns:w=\"w\"><w:body>{than}</w:body></w:document>"
    )
    .unwrap();
    z.finish().unwrap().into_inner()
}

/// Dữ liệu mẫu và mọi tài khoản đã đăng nhập: tên -> (mã phiên, id).
pub async fn dung() -> Option<(May, PgPool, HashMap<String, (String, i64)>)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = Kho::ket_noi(&url, 5).await.unwrap();
    kho::chay_migration(&pool).await.unwrap();
    sqlx::query("truncate goi_thau, giay_to, nhan_su, nguoi_dung restart identity cascade")
        .execute(&pool)
        .await
        .unwrap();
    kho::nap_mau(&pool).await.unwrap();
    nguoi_dung::nap_nguoi_mau(&pool).await.unwrap();
    let ds: Vec<(i64, String)> = sqlx::query_as("select id, ten_dang_nhap from nguoi_dung")
        .fetch_all(&pool)
        .await
        .unwrap();
    let cap: Vec<String> = ds
        .iter()
        .map(|d| format!("{0}:rieng-cua-{0}", d.1))
        .collect();
    nguoi_dung::dat_mat_khau(&pool, &cap.join(","))
        .await
        .unwrap();
    let st = AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    );
    let m = May(app(Arc::new(st)));
    let mut phien = HashMap::new();
    for (id, ten) in &ds {
        let v = json!({"ten_dang_nhap": ten, "mat_khau": format!("rieng-cua-{ten}")});
        let v = m.lam("", "POST", "/api/dang-nhap", v, 200).await;
        phien.insert(
            ten.clone(),
            (v["ma_phien"].as_str().unwrap().to_string(), *id),
        );
    }
    Some((m, pool, phien))
}
