//! Trang HTML, REST API và tệp tĩnh. Template và tệp tĩnh được nhúng vào binary lúc biên dịch.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use minijinja::value::Serde;
use minijinja::{AutoEscape, Environment, Output, State as TrangThaiMau, Value};
use serde::{Deserialize, Serialize};
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::dinh_dang::{self, khoa_ten};
use crate::kho::{DuLieuGoi, Kho, TRANG_THAI_HOP_LE, TomTatGoi, nap_cong_khai};
use crate::mo_hinh::{GiayTo, GoiThau, HoSo, KetLuan, SuaDoi, ap_dung_sua_doi};
use crate::nguoi_dung::{self, NguoiDung};
use crate::nop;
use crate::quy_tac::nghien_cuu::{CongKhai, NghienCuu};
use crate::quy_tac::thu_doi::{self, Diem};
use crate::quy_trinh::{self, GhiNhatKy, TIEN_TOI_DA, doc_ngay, ghi_nhat_ky, trong};
use crate::tham_muu;
use crate::thu_thap::{self, TrungTam};
use crate::thu_vien;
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
    ChuaDangNhap,
    KhongCoQuyen(String),
    XungDot(String),
    KhongCo(String),
    SaiDuLieu(String),
    MayChu(anyhow::Error),
}

impl From<anyhow::Error> for Loi {
    fn from(e: anyhow::Error) -> Self {
        // Postgres không lưu được ký tự rỗng (U+0000) trong chữ (22021) và JSON (22P05).
        // Đó là lỗi của dữ liệu gửi lên, không phải của máy chủ.
        let ma = e
            .downcast_ref::<sqlx::Error>()
            .and_then(|e| e.as_database_error())
            .and_then(|e| e.code());
        if matches!(ma.as_deref(), Some("22021" | "22P05")) {
            return Self::SaiDuLieu("Dữ liệu có ký tự không hợp lệ".into());
        }
        Self::MayChu(e)
    }
}

impl From<sqlx::Error> for Loi {
    fn from(e: sqlx::Error) -> Self {
        anyhow::Error::from(e).into()
    }
}

impl Loi {
    /// Đổi ra lỗi thường, dùng khi gọi các hàm này từ dòng lệnh.
    pub(crate) fn thuong(self) -> anyhow::Error {
        match self {
            Self::ChuaDangNhap => anyhow::anyhow!("Cần đăng nhập"),
            Self::KhongCoQuyen(c) | Self::XungDot(c) | Self::KhongCo(c) | Self::SaiDuLieu(c) => {
                anyhow::Error::msg(c)
            }
            Self::MayChu(e) => e,
        }
    }
}

impl IntoResponse for Loi {
    fn into_response(self) -> Response {
        let (ma, chu) = match self {
            Self::ChuaDangNhap => (StatusCode::UNAUTHORIZED, "Cần đăng nhập".into()),
            Self::KhongCoQuyen(c) => (StatusCode::FORBIDDEN, c),
            Self::XungDot(c) => (StatusCode::CONFLICT, c),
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
    pub fn sua_doi(&self) -> bool {
        self.sua_doi
            .as_deref()
            .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on"))
    }
}

/// Gói người này được xem: mọi gói, hoặc các gói có tên trong thành viên. Gói đã kết thúc xếp cuối.
async fn ds_goi_cua(st: &AppState, nd: &NguoiDung) -> Result<Vec<TomTatGoi>, Loi> {
    let Some(pool) = st.kho.pool() else {
        return Ok(st.kho.ds_goi().await?);
    };
    Ok(sqlx::query_as(
        "select g.ma, g.ten, g.ben_moi_thau, g.linh_vuc, g.buoc, g.ngay_dong_thau from goi_thau g \
         where $1 or exists (select 1 from goi_thanh_vien t where t.goi_id = g.id and t.nguoi_dung_id = $2) \
         order by g.buoc in ('trung_thau', 'truot', 'bo'), g.tao_luc, g.id",
    )
    .bind(nd.co("xem_moi_goi"))
    .bind(nd.id)
    .fetch_all(pool)
    .await?)
}

/// Không được xem thì báo như không có gói, để không lộ mã gói của người khác.
pub async fn kiem_xem(pool: &sqlx::PgPool, nd: &NguoiDung, ma: &str) -> Result<(), Loi> {
    let duoc: bool = sqlx::query_scalar(
        "select exists(select 1 from goi_thau g where g.ma = $1 and ($2 or exists (select 1 from goi_thanh_vien t \
         where t.goi_id = g.id and t.nguoi_dung_id = $3)))",
    )
    .bind(ma)
    .bind(nd.co("xem_moi_goi"))
    .bind(nd.id)
    .fetch_one(pool)
    .await?;
    if duoc {
        Ok(())
    } else {
        Err(Loi::KhongCo(format!("Không có gói thầu {ma}")))
    }
}

pub async fn nap_goi(
    st: &AppState,
    nd: &NguoiDung,
    ma: Option<&str>,
) -> Result<Arc<DuLieuGoi>, Loi> {
    let ma = match ma {
        Some(m) => m.to_string(),
        None => ds_goi_cua(st, nd)
            .await?
            .into_iter()
            .next()
            .map(|g| g.ma)
            .ok_or_else(|| Loi::KhongCo("Chưa có gói thầu nào".into()))?,
    };
    if let Some(pool) = st.kho.pool() {
        kiem_xem(pool, nd, &ma).await?;
    }
    st.kho
        .nap(&ma)
        .await?
        .ok_or_else(|| Loi::KhongCo(format!("Không có gói thầu {ma}")))
}

async fn trang(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ten): Path<String>,
    Query(q): Query<TuyChon>,
) -> Result<Response, Loi> {
    if !TRANG.iter().any(|(u, _)| *u == ten) {
        return Ok((StatusCode::NOT_FOUND, Html("Không có trang này")).into_response());
    }
    // Bản Jinja hiện mọi số liệu trên trang, nên chỉ mở cho người xem được cả hồ sơ lẫn giá.
    nd.can("xem_ca_ho_so")?;
    nd.can("xem_gia")?;
    let dl = nap_goi(&st, &nd, q.goi.as_deref()).await?;
    Ok(Html(st.hien(&dl, &format!("/{ten}"), q.sua_doi())?).into_response())
}

// ---------- API ----------

async fn api_ds_goi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
) -> Result<impl IntoResponse, Loi> {
    Ok(Json(ds_goi_cua(&st, &nd).await?))
}

/// Bỏ khỏi kết quả những gì người này không được xem. Lọc ở máy chủ, không trông vào giao diện.
fn loc_theo_quyen(mut v: serde_json::Value, nd: &NguoiDung) -> serde_json::Value {
    use serde_json::{Value as J, json};
    let (ca, gia) = (nd.co("xem_ca_ho_so"), nd.co("xem_gia"));
    let giu = |v: &mut J, k: &str, f: &dyn Fn(&J) -> bool| {
        if let Some(J::Array(ds)) = v.get_mut(k) {
            ds.retain(f);
        }
    };
    if !gia {
        v["tong"] = J::Null;
        v["du_tru"] = json!([]);
        v["bao_gia"] = json!({});
        if v.get("nc").is_some() {
            v["nc"]["du_tru"] = json!([]);
            v["nc"]["bao_gia"] = json!([]);
        }
    }
    giu(&mut v, "nghi_van", &|n| {
        if matches!(n["trang"].as_str(), Some("du-tru" | "bao-gia")) {
            gia
        } else {
            ca
        }
    });
    if !ca {
        let cua_toi = |yc: &J| yc["phong"] == nd.phong.as_str() || yc["nguoi_dung_id"] == nd.id;
        giu(&mut v, "bang", &|d| cua_toi(&d["yc"]));
        giu(&mut v, "viec", &|d| cua_toi(&d["yc"]));
        giu(&mut v["goi"], "yeu_cau", &cua_toi);
        let bang = v["bang"].as_array().cloned().unwrap_or_default();
        if let Some(J::Object(dem)) = v.get_mut("dem") {
            for (k, n) in dem.iter_mut() {
                *n = bang
                    .iter()
                    .filter(|d| d["kq"]["ket_luan"] == k.as_str())
                    .count()
                    .into();
            }
        }
        let ten_can: std::collections::HashSet<String> = bang
            .iter()
            .filter_map(|d| d["yc"]["giay_to"].as_str().map(khoa_ten))
            .collect();
        giu(&mut v, "giay_to", &|g| {
            g["nguoi_them_id"] == nd.id
                || ten_can.contains(&khoa_ten(g["ten"].as_str().unwrap_or_default()))
        });
        if nd.phong != "Nhân sự" {
            v["xep"]["nguoi"] = json!([]);
        }
        if !nd.co("sua_bao_lanh") {
            v["bao_lanh"] = json!(crate::mo_hinh::ThuBaoLanh::default());
            v["ra_soat"] = json!([]);
            v["loi_ra_soat"] = json!(0);
        }
    }
    // Kho giấy tờ dùng chung cho cả công ty: khách chỉ thấy giấy tờ mà gói này cần.
    if nd.chi_xem {
        let ten_can: std::collections::HashSet<String> = v["bang"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| d["yc"]["giay_to"].as_str().map(khoa_ten))
            .collect();
        giu(&mut v, "giay_to", &|g| {
            ten_can.contains(&khoa_ten(g["ten"].as_str().unwrap_or_default()))
        });
    }
    // Khóa của điểm cần xác minh chứa nội dung điểm đó, nên phải lọc theo.
    let mut khoa: std::collections::HashSet<String> = std::collections::HashSet::new();
    for d in v["bang"].as_array().into_iter().flatten() {
        khoa.extend(d["yc"]["ma"].as_str().map(String::from));
    }
    for n in v["nghi_van"].as_array().into_iter().flatten() {
        if let (Some(a), Some(b)) = (n["van_de"].as_str(), n["hoi_ai"].as_str()) {
            khoa.insert(format!("{a} {b}"));
        }
    }
    if let Some(J::Object(tt)) = v.get_mut("trang_thai") {
        tt.retain(|k, _| khoa.contains(k));
    }
    v
}

/// Quyền của người này trong gói, gồm cả phần thêm của chủ dự án.
pub(crate) async fn quyen_goi(
    st: &AppState,
    nd: NguoiDung,
    dl: &DuLieuGoi,
) -> Result<NguoiDung, Loi> {
    match st.kho.pool() {
        Some(pool) => nd.trong_goi(pool, &dl.ho_so.goi.ma).await,
        None => Ok(nd),
    }
}

async fn api_goi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    let dl = nap_goi(&st, &nd, Some(&ma)).await?;
    let nd = quyen_goi(&st, nd, &dl).await?;
    let v = serde_json::to_value(tinh(&dl, &st.ck, q.sua_doi())).map_err(anyhow::Error::from)?;
    Ok(Json(loc_theo_quyen(v, &nd)))
}

fn goi_dang_xet(dl: &DuLieuGoi, sua_doi: bool) -> GoiThau {
    if sua_doi {
        ap_dung_sua_doi(&dl.ho_so.goi, &dl.ho_so.sua_doi)
    } else {
        dl.ho_so.goi.clone()
    }
}

/// Soi cả gói: chỗ đang trượt, chỗ đổi là hỏng, chỗ chưa rõ.
async fn api_soi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    // Chủ dự án xem được cả hồ sơ trong gói của mình.
    let nd = match st.kho.pool() {
        Some(pool) => nd.trong_goi(pool, &ma).await?,
        None => nd,
    };
    nd.can("xem_ca_ho_so")?;
    let dl = nap_goi(&st, &nd, Some(&ma)).await?;
    let mut kq = thu_doi::soi(&dl.ho_so, &goi_dang_xet(&dl, q.sua_doi()));
    let xem_gia = nd.co("xem_gia");
    kq.diem.extend(
        tinh(&dl, &st.ck, q.sua_doi())
            .nghi_van
            .iter()
            .filter(|n| xem_gia || !matches!(n.trang.as_str(), "du-tru" | "bao-gia"))
            .map(Diem::from),
    );
    Ok(Json(kq))
}

#[derive(Deserialize)]
pub struct ThuDoi {
    #[serde(default)]
    ngay_dong_thau: Option<String>,
    #[serde(default)]
    bao_lanh_so_ngay: Option<i64>,
    #[serde(default)]
    bao_lanh_so_tien: Option<i64>,
    #[serde(default)]
    nhan_su_can: Option<indexmap::IndexMap<String, i64>>,
}

/// Thử một thay đổi, trả những chỗ khác đi. Không lưu.
async fn api_thu_doi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Query(q): Query<TuyChon>,
    Json(b): Json<ThuDoi>,
) -> Result<impl IntoResponse, Loi> {
    // Chủ dự án xem được cả hồ sơ trong gói của mình.
    let nd = match st.kho.pool() {
        Some(pool) => nd.trong_goi(pool, &ma).await?,
        None => nd,
    };
    nd.can("xem_ca_ho_so")?;
    let dl = nap_goi(&st, &nd, Some(&ma)).await?;
    let goi = goi_dang_xet(&dl, q.sua_doi());
    let can_moi = b.nhan_su_can.map(|moi| {
        // Vai trò không nêu thì giữ số cũ.
        let mut can = goi.nhan_su_can.clone();
        can.extend(moi);
        can
    });
    if can_moi.as_ref().is_some_and(|c| c.len() > 30) {
        return Err(Loi::SaiDuLieu("Tối đa 30 vai trò nhân sự".into()));
    }
    for (vai, n) in can_moi.iter().flatten() {
        o_chu("Vai trò nhân sự", vai, 100, true)?;
        trong(vai, *n, 0, 1000)?;
    }
    let sd = SuaDoi {
        ngay_dong_thau: b
            .ngay_dong_thau
            .as_deref()
            .map(|s| doc_ngay("Ngày đóng thầu", s))
            .transpose()?,
        bao_lanh_so_ngay: b
            .bao_lanh_so_ngay
            .map(|n| trong("Số ngày bảo lãnh", n, 0, 1000))
            .transpose()?,
        bao_lanh_so_tien: b
            .bao_lanh_so_tien
            .map(|n| trong("Số tiền bảo lãnh", n, 0, TIEN_TOI_DA))
            .transpose()?,
        nhan_su_can: can_moi,
    };
    Ok(Json(thu_doi::so_sanh(&dl.ho_so, &goi, &sd)))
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
    nd: NguoiDung,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    let dl = nap_goi(&st, &nd, q.goi.as_deref()).await?;
    let nd = quyen_goi(&st, nd, &dl).await?;
    let v = du_lieu_frontend(&dl, &st.ck, q.sua_doi());
    Ok(Json(loc_theo_quyen(v, &nd)))
}

/// Cho trang giới thiệu, không cần đăng nhập: luôn là gói mẫu trong tệp, không đọc database.
async fn api_du_lieu_mau(
    State(st): State<Arc<AppState>>,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    let mau = Kho::bo_nho();
    let ma = mau.goi_mac_dinh().await?.unwrap_or_default();
    let dl = mau
        .nap(&ma)
        .await?
        .ok_or_else(|| Loi::KhongCo("Không có gói mẫu".into()))?;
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
    nd: NguoiDung,
    Query(q): Query<TuyChon>,
) -> Result<impl IntoResponse, Loi> {
    nd.can("xem_ca_ho_so")?;
    let dl = nap_goi(&st, &nd, q.goi.as_deref()).await?;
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

/// Khóa phải là mã yêu cầu hoặc một điểm cần xác minh của gói, trước hoặc sau văn bản sửa đổi.
fn co_viec(dl: &DuLieuGoi, ck: &CongKhai, khoa: &str) -> bool {
    dl.ho_so.goi.yeu_cau.iter().any(|y| y.ma == khoa)
        || [false, true].into_iter().any(|sd| {
            tinh(dl, ck, sd)
                .nghi_van
                .iter()
                .any(|n| format!("{} {}", n.van_de, n.hoi_ai) == khoa)
        })
}

async fn api_trang_thai(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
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
    let dl = nap_goi(&st, &nd, Some(&ma)).await?;
    if !nd.co("cap_nhat_viec") {
        nd.can("viec_phong_minh")?;
        let cua_toi = dl
            .ho_so
            .goi
            .yeu_cau
            .iter()
            .any(|y| y.ma == khoa && (y.phong == nd.phong || y.nguoi_dung_id == Some(nd.id)));
        if !cua_toi {
            return Err(Loi::KhongCoQuyen(
                "Chỉ đổi được trạng thái việc của phòng mình".into(),
            ));
        }
    }
    if !co_viec(&dl, &st.ck, khoa) {
        return Err(Loi::KhongCo("Không có việc này trong gói".into()));
    }
    let goi_id = match st.kho.pool() {
        Some(pool) => Some(quy_trinh::kiem_con_lam(pool, &nd, &ma).await?),
        None => None,
    };
    if st.kho.dat_trang_thai(&ma, khoa, &b.gia_tri).await? {
        if let Some(pool) = st.kho.pool() {
            let ghi_chu = format!("{khoa}: {}", b.gia_tri);
            ghi_nhat_ky(
                pool,
                &nd,
                GhiNhatKy {
                    goi_id,
                    viec: "Đổi trạng thái việc",
                    tu: None,
                    den: None,
                    ghi_chu: &ghi_chu,
                },
            )
            .await?;
        }
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Loi::KhongCo(format!("Không có gói thầu {ma}")))
    }
}

async fn api_ds_giay_to(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
) -> Result<impl IntoResponse, Loi> {
    nd.can("xem_ca_ho_so")?;
    if nd.chi_xem {
        return Err(Loi::KhongCoQuyen(
            "Tài khoản này chỉ xem được giấy tờ của gói mẫu".into(),
        ));
    }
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

pub fn o_chu(ten: &str, s: &str, toi_da: usize, bat_buoc: bool) -> Result<String, Loi> {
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
    nd: NguoiDung,
    Json(b): Json<GiayToMoi>,
) -> Result<impl IntoResponse, Loi> {
    nd.can("them_giay_to")?;
    let het_han = match b
        .het_han
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(s) => Some(doc_ngay("Ngày hết hạn", s)?),
    };
    let g = GiayTo {
        id: None,
        nguoi_them_id: st.kho.pool().map(|_| nd.id),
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
        .route("/du-lieu-mau", get(api_du_lieu_mau))
        .route("/dang-nhap", post(nguoi_dung::dang_nhap))
        .route("/dang-xuat", post(nguoi_dung::dang_xuat))
        .route("/toi", get(nguoi_dung::toi))
        .route("/toi/mat-khau", put(nguoi_dung::doi_mat_khau))
        .route("/vai-tro", get(nguoi_dung::ds_vai_tro))
        .route(
            "/nguoi-dung",
            get(nguoi_dung::ds_nguoi_dung).post(nguoi_dung::them_nguoi_dung),
        )
        .route("/nguoi-dung/{id}", put(nguoi_dung::sua_nguoi_dung))
        .route("/goi", get(api_ds_goi).post(quy_trinh::tao_goi))
        .route("/goi/{ma}/quy-trinh", get(quy_trinh::xem))
        .route("/goi/{ma}/chuyen-buoc", post(quy_trinh::chuyen_buoc))
        .route("/goi/{ma}/yeu-cau", post(quy_trinh::them_yeu_cau))
        .route("/goi/{ma}/yeu-cau/{yc}", delete(quy_trinh::xoa_yeu_cau))
        .route(
            "/goi/{ma}/yeu-cau/{yc}/phu-trach",
            put(quy_trinh::giao_viec),
        )
        .route("/goi/{ma}/thanh-vien", post(quy_trinh::them_thanh_vien))
        .route(
            "/goi/{ma}/thanh-vien/{id}",
            delete(quy_trinh::bo_thanh_vien),
        )
        .route(
            "/goi/{ma}/thanh-vien/{id}/chu-du-an",
            put(quy_trinh::dat_chu_du_an),
        )
        .route("/goi/{ma}/nop", get(nop::xem))
        .route("/goi/{ma}/thong-tin", put(quy_trinh::sua_thong_tin))
        .route("/goi/{ma}/sua-doi", put(quy_trinh::luu_sua_doi))
        .route(
            "/goi/{ma}/agent",
            get(crate::agent::xem).post(crate::agent::chay),
        )
        .route("/goi/{ma}/ai-nhap", get(crate::ai::ds_ai_nhap))
        .route(
            "/goi/{ma}/ai-nhap/nhan-nhanh",
            post(crate::ai::nhan_nhanh_ai_nhap),
        )
        .route("/goi/{ma}/yeu-cau/{yc}/duyet", put(nop::duyet))
        .route("/goi/{ma}/yeu-cau/{yc}/thay", post(thu_vien::thay))
        .route("/tep/{id}", get(nop::mo_tep))
        .route("/tep/{id}/doc-lai", post(nop::doc_lai_tep))
        .route("/tep/{id}/trang", get(nop::xem_trang))
        .route("/ai/trang-thai", get(crate::ai::trang_thai_ai))
        .route("/tep/{id}/trich-yeu-cau", post(crate::ai::trich_yeu_cau))
        .route("/ai-nhap/{id}", put(crate::ai::sua_ai_nhap))
        .route("/ai-nhap/{id}/nhan", post(crate::ai::nhan_ai_nhap))
        .route("/ai-nhap/{id}/bo", post(crate::ai::bo_ai_nhap))
        .route("/agent/de-xuat/{id}", put(crate::agent::xu_ly))
        .route(
            "/nhan-su",
            get(quy_trinh::ds_nhan_su).post(quy_trinh::them_nhan_su),
        )
        .route(
            "/nhan-su/{id}",
            put(quy_trinh::sua_nhan_su).delete(quy_trinh::xoa_nhan_su),
        )
        .route("/nhan-su/nhap", post(quy_trinh::nhap_nhan_su))
        .route("/thu-vien", get(thu_vien::xem).post(thu_vien::them))
        .route("/thu-vien/{id}", delete(thu_vien::xoa))
        .route("/thu-vien/{id}/duyet", put(thu_vien::duyet))
        .route("/tep/{id}/so-lieu", put(nop::sua_so_lieu))
        .route("/nghi-van/{id}", put(nop::tra_loi))
        .route("/goi/{ma}/bao-lanh", put(quy_trinh::sua_bao_lanh))
        .route("/giay-to/{id}/xac-nhan", put(quy_trinh::xac_nhan_giay_to))
        .route("/goi/{ma}", get(api_goi))
        .route("/goi/{ma}/soi", get(api_soi))
        .route("/goi/{ma}/thu-doi", post(api_thu_doi))
        .route("/goi/{ma}/tham-muu", get(tham_muu::xem))
        .route("/goi/{ma}/danh-dau", put(tham_muu::danh_dau))
        .route("/goi/{ma}/lien-he", post(tham_muu::them_lien_he))
        .route("/goi/{ma}/lien-he/{id}", delete(tham_muu::xoa_lien_he))
        .route("/goi/{ma}/phuong-an/{pa}", put(tham_muu::luu_phuong_an))
        .route(
            "/goi/{ma}/phuong-an/{pa}/chon",
            put(tham_muu::chon_phuong_an),
        )
        .route("/goi/{ma}/trang-thai", put(api_trang_thai))
        .route("/giay-to", get(api_ds_giay_to).post(api_them_giay_to))
        .route("/tin-thau", get(thu_thap::api::ds_tin))
        .route("/tin-thau/thong-ke", get(thu_thap::api::thong_ke))
        .route("/tin-thau/su-kien", get(thu_thap::api::su_kien))
        .layer(RequestBodyLimitLayer::new(16 * 1024))
        // Các đường tải tệp tự giới hạn 20 MB sau khi kiểm quyền.
        .route(
            "/goi/{ma}/tep",
            get(nop::ds_ho_so_moi_thau).post(nop::tai_ho_so_moi_thau),
        )
        .route("/goi/{ma}/yeu-cau/{yc}/tep", post(nop::nop))
        .route(
            "/thu-vien/{id}/tep",
            get(thu_vien::mo_tep).post(thu_vien::tai_tep),
        );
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
