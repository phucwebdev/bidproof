//! Đọc và ghi phần tham mưu: kho gói đã công khai, dấu đối thủ và đối tác, liên hệ, phương án.
//! Phép tính nằm ở `quy_tac/tham_muu.rs`.
use std::collections::{HashMap, HashSet};
use std::path::Path as DuongDan;
use std::sync::Arc;

use anyhow::Context;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, http};
use chrono::NaiveDate;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::dinh_dang::{gon, khoa_ten};
use crate::kho::{DuLieuGoi, nap_ho_so_mau};
use crate::nguoi_dung::{NguoiDung, can_pool};
use crate::nop::nhat_ky;
use crate::quy_tac::tham_muu::{
    self as qt, GoiCongKhai, GoiXet, HINH_THUC, HoSoNhaThau, HoSoXet, KhoCongKhai, LienHe,
    PhuongAn, RONG_RAI, ThamMuu,
};
use crate::quy_trinh::{doc_ngay, kiem_con_lam, trong};
use crate::thu_thap::luu::hom_nay_vn;
use crate::tinh_toan::tinh;
use crate::web::{AppState, Loi, nap_goi, o_chu, quyen_goi};

const THAM_MUU_MAU: &str = include_str!("../du_lieu_mau/tham_muu_mau.json");
/// Đơn giá lớn nhất nhận vào, để nhân với khối lượng không tràn số.
const DON_GIA_TOI_DA: i64 = 100_000_000_000;

pub fn mau() -> KhoCongKhai {
    serde_json::from_str(THAM_MUU_MAU).expect("du_lieu_mau/tham_muu_mau.json hợp lệ")
}

// ---------- Đọc ----------

#[derive(sqlx::FromRow)]
struct DongPhuongAn {
    ma: String,
    doi_tac: String,
    ty_le: Option<i32>,
    viec: sqlx::types::Json<IndexMap<String, Option<i64>>>,
    hieu_luc_den: Option<NaiveDate>,
    chon: bool,
}

async fn doc_kho(pool: &PgPool, dl: &DuLieuGoi, viec: &str) -> anyhow::Result<KhoCongKhai> {
    let g = &dl.ho_so.goi;
    let la_mau = g.ma == nap_ho_so_mau().goi.ma;
    let ben = khoa_ten(&g.ben_moi_thau);
    let goi: Vec<GoiCongKhai> = sqlx::query_as(
        "select g.ma, g.ten, g.ben_moi_thau, g.tinh, g.loai_viec, g.hinh_thuc, g.gia_goi, g.gia_trung, \
         g.ngay_dang, g.so_nha_thau, g.huy, g.nguon, \
         array(select n.ten from goi_cong_khai_nha_thau n where n.goi_id = g.id order by n.thu_tu) as nha_thau \
         from goi_cong_khai g where g.mau = $1 and (g.loai_viec = any($2) or g.ben_khoa = $3) order by g.ma",
    )
    .bind(la_mau)
    .bind(qt::viec_cung_nghe(viec))
    .bind(&ben)
    .fetch_all(pool)
    .await?;
    let nha_thau: Vec<HoSoNhaThau> = sqlx::query_as(
        "select ten, tinh, chung_nhan, la_minh, nguon from nha_thau where mau = $1 order by ten_khoa",
    )
    .bind(la_mau)
    .fetch_all(pool)
    .await?;
    let lien_he: Vec<LienHe> = sqlx::query_as(
        "select id, ben_moi_thau, viec, dau_moi, dien_thoai, email, dia_chi, nguon, ngay \
         from lien_he where ben_khoa = $1 order by id",
    )
    .bind(&ben)
    .fetch_all(pool)
    .await?;
    let danh_dau: Vec<(String, String)> = sqlx::query_as(
        "select d.ten, d.vai from danh_dau_nha_thau d join goi_thau g on g.id = d.goi_id \
         where g.ma = $1 order by d.luc, d.ten_khoa",
    )
    .bind(&g.ma)
    .fetch_all(pool)
    .await?;
    let phuong_an: Vec<DongPhuongAn> = sqlx::query_as(
        "select p.ma, p.doi_tac, p.ty_le, p.viec, p.hieu_luc_den, p.chon from phuong_an p \
         join goi_thau g on g.id = p.goi_id where g.ma = $1",
    )
    .bind(&g.ma)
    .fetch_all(pool)
    .await?;
    Ok(KhoCongKhai {
        goi,
        nha_thau,
        lien_he,
        danh_dau: danh_dau.into_iter().collect(),
        phuong_an: phuong_an
            .into_iter()
            .map(|p| PhuongAn {
                ma: p.ma,
                doi_tac: p.doi_tac,
                ty_le: p.ty_le,
                viec: p.viec.0,
                hieu_luc_den: p.hieu_luc_den,
                chon: p.chon,
            })
            .collect(),
    })
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct TinNhac {
    pub tieu_de: String,
    pub link: String,
    pub dang_luc: chrono::DateTime<chrono::Utc>,
}

/// Tin đã thu có nhắc đúng tên bên mời thầu.
async fn tin_nhac(pool: &PgPool, ben: &str) -> anyhow::Result<Vec<TinNhac>> {
    Ok(sqlx::query_as(
        "select tieu_de, link, dang_luc from tin_thau \
         where position(lower($1) in lower(tieu_de || ' ' || tom_tat)) > 0 order by dang_luc desc limit 5",
    )
    .bind(gon(ben))
    .fetch_all(pool)
    .await?)
}

#[derive(Deserialize)]
pub struct Loc {
    #[serde(default)]
    sua_doi: bool,
    hinh_thuc: Option<String>,
    /// Mã các gói bỏ khỏi phép tính, cách nhau bằng dấu phẩy.
    #[serde(default)]
    bo: String,
}

/// Bốn phần tham mưu. Phần người này không được xem thì là `null`.
#[derive(Serialize)]
pub struct TraVe {
    pub sua: bool,
    pub hinh_thuc: [&'static str; 4],
    #[serde(flatten)]
    pub kq: serde_json::Value,
    pub lien_he: Vec<LienHe>,
    pub tin: Vec<TinNhac>,
}

pub fn tinh_tham_muu(
    st: &AppState,
    dl: &DuLieuGoi,
    k: &KhoCongKhai,
    sua_doi: bool,
    hinh_thuc: &str,
    bo: &HashSet<String>,
) -> ThamMuu {
    let t = tinh(dl, &st.ck, sua_doi);
    let nc = &dl.nghien_cuu;
    let tinh_ben = match nc.ben_moi_thau.dia_ban.trim() {
        "" => qt::tinh_cua_ben(&k.goi, &t.goi.ben_moi_thau),
        s => s.to_string(),
    };
    let x = GoiXet {
        ben_moi_thau: t.goi.ben_moi_thau.clone(),
        tinh: tinh_ben,
        loai_viec: qt::loai_viec(&t.goi.ten).into(),
        hinh_thuc: hinh_thuc.into(),
        gia_goi: nc.quy_mo.gia_goi,
        ngay_dong_thau: t.goi.ngay_dong_thau,
    };
    let hs = HoSoXet {
        bang: &t.bang,
        du_tru: &t.du_tru,
        du_phong: nc.du_phong_phan_tram,
    };
    qt::tham_muu(x, k, &hs, bo)
}

pub async fn xem(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Query(q): Query<Loc>,
) -> Result<impl IntoResponse, Loi> {
    let hinh_thuc = q.hinh_thuc.as_deref().unwrap_or(RONG_RAI);
    if !HINH_THUC.contains(&hinh_thuc) {
        return Err(Loi::SaiDuLieu(format!(
            "Hình thức phải là một trong: {}",
            HINH_THUC.join(", ")
        )));
    }
    let dl = nap_goi(&st, &nd, Some(&ma)).await?;
    let nd = quyen_goi(&st, nd, &dl).await?;
    let g = &dl.ho_so.goi;
    let viec = qt::loai_viec(&g.ten);
    let (k, tin) = match st.kho.pool() {
        Some(pool) => (
            doc_kho(pool, &dl, viec).await?,
            tin_nhac(pool, &g.ben_moi_thau).await?,
        ),
        None => (mau().loc(viec, &g.ben_moi_thau), vec![]),
    };
    let bo = q.bo.split(',').filter(|s| !s.is_empty());
    let kq = tinh_tham_muu(
        &st,
        &dl,
        &k,
        q.sua_doi,
        hinh_thuc,
        &bo.map(String::from).collect(),
    );
    let mut kq = serde_json::to_value(kq).map_err(anyhow::Error::from)?;
    // Lọc ở máy chủ, không trông vào giao diện.
    let (ca, gia, sua) = (
        nd.co("xem_ca_ho_so"),
        nd.co("xem_gia"),
        nd.co("sua_tim_hieu"),
    );
    if !ca && !gia {
        kq["doi_thu"] = serde_json::Value::Null;
    }
    if !gia {
        kq["doi_tac"] = serde_json::Value::Null;
    }
    Ok((
        [(http::header::CACHE_CONTROL, "no-store")],
        Json(TraVe {
            sua,
            hinh_thuc: HINH_THUC,
            kq,
            lien_he: if sua { k.lien_he } else { vec![] },
            tin,
        }),
    ))
}

// ---------- Ghi ----------

#[derive(Deserialize)]
pub struct DanhDau {
    ten: String,
    /// `doi_thu`, `doi_tac`, hoặc `null` để bỏ dấu.
    vai: Option<String>,
}

pub async fn danh_dau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<DanhDau>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_tim_hieu")?;
    let pool = can_pool(&st)?;
    let goi = kiem_con_lam(pool, &nd, &ma).await?;
    let ten = gon(&o_chu("Tên nhà thầu", &b.ten, 200, true)?);
    let khoa = khoa_ten(&ten);
    let mut tx = pool.begin().await?;
    khoa_goi_nay(&mut tx, goi).await?;
    match b.vai.as_deref() {
        None => {
            sqlx::query("delete from danh_dau_nha_thau where goi_id = $1 and ten_khoa = $2")
                .bind(goi)
                .bind(&khoa)
                .execute(&mut *tx)
                .await?;
            nhat_ky(&mut tx, &nd, goi, "Bỏ dấu nhà thầu", &ten).await?;
        }
        Some(vai @ ("doi_thu" | "doi_tac")) => {
            let minh: bool = sqlx::query_scalar(
                "select exists(select 1 from nha_thau where ten_khoa = $1 and la_minh)",
            )
            .bind(&khoa)
            .fetch_one(&mut *tx)
            .await?;
            if minh {
                return Err(Loi::SaiDuLieu("Đây là công ty mình".into()));
            }
            if vai == "doi_thu" && dang_la_doi_tac(&mut tx, goi, &khoa).await? {
                return Err(Loi::XungDot(format!(
                    "{ten} đang là đối tác trong một phương án. Đổi đối tác trước"
                )));
            }
            sqlx::query(
                "insert into danh_dau_nha_thau (goi_id, ten_khoa, ten, vai) values ($1, $2, $3, $4) \
                 on conflict (goi_id, ten_khoa) do update set vai = excluded.vai",
            )
            .bind(goi)
            .bind(&khoa)
            .bind(&ten)
            .bind(vai)
            .execute(&mut *tx)
            .await?;
            let viec = if vai == "doi_thu" {
                "Đánh dấu đối thủ"
            } else {
                "Đánh dấu đối tác"
            };
            nhat_ky(&mut tx, &nd, goi, viec, &ten).await?;
        }
        Some(_) => return Err(Loi::SaiDuLieu("Dấu phải là doi_thu hoặc doi_tac".into())),
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Khóa dòng gói để hai người cùng lúc không đánh dấu và chọn cùng một nhà thầu ngược nhau.
async fn khoa_goi_nay(tx: &mut sqlx::PgConnection, goi: i64) -> Result<(), Loi> {
    sqlx::query("select 1 from goi_thau where id = $1 for update")
        .bind(goi)
        .execute(tx)
        .await?;
    Ok(())
}

async fn dang_la_doi_tac(tx: &mut sqlx::PgConnection, goi: i64, khoa: &str) -> Result<bool, Loi> {
    let ds: Vec<String> = sqlx::query_scalar("select doi_tac from phuong_an where goi_id = $1")
        .bind(goi)
        .fetch_all(tx)
        .await?;
    Ok(ds.iter().any(|t| khoa_ten(t) == khoa))
}

#[derive(Deserialize)]
pub struct LienHeMoi {
    viec: String,
    dau_moi: String,
    #[serde(default)]
    dien_thoai: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    dia_chi: String,
    nguon: String,
}

/// Chỉ nhận số máy bàn hoặc tổng đài. Số di động là số riêng của một người.
fn so_co_quan(s: &str) -> Result<String, Loi> {
    let s = gon(s);
    if s.is_empty() {
        return Ok(s);
    }
    let la = |c: char| c.is_ascii_digit() || " .+()-".contains(c);
    let mut so: String = s.chars().filter(char::is_ascii_digit).collect();
    if s.starts_with("+84") || so.len() > 10 && so.starts_with("84") {
        so = format!("0{}", &so[2..]);
    }
    if !s.chars().all(la) || !(8..=12).contains(&so.len()) {
        return Err(Loi::SaiDuLieu("Số điện thoại chưa đúng".into()));
    }
    if so.starts_with("02") || so.starts_with("1800") || so.starts_with("1900") {
        Ok(s)
    } else {
        Err(Loi::SaiDuLieu(
            "Chỉ lưu số máy bàn hoặc tổng đài của cơ quan, không lưu số di động".into(),
        ))
    }
}

pub async fn them_lien_he(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<LienHeMoi>,
) -> Result<impl IntoResponse, Loi> {
    nd.can("sua_tim_hieu")?;
    let pool = can_pool(&st)?;
    let goi = kiem_con_lam(pool, &nd, &ma).await?;
    let viec = o_chu("Liên hệ để làm gì", &b.viec, 80, true)?;
    let dau_moi = o_chu("Phòng, bộ phận", &b.dau_moi, 120, true)?;
    let email = o_chu("Email", &b.email, 120, false)?;
    if !email.is_empty()
        && (email.contains(char::is_whitespace)
            || !email
                .split_once('@')
                .is_some_and(|(a, m)| !a.is_empty() && m.contains('.')))
    {
        return Err(Loi::SaiDuLieu("Email chưa đúng".into()));
    }
    let dia_chi = o_chu("Địa chỉ", &b.dia_chi, 300, false)?;
    let nguon = o_chu("Nguồn", &b.nguon, 300, true)?;
    let dien_thoai = so_co_quan(&b.dien_thoai)?;
    if dien_thoai.is_empty() && email.is_empty() && dia_chi.is_empty() {
        return Err(Loi::SaiDuLieu(
            "Cần ít nhất số điện thoại, email hoặc địa chỉ".into(),
        ));
    }
    let mut tx = pool.begin().await?;
    let ben: String = sqlx::query_scalar("select ben_moi_thau from goi_thau where id = $1")
        .bind(goi)
        .fetch_one(&mut *tx)
        .await?;
    let id: i64 = sqlx::query_scalar(
        "insert into lien_he (ben_khoa, ben_moi_thau, viec, dau_moi, dien_thoai, email, dia_chi, nguon, ngay, nguoi_them_id) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) returning id",
    )
    .bind(khoa_ten(&ben))
    .bind(&ben)
    .bind(&viec)
    .bind(&dau_moi)
    .bind(&dien_thoai)
    .bind(&email)
    .bind(&dia_chi)
    .bind(&nguon)
    .bind(hom_nay_vn())
    .bind(nd.id)
    .fetch_one(&mut *tx)
    .await?;
    nhat_ky(&mut tx, &nd, goi, "Thêm liên hệ bên mời thầu", &viec).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn xoa_lien_he(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, id)): Path<(String, i64)>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_tim_hieu")?;
    let pool = can_pool(&st)?;
    let goi = kiem_con_lam(pool, &nd, &ma).await?;
    let mut tx = pool.begin().await?;
    let ben: String = sqlx::query_scalar("select ben_moi_thau from goi_thau where id = $1")
        .bind(goi)
        .fetch_one(&mut *tx)
        .await?;
    let viec: Option<String> =
        sqlx::query_scalar("delete from lien_he where id = $1 and ben_khoa = $2 returning viec")
            .bind(id)
            .bind(khoa_ten(&ben))
            .fetch_optional(&mut *tx)
            .await?;
    let viec = viec.ok_or_else(|| Loi::KhongCo("Không có liên hệ này".into()))?;
    nhat_ky(&mut tx, &nd, goi, "Xóa liên hệ bên mời thầu", &viec).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

fn kiem_phuong_an(nd: &NguoiDung, pa: &str) -> Result<&'static str, Loi> {
    nd.can("sua_tim_hieu")?;
    nd.can("xem_gia")?;
    qt::ten_phuong_an(pa).ok_or_else(|| Loi::KhongCo("Không có phương án này".into()))
}

#[derive(Deserialize)]
pub struct PhuongAnMoi {
    doi_tac: String,
    #[serde(default)]
    ty_le: Option<i64>,
    /// Hạng mục giao đi -> đơn giá đối tác báo, chỉ dùng khi thuê ngoài.
    viec: IndexMap<String, Option<i64>>,
    #[serde(default)]
    hieu_luc_den: Option<String>,
}

pub async fn luu_phuong_an(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, pa)): Path<(String, String)>,
    Json(b): Json<PhuongAnMoi>,
) -> Result<StatusCode, Loi> {
    let ten = kiem_phuong_an(&nd, &pa)?;
    if pa == "tu_lam" {
        return Err(Loi::SaiDuLieu("Tự làm thì không có đối tác".into()));
    }
    let pool = can_pool(&st)?;
    let goi = kiem_con_lam(pool, &nd, &ma).await?;
    let doi_tac = gon(&o_chu("Đối tác", &b.doi_tac, 200, true)?);
    let ty_le = match (pa.as_str(), b.ty_le) {
        ("lien_danh", Some(t)) => Some(trong("Phần đối tác nhận", t, 1, 99)?),
        ("lien_danh", None) => {
            return Err(Loi::SaiDuLieu("Cần phần trăm đối tác nhận".into()));
        }
        _ => None,
    };
    let dl = nap_goi(&st, &nd, Some(&ma)).await?;
    if b.viec.is_empty() {
        return Err(Loi::SaiDuLieu("Chọn ít nhất một hạng mục giao đi".into()));
    }
    let mut viec: IndexMap<String, Option<i64>> = IndexMap::new();
    for (hang_muc, gia) in &b.viec {
        if !dl.nghien_cuu.du_tru.iter().any(|h| h.ten == *hang_muc) {
            return Err(Loi::SaiDuLieu(format!(
                "Dự trù không có hạng mục {hang_muc}"
            )));
        }
        let gia = match gia {
            Some(g) if pa == "thue_ngoai" => Some(trong("Đơn giá", *g, 1, DON_GIA_TOI_DA)?),
            _ => None,
        };
        viec.insert(hang_muc.clone(), gia);
    }
    let han = match b.hieu_luc_den.as_deref().map(str::trim) {
        Some(s) if !s.is_empty() && pa == "thue_ngoai" => Some(doc_ngay("Hạn báo giá", s)?),
        _ => None,
    };
    let mut tx = pool.begin().await?;
    khoa_goi_nay(&mut tx, goi).await?;
    let vai: Option<String> =
        sqlx::query_scalar("select vai from danh_dau_nha_thau where goi_id = $1 and ten_khoa = $2")
            .bind(goi)
            .bind(khoa_ten(&doi_tac))
            .fetch_optional(&mut *tx)
            .await?;
    if vai.as_deref() == Some("doi_thu") {
        return Err(Loi::XungDot(format!(
            "{doi_tac} đang được đánh dấu là đối thủ. Bỏ dấu trước"
        )));
    }
    sqlx::query(
        "insert into phuong_an (goi_id, ma, doi_tac, ty_le, viec, hieu_luc_den) values ($1, $2, $3, $4, $5, $6) \
         on conflict (goi_id, ma) do update set doi_tac = excluded.doi_tac, ty_le = excluded.ty_le, \
         viec = excluded.viec, hieu_luc_den = excluded.hieu_luc_den",
    )
    .bind(goi)
    .bind(&pa)
    .bind(&doi_tac)
    .bind(ty_le.map(|t| t as i32))
    .bind(sqlx::types::Json(&viec))
    .bind(han)
    .execute(&mut *tx)
    .await?;
    nhat_ky(
        &mut tx,
        &nd,
        goi,
        "Sửa phương án",
        &format!("{ten}: {doi_tac}"),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn chon_phuong_an(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, pa)): Path<(String, String)>,
) -> Result<StatusCode, Loi> {
    let ten = kiem_phuong_an(&nd, &pa)?;
    let pool = can_pool(&st)?;
    let goi = kiem_con_lam(pool, &nd, &ma).await?;
    let mut tx = pool.begin().await?;
    khoa_goi_nay(&mut tx, goi).await?;
    sqlx::query("update phuong_an set chon = false where goi_id = $1 and chon")
        .bind(goi)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "insert into phuong_an (goi_id, ma, chon) values ($1, $2, true) \
         on conflict (goi_id, ma) do update set chon = true",
    )
    .bind(goi)
    .bind(&pa)
    .execute(&mut *tx)
    .await?;
    nhat_ky(&mut tx, &nd, goi, "Chọn phương án", ten).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Nạp ----------

async fn luu_goi(tx: &mut sqlx::PgConnection, g: &GoiCongKhai, mau: bool) -> anyhow::Result<()> {
    let id: i64 = sqlx::query_scalar(
        "insert into goi_cong_khai (ma, ten, ben_moi_thau, ben_khoa, tinh, loai_viec, hinh_thuc, gia_goi, \
         gia_trung, ngay_dang, so_nha_thau, huy, nguon, mau) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
         on conflict (ma) do update set ten = excluded.ten, ben_moi_thau = excluded.ben_moi_thau, \
         ben_khoa = excluded.ben_khoa, tinh = excluded.tinh, loai_viec = excluded.loai_viec, \
         hinh_thuc = excluded.hinh_thuc, gia_goi = excluded.gia_goi, gia_trung = excluded.gia_trung, \
         ngay_dang = excluded.ngay_dang, so_nha_thau = excluded.so_nha_thau, huy = excluded.huy, \
         nguon = excluded.nguon, mau = excluded.mau returning id",
    )
    .bind(&g.ma)
    .bind(&g.ten)
    .bind(&g.ben_moi_thau)
    .bind(khoa_ten(&g.ben_moi_thau))
    .bind(&g.tinh)
    .bind(&g.loai_viec)
    .bind(&g.hinh_thuc)
    .bind(g.gia_goi)
    .bind(g.gia_trung)
    .bind(g.ngay_dang)
    .bind(g.so_nha_thau)
    .bind(g.huy)
    .bind(&g.nguon)
    .bind(mau)
    .fetch_one(&mut *tx)
    .await
    .with_context(|| format!("lưu gói {}", g.ma))?;
    sqlx::query("delete from goi_cong_khai_nha_thau where goi_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let khoa: Vec<String> = g.nha_thau.iter().map(|t| khoa_ten(t)).collect();
    sqlx::query(
        "insert into goi_cong_khai_nha_thau (goi_id, thu_tu, ten, ten_khoa) \
         select $1, n::int, t, k from unnest($2::text[], $3::text[]) with ordinality as u(t, k, n) \
         on conflict do nothing",
    )
    .bind(id)
    .bind(&g.nha_thau)
    .bind(&khoa)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

async fn luu_nha_thau(
    tx: &mut sqlx::PgConnection,
    n: &HoSoNhaThau,
    mau: bool,
) -> anyhow::Result<()> {
    // Dấu công ty mình do người đặt, nạp lại dữ liệu công khai không được xóa.
    sqlx::query(
        "insert into nha_thau (ten_khoa, ten, tinh, chung_nhan, la_minh, nguon, mau) \
         values ($1, $2, $3, $4, $5, $6, $7) on conflict (ten_khoa) do update set ten = excluded.ten, \
         tinh = excluded.tinh, chung_nhan = excluded.chung_nhan, nguon = excluded.nguon, mau = excluded.mau",
    )
    .bind(khoa_ten(&n.ten))
    .bind(&n.ten)
    .bind(&n.tinh)
    .bind(&n.chung_nhan)
    .bind(n.la_minh)
    .bind(&n.nguon)
    .bind(mau)
    .execute(tx)
    .await?;
    Ok(())
}

/// Nạp phần tham mưu của gói mẫu. Đã nạp rồi thì bỏ qua, để không ghi đè những gì người dùng đã sửa.
pub async fn nap_mau(pool: &PgPool) -> anyhow::Result<bool> {
    let k = mau();
    let ma = nap_ho_so_mau().goi.ma;
    let mut tx = pool.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(2027016)")
        .execute(&mut *tx)
        .await?;
    let co: bool = sqlx::query_scalar("select exists(select 1 from goi_cong_khai where mau)")
        .fetch_one(&mut *tx)
        .await?;
    let goi: Option<i64> = sqlx::query_scalar("select id from goi_thau where ma = $1")
        .bind(&ma)
        .fetch_optional(&mut *tx)
        .await?;
    let (false, Some(goi)) = (co, goi) else {
        return Ok(false);
    };
    for g in &k.goi {
        luu_goi(&mut tx, g, true).await?;
    }
    for n in &k.nha_thau {
        luu_nha_thau(&mut tx, n, true).await?;
    }
    for l in &k.lien_he {
        sqlx::query(
            "insert into lien_he (ben_khoa, ben_moi_thau, viec, dau_moi, dien_thoai, email, dia_chi, nguon, ngay) \
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(khoa_ten(&l.ben_moi_thau))
        .bind(&l.ben_moi_thau)
        .bind(&l.viec)
        .bind(&l.dau_moi)
        .bind(&l.dien_thoai)
        .bind(&l.email)
        .bind(&l.dia_chi)
        .bind(&l.nguon)
        .bind(l.ngay)
        .execute(&mut *tx)
        .await?;
    }
    for (ten, vai) in &k.danh_dau {
        sqlx::query(
            "insert into danh_dau_nha_thau (goi_id, ten_khoa, ten, vai) values ($1, $2, $3, $4) on conflict do nothing",
        )
        .bind(goi)
        .bind(khoa_ten(ten))
        .bind(ten)
        .bind(vai)
        .execute(&mut *tx)
        .await?;
    }
    for p in &k.phuong_an {
        sqlx::query(
            "insert into phuong_an (goi_id, ma, doi_tac, ty_le, viec, hieu_luc_den, chon) \
             values ($1, $2, $3, $4, $5, $6, $7) on conflict do nothing",
        )
        .bind(goi)
        .bind(&p.ma)
        .bind(&p.doi_tac)
        .bind(p.ty_le)
        .bind(sqlx::types::Json(&p.viec))
        .bind(p.hieu_luc_den)
        .bind(p.chon)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(true)
}

type DongCsv = HashMap<String, String>;

fn doc_csv(thu_muc: &DuongDan, ten: &str, bat_buoc: bool) -> anyhow::Result<Vec<DongCsv>> {
    let duong = thu_muc.join(ten);
    if !bat_buoc && !duong.exists() {
        return Ok(vec![]);
    }
    let chu = std::fs::read_to_string(&duong)
        .with_context(|| format!("không đọc được {}", duong.display()))?;
    // Excel ghi thêm BOM ở đầu tệp.
    csv::Reader::from_reader(chu.trim_start_matches('\u{feff}').as_bytes())
        .deserialize()
        .collect::<Result<_, _>>()
        .with_context(|| format!("{ten} không đúng dạng CSV"))
}

fn cot<'a>(d: &'a DongCsv, ten: &str) -> &'a str {
    d.get(ten).map_or("", |s| s.trim())
}

#[derive(Debug, PartialEq)]
pub struct DaNap {
    pub goi: usize,
    pub nha_thau: usize,
    pub bo_qua: usize,
}

/// Nạp gói thầu thật từ bộ CSV của dự án: `goi_thau.csv`, `du_thau.csv`, và nếu có thì `thanh_vien.csv`,
/// `doanh_nghiep.csv`, `chung_nhan.csv`, `nguon.csv`. Chạy lại không sinh dòng trùng.
pub async fn nap_csv(pool: &PgPool, thu_muc: &DuongDan) -> anyhow::Result<DaNap> {
    let goi = doc_csv(thu_muc, "goi_thau.csv", true)?;
    let du_thau = doc_csv(thu_muc, "du_thau.csv", true)?;
    let doanh_nghiep = doc_csv(thu_muc, "doanh_nghiep.csv", false)?;
    let nguon: HashMap<String, String> = doc_csv(thu_muc, "nguon.csv", false)?
        .iter()
        .map(|d| (cot(d, "ma_nguon").into(), cot(d, "duong_dan").into()))
        .collect();
    let ten_nguon = |ma: &str| {
        nguon
            .get(ma)
            .filter(|s| !s.is_empty())
            .map_or_else(|| ma.to_string(), String::clone)
    };
    let ten_dn: HashMap<&str, &str> = doanh_nghiep
        .iter()
        .map(|d| (cot(d, "ma_dn"), cot(d, "ten")))
        .collect();
    let mut thanh_vien: HashMap<String, Vec<String>> = HashMap::new();
    for t in doc_csv(thu_muc, "thanh_vien.csv", false)? {
        let ten = ten_dn
            .get(cot(&t, "ma_dn"))
            .copied()
            .unwrap_or_else(|| cot(&t, "ten_thanh_vien"));
        if !ten.is_empty() {
            thanh_vien
                .entry(cot(&t, "ma_dt").into())
                .or_default()
                .push(gon(ten));
        }
    }
    let mut trung: HashMap<&str, (Vec<String>, Option<i64>)> = HashMap::new();
    for d in du_thau.iter().filter(|d| cot(d, "ket_qua") == "Trúng") {
        let (nt, gia) = trung.entry(cot(d, "ma_goi")).or_default();
        match thanh_vien.get(cot(d, "ma_dt")) {
            Some(ds) => nt.extend(ds.iter().cloned()),
            None => {
                let ten = ten_dn
                    .get(cot(d, "ma_dn"))
                    .copied()
                    .unwrap_or_else(|| cot(d, "ten_nha_thau"));
                if !ten.is_empty() {
                    nt.push(gon(ten));
                }
            }
        }
        *gia = gia.or_else(|| cot(d, "gia_trung").parse().ok().filter(|g| *g > 0));
    }
    let mut kq = DaNap {
        goi: 0,
        nha_thau: 0,
        bo_qua: 0,
    };
    let mut tx = pool.begin().await?;
    for d in &goi {
        let gia = cot(d, "gia_goi").parse::<i64>().ok().filter(|g| *g > 0);
        let ngay = NaiveDate::parse_from_str(cot(d, "ngay_dang"), "%Y-%m-%d").ok();
        let (Some(gia_goi), Some(ngay_dang)) = (gia, ngay) else {
            kq.bo_qua += 1;
            continue;
        };
        let ma = cot(d, "ma_goi");
        let (nha_thau, gia_trung) = trung.remove(ma).unwrap_or_default();
        let g = GoiCongKhai {
            ma: ma.into(),
            ten: gon(cot(d, "ten")),
            ben_moi_thau: gon(cot(d, "ben_moi_thau")),
            tinh: cot(d, "tinh").into(),
            loai_viec: cot(d, "loai_viec").into(),
            hinh_thuc: cot(d, "hinh_thuc").into(),
            gia_goi,
            gia_trung,
            ngay_dang,
            so_nha_thau: cot(d, "so_nha_thau").parse().ok(),
            huy: cot(d, "trang_thai") == "Hủy thầu",
            nguon: ten_nguon(cot(d, "ma_nguon")),
            nha_thau,
        };
        luu_goi(&mut tx, &g, false).await?;
        kq.goi += 1;
    }
    let mut chung_nhan: HashMap<String, Vec<String>> = HashMap::new();
    for c in doc_csv(thu_muc, "chung_nhan.csv", false)? {
        chung_nhan
            .entry(cot(&c, "ma_dn").into())
            .or_default()
            .push(cot(&c, "tieu_chuan").into());
    }
    for d in doanh_nghiep.iter().filter(|d| !cot(d, "ten").is_empty()) {
        let n = HoSoNhaThau {
            ten: gon(cot(d, "ten")),
            tinh: cot(d, "tinh").into(),
            chung_nhan: chung_nhan.remove(cot(d, "ma_dn")).unwrap_or_default(),
            la_minh: false,
            nguon: ten_nguon(cot(d, "ma_nguon")),
        };
        luu_nha_thau(&mut tx, &n, false).await?;
        kq.nha_thau += 1;
    }
    tx.commit().await?;
    Ok(kq)
}
