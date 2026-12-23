//! Gộp mọi trang, trước và sau văn bản sửa đổi, thành một tệp HTML để gửi xem thử.
//! Bản này không có máy chủ nên giao diện lưu trạng thái trong trình duyệt.
use std::sync::LazyLock;

use base64::Engine;
use regex::Regex;

use crate::web::{AppState, CSS, JS, LOGO, TRANG};

const MO_TA: &str = "Bản demo giao diện BidProof, công cụ rà hồ sơ dự thầu gói số hóa tài liệu. Người xem chuyển giữa các trang \
bằng thanh bên: thị trường, bên mời thầu, dự trù, báo giá, điểm cần xác minh và hồ sơ dự thầu; sửa dự trù thì tổng tính lại. Nền trắng, góc vuông, dữ liệu mẫu.";

const CHUYEN: &str = r#"
{
  let sd = "0";
  const ds = [...document.querySelectorAll(".app")];
  const hien = () => {
    const url = ds.some((a) => a.dataset.url === location.hash.slice(1)) ? location.hash.slice(1) : "thi-truong";
    for (const a of ds) { a.hidden = a.dataset.url !== url || a.dataset.sd !== sd; a.querySelector(".ben").classList.remove("mo"); }
    scrollTo(0, 0);
  };
  document.addEventListener("click", (e) => {
    const a = e.target.closest("[data-doi]");
    if (a) { e.preventDefault(); sd = a.dataset.doi; hien(); }
  });
  addEventListener("hashchange", hien);
  hien();
}
"#;

static LIEN_KET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"href="/([a-z-]+)(\?sua_doi=true)?""#).expect("regex hợp lệ"));
static API: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#" data-api="[^"]*""#).expect("regex hợp lệ"));
static GHI_LUU: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<p class="phu" data-ghi-luu>[^<]*</p>"#).expect("regex hợp lệ"));
static LOGO_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/static/logo\.svg(\?v=[0-9a-f]+)?").expect("regex hợp lệ"));

pub async fn xuat(st: &AppState) -> anyhow::Result<String> {
    let ma = st
        .kho
        .goi_mac_dinh()
        .await?
        .ok_or_else(|| anyhow::anyhow!("chưa có gói thầu"))?;
    let dl = st
        .kho
        .nap(&ma)
        .await?
        .ok_or_else(|| anyhow::anyhow!("không nạp được gói {ma}"))?;
    let mut khoi = Vec::with_capacity(TRANG.len() * 2);
    for (url, _) in TRANG {
        for sua_doi in [false, true] {
            let html = st.hien(&dl, &format!("/{url}"), sua_doi)?;
            let than = html
                .split_once("<!--khung-->")
                .and_then(|(_, r)| r.split_once("<!--het-khung-->"))
                .map(|(t, _)| t.to_string())
                .ok_or_else(|| anyhow::anyhow!("trang {url} thiếu dấu khung"))?;
            khoi.push(than);
        }
    }
    // Mỗi trang có một <main id="noi-dung">; gộp lại thì bỏ id để không trùng.
    let than = khoi
        .join("\n")
        .replace(r#" id="noi-dung" tabindex="-1""#, "");
    let than = LIEN_KET.replace_all(&than, r##"href="#$1""##).into_owned();
    let than = API.replace_all(&than, "").into_owned();
    let than = GHI_LUU
        .replace_all(
            &than,
            r#"<p class="phu">Bản demo nhập tay và chỉ lưu trong trình duyệt này.</p>"#,
        )
        .into_owned();
    let logo = format!(
        "data:image/svg+xml;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(LOGO)
    );
    let than = LOGO_URL.replace_all(&than, logo.as_str()).into_owned();
    Ok(format!(
        r#"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Demo giao diện BidProof</title>
<meta name="claude:search" content="{MO_TA}">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600&display=swap">
<style>
{CSS}</style>
</head>
<body>
{than}
<script>
{JS}{CHUYEN}</script>
</body>
</html>
"#
    ))
}
