//! Trang HTML, REST API và tệp tĩnh. Template và tệp tĩnh được nhúng vào binary lúc biên dịch.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use minijinja::value::Serde;
use minijinja::{AutoEscape, Environment, Output, State as TrangThaiMau, Value};
use serde::{Deserialize, Serialize};
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::dinh_dang;
use crate::kho::{DuLieuGoi, Kho, TRANG_THAI_HOP_LE, nap_cong_khai};
use crate::mo_hinh::{GiayTo, HoSo, KetLuan};
use crate::quy_tac::nghien_cuu::{CongKhai, NghienCuu};
use crate::thu_thap::{self, TrungTam};
use crate::tinh_toan::{TinhToan, tinh};
use crate::vnpt::{DichVu, TraLoi};

/// Đường dẫn trang -> tệp template.
pub const TRANG: [(&str, &str); 10] = [
    ("thi-truong", "thi_truong.html"),
    ("ben-moi-thau", "ben_moi_thau.html"),
    ("du-tru", "du_tru.html"),
    ("bao-gia", "bao_gia.html"),
    ("xac-minh", "xac_minh.html"),
    ("yeu-cau", "yeu_cau.html"),
    ("nhan-su", "nhan_su.html"),
    ("viec", "viec.html"),
    ("ra-soat", "ra_soat.html"),
    ("kho", "kho.html"),
];

const CAU_HOI_MAU: [&str; 3] = [
    "Nhân sự cần chứng chỉ gì?",
    "Bảo lãnh dự thầu yêu cầu những gì?",
    "Có được nộp hồ sơ bản giấy không?",
];

macro_rules! nhung {
    ($($ten:literal),* $(,)?) => { [$(($ten, include_str!(concat!("../templates/", $ten)))),*] };
}
const TEMPLATE: [(&str, &str); 12] = nhung!(
    "khung.html",
    "macro.html",
    "thi_truong.html",
    "ben_moi_thau.html",
    "du_tru.html",
    "bao_gia.html",
    "xac_minh.html",
    "yeu_cau.html",
    "nhan_su.html",
    "viec.html",
    "ra_soat.html",
    "kho.html",
);

pub const CSS: &str = include_str!("../static/kieu.css");
pub const JS: &str = include_str!("../static/giao_dien.js");
pub const LOGO: &str = include_str!("../static/logo.svg");

pub struct AppState {
    pub kho: Kho,
    pub ck: CongKhai,
    pub dich_vu: DichVu,
    /// Thu tin đấu thầu: kênh sự kiện SSE và trạng thái lượt thu.
    pub thu_thap: Arc<TrungTam>,
    mau: Environment<'static>,
}

fn ngay_loc(v: Value) -> String {
    match v.as_str() {
        Some(s) => {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map_or_else(|_| s.to_string(), dinh_dang::ngay)
        }
        None => String::new(),
    }
}

/// Thoát HTML như markupsafe của Jinja2: `& < > " '`. minijinja mặc định thoát thêm `/`,
/// làm mọi liên kết thành `&#x2f;...`.
fn thoat_html(
    out: &mut Output,
    state: &mut TrangThaiMau,
    value: &Value,
) -> Result<(), minijinja::Error> {
    if !matches!(state.auto_escape(), AutoEscape::Html)
        || value.is_safe()
        || value.is_undefined()
        || value.is_none()
    {
        return minijinja::escape_formatter(out, state, value);
    }
    let s = value.to_string();
    let mut tu = 0;
    for (i, c) in s.char_indices() {
        let thay = match c {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&#34;",
            '\'' => "&#39;",
            _ => continue,
        };
        out.write_str(&s[tu..i]).map_err(minijinja::Error::from)?;
        out.write_str(thay).map_err(minijinja::Error::from)?;
        tu = i + 1;
    }
    out.write_str(&s[tu..]).map_err(minijinja::Error::from)?;
    Ok(())
}

fn tao_moi_truong() -> Environment<'static> {
    let mut env = Environment::new();
    for (ten, nguon) in TEMPLATE {
        env.add_template(ten, nguon)
            .unwrap_or_else(|e| panic!("template {ten} lỗi: {e:#}"));
    }
    env.set_formatter(thoat_html);
    env.set_unknown_method_callback(minijinja_contrib::pycompat::unknown_method_callback);
    env.add_filter("ngay", ngay_loc);
    env.add_filter("so", dinh_dang::so);
    env.add_filter("ty", dinh_dang::ty);
    env.add_filter("pt", dinh_dang::pt);
    let lop: HashMap<&str, &str> = KetLuan::TAT_CA.iter().map(|k| (k.chu(), k.lop())).collect();
    env.add_global("lop", Value::from(Serde(&lop)));
    let ds: Vec<HashMap<&str, &str>> = KetLuan::TAT_CA
        .iter()
        .map(|k| HashMap::from([("chu", k.chu()), ("lop", k.lop())]))
        .collect();
    env.add_global("ket_luan_ds", Value::from(Serde(&ds)));
    // Đổi nội dung CSS hay JS thì đổi tham số này, nên trình duyệt được giữ tệp tĩnh lâu.
    let mut h = DefaultHasher::new();
    (CSS, JS, LOGO).hash(&mut h);
    env.add_global("v", format!("{:x}", h.finish() & 0xffff_ffff));
    env
}

impl AppState {
    pub fn moi(kho: Kho, dich_vu: DichVu) -> Self {
        Self {
            kho,
            ck: nap_cong_khai(),
            dich_vu,
            thu_thap: Arc::new(TrungTam::default()),
            mau: tao_moi_truong(),
        }
    }

    /// Dựng HTML một trang. `duong` là đường dẫn trang, ví dụ `/kho`.
    pub fn hien(&self, dl: &DuLieuGoi, duong: &str, sua_doi: bool) -> anyhow::Result<String> {
        let ten = TRANG
            .iter()
            .find(|(u, _)| duong.strip_prefix('/') == Some(u))
            .map(|(_, t)| *t)
            .ok_or_else(|| anyhow::anyhow!("không có trang {duong}"))?;
        let t = tinh(dl, &self.ck, sua_doi);
        let hoi_dap = if ten == "yeu_cau.html" {
            CAU_HOI_MAU
                .iter()
                .map(|c| {
                    (
                        c.to_string(),
                        self.dich_vu.smartbot.hoi(c, &dl.ho_so.goi.yeu_cau),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        let ng = NgCanh {
            t: &t,
            hs: &dl.ho_so,
            nc: &dl.nghien_cuu,
            ck: &self.ck,
            trang_thai: &dl.trang_thai,
            request: YeuCauHttp {
                url: DuongDan { path: duong },
            },
            hoi_dap,
        };
        Ok(self.mau.get_template(ten)?.render(Serde(ng))?)
    }
}

#[derive(Serialize)]
struct DuongDan<'a> {
    path: &'a str,
}

#[derive(Serialize)]
struct YeuCauHttp<'a> {
    url: DuongDan<'a>,
}

#[derive(Serialize)]
struct NgCanh<'a> {
    #[serde(flatten)]
    t: &'a TinhToan,
    hs: &'a HoSo,
    nc: &'a NghienCuu,
    ck: &'a CongKhai,
    trang_thai: &'a HashMap<String, String>,
    request: YeuCauHttp<'a>,
    hoi_dap: Vec<(String, TraLoi)>,
}

// ---------- Lỗi ----------

pub enum Loi {
    KhongCo(String),
    SaiDuLieu(String),
    MayChu(anyhow::Error),
}

impl From<anyhow::Error> for Loi {
    fn from(e: anyhow::Error) -> Self {
        Self::MayChu(e)
    }
}

impl IntoResponse for Loi {
    fn into_response(self) -> Response {
        let (ma, chu) = match self {
            Self::KhongCo(c) => (StatusCode::NOT_FOUND, c),
            Self::SaiDuLieu(c) => (StatusCode::UNPROCESSABLE_ENTITY, c),
            Self::MayChu(e) => {
                tracing::error!("{e:#}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Máy chủ gặp lỗi, thử lại sau.".into(),
                )
            }
        };
        (ma, Json(serde_json::json!({ "loi": chu }))).into_response()
    }
}

// ---------- Trang ----------

#[derive(Deserialize, Default)]
pub struct TuyChon {
    sua_doi: Option<String>,
    goi: Option<String>,
}

impl TuyChon {
    fn sua_doi(&self) -> bool {
        self.sua_doi
            .as_deref()
            .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on"))
    }
}

async fn nap_goi(st: &AppState, ma: Option<&str>) -> Result<Arc<DuLieuGoi>, Loi> {
    let ma = match ma {
        Some(m) => m.to_string(),
        None => st
            .kho
            .goi_mac_dinh()
            .await?
            .ok_or_else(|| Loi::KhongCo("Chưa có gói thầu nào".into()))?,
    };
    st.kho
        .nap(&ma)
        .await?
        .ok_or_else(|| Loi::KhongCo(format!("Không có gói thầu {ma}")))
}

async fn trang(
    State(st): State<Arc<AppState>>,
    Path(ten): Path<String>,
    Query(q): Query<TuyChon>,
) -> Result<Response, Loi> {
    if !TRANG.iter().any(|(u, _)| *u == ten) {
        return Ok((StatusCode::NOT_FOUND, Html("Không có trang này")).into_response());
    }
    let dl = nap_goi(&st, q.goi.as_deref()).await?;
    Ok(Html(st.hien(&dl, &format!("/{ten}"), q.sua_doi())?).into_response())
}

// ---------- API ----------

async fn api_ds_goi(State(st): State<Arc<AppState>>) -> Result<impl IntoResponse, Loi> {
    Ok(Json(st.kho.ds_goi().await?))
}

async fn api_goi(
    State(st): State<Arc<AppState>>,
    Path(ma): Path<String>,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    let dl = nap_goi(&st, Some(&ma)).await?;
    Ok(Json(tinh(&dl, &st.ck, q.sua_doi())))
}

/// Dữ liệu cho giao diện Next.js (`frontend/`): cùng dạng JSON với `/api/du-lieu` của bản FastAPI
/// trước đây. Mọi số liệu vẫn tính bằng quy tắc trong `quy_tac/`, frontend chỉ hiển thị.
pub fn du_lieu_frontend(dl: &DuLieuGoi, ck: &CongKhai, sua_doi: bool) -> serde_json::Value {
    let t = tinh(dl, ck, sua_doi);
    serde_json::json!({
        "sua_doi": sua_doi,
        "goi": &t.goi,
        "ngay_dong_thau_goc": dl.ho_so.goi.ngay_dong_thau,
        "van_ban_sua_doi": &dl.ho_so.sua_doi,
        "giay_to": &dl.ho_so.giay_to,
        "bao_lanh": &dl.ho_so.bao_lanh,
        "bang": &t.bang,
        "dem": &t.dem,
        "ra_soat": &t.ra_soat,
        "xep": &t.xep,
        "nc": &dl.nghien_cuu,
        "ck": ck,
        "bao_gia": &t.bao_gia,
        "du_tru": &t.du_tru,
        "tong": t.tong,
        "giua": t.giua,
        "cua_ben": &t.cua_ben,
        "nha_thau_ben": &t.nha_thau_ben,
        "nghi_van": &t.nghi_van,
        // Trạng thái người dùng đã lưu, theo khóa (mã yêu cầu hoặc điểm cần xác minh).
        "trang_thai": &dl.trang_thai,
    })
}

async fn api_du_lieu(
    State(st): State<Arc<AppState>>,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    let dl = nap_goi(&st, q.goi.as_deref()).await?;
    Ok(Json(du_lieu_frontend(&dl, &st.ck, q.sua_doi())))
}

#[derive(Serialize)]
struct HoiDap<'a> {
    cau_hoi: &'a str,
    #[serde(flatten)]
    tra_loi: TraLoi,
}

async fn api_hoi_dap(
    State(st): State<Arc<AppState>>,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    let dl = nap_goi(&st, q.goi.as_deref()).await?;
    let ds: Vec<_> = CAU_HOI_MAU
        .iter()
        .map(|c| HoiDap {
            cau_hoi: c,
            tra_loi: st.dich_vu.smartbot.hoi(c, &dl.ho_so.goi.yeu_cau),
        })
        .collect();
    Ok(Json(ds))
}

#[derive(Deserialize)]
pub struct DatTrangThai {
    khoa: String,
    gia_tri: String,
}

async fn api_trang_thai(
    State(st): State<Arc<AppState>>,
    Path(ma): Path<String>,
    Json(b): Json<DatTrangThai>,
) -> Result<StatusCode, Loi> {
    let khoa = b.khoa.trim();
    if khoa.is_empty() || khoa.chars().count() > 300 {
        return Err(Loi::SaiDuLieu("Khóa phải từ 1 đến 300 ký tự".into()));
    }
    if !TRANG_THAI_HOP_LE.contains(&b.gia_tri.as_str()) {
        return Err(Loi::SaiDuLieu(format!(
            "Trạng thái phải là một trong: {}",
            TRANG_THAI_HOP_LE.join(", ")
        )));
    }
    if st.kho.dat_trang_thai(&ma, khoa, &b.gia_tri).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Loi::KhongCo(format!("Không có gói thầu {ma}")))
    }
}

async fn api_ds_giay_to(State(st): State<Arc<AppState>>) -> Result<impl IntoResponse, Loi> {
    Ok(Json(st.kho.ds_giay_to().await?))
}

#[derive(Deserialize)]
pub struct GiayToMoi {
    ten: String,
    #[serde(default)]
    loai: String,
    cua_ai: String,
    #[serde(default)]
    het_han: Option<String>,
}

fn o_chu(ten: &str, s: &str, toi_da: usize, bat_buoc: bool) -> Result<String, Loi> {
    let s = s.trim();
    if (bat_buoc && s.is_empty()) || s.chars().count() > toi_da {
        return Err(Loi::SaiDuLieu(format!(
            "{ten} phải có{} tối đa {toi_da} ký tự",
            if bat_buoc { ", " } else { "" }
        )));
    }
    Ok(s.to_string())
}

async fn api_them_giay_to(
    State(st): State<Arc<AppState>>,
    Json(b): Json<GiayToMoi>,
) -> Result<impl IntoResponse, Loi> {
    let het_han = match b
        .het_han
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(s) => Some(
            NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .map_err(|_| Loi::SaiDuLieu("Ngày hết hạn phải dạng YYYY-MM-DD".into()))?,
        ),
    };
    let g = GiayTo {
        ten: o_chu("Tên giấy tờ", &b.ten, 80, true)?,
        loai: o_chu("Loại", &b.loai, 60, false)?,
        cua_ai: o_chu("Của ai", &b.cua_ai, 60, true)?,
        het_han,
        ghi_chu: "Nhập tay, chưa xác nhận".into(),
        da_xem: false,
    };
    Ok((StatusCode::CREATED, Json(st.kho.them_giay_to(g).await?)))
}

async fn song() -> &'static str {
    "ok"
}

async fn san_sang(State(st): State<Arc<AppState>>) -> Result<&'static str, Loi> {
    st.kho.kiem_tra().await?;
    Ok("ok")
}

// ---------- Tệp tĩnh ----------

fn tinh_tai(loai: &'static str, noi_dung: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, loai),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        noi_dung,
    )
        .into_response()
}

pub fn app(st: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/du-lieu", get(api_du_lieu))
        .route("/hoi-dap", get(api_hoi_dap))
        .route("/goi", get(api_ds_goi))
        .route("/goi/{ma}", get(api_goi))
        .route("/goi/{ma}/trang-thai", put(api_trang_thai))
        .route("/giay-to", get(api_ds_giay_to).post(api_them_giay_to))
        .route("/tin-thau", get(thu_thap::api::ds_tin))
        .route("/tin-thau/thong-ke", get(thu_thap::api::thong_ke))
        .route("/tin-thau/su-kien", get(thu_thap::api::su_kien))
        .layer(RequestBodyLimitLayer::new(16 * 1024));
    Router::new()
        .route("/", get(|| async { Redirect::to("/thi-truong") }))
        .route("/healthz", get(song))
        .route("/readyz", get(san_sang))
        .route(
            "/static/kieu.css",
            get(|| async { tinh_tai("text/css; charset=utf-8", CSS) }),
        )
        .route(
            "/static/giao_dien.js",
            get(|| async { tinh_tai("text/javascript; charset=utf-8", JS) }),
        )
        .route(
            "/static/logo.svg",
            get(|| async { tinh_tai("image/svg+xml", LOGO) }),
        )
        .route("/{trang}", get(trang))
        .nest("/api", api)
        .layer(CompressionLayer::new())
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(st)
}
