//! Thư viện đề phòng: bản thay thế cất sẵn, có sự cố thì lấy ra nộp ngay.
//!
//! Một bản thay được cho mọi yêu cầu cần giấy tờ cùng tên. Lấy ra dùng thì thành một lần nộp mới,
//! máy soi lại và người khác duyệt lại như mọi lần nộp. Trạng thái tính lúc đọc, không lưu.
use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::dinh_dang::{khoa_ten, ngay};
use crate::doc_tep::LoaiTep;
use crate::kho::nap_pg;
use crate::mo_hinh::ap_dung_sua_doi;
use crate::nguoi_dung::{NguoiDung, can_pool};
use crate::nop::{
    DA_GUI, DANG_GOM, TenTep, TepMoi, doc_nen, kiem_duoc_giao, luu_tep, nhan_tep, nhat_ky, tra_tep,
};
use crate::quy_trinh::{GhiNhatKy, doc_ngay, ghi_nhat_ky, khoa_goi};
use crate::thu_thap::luu::hom_nay_vn;
use crate::web::{AppState, Loi, kiem_xem, o_chu};

/// Báo trước chừng này ngày để kịp xin bản mới.
const SAP_HET_HAN: i64 = 30;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub(crate) struct Ban {
    id: i64,
    loai: String,
    giay_to: String,
    #[serde(skip)]
    goi_id: Option<i64>,
    /// Mã gói, để trống là dùng được cho mọi gói.
    goi: Option<String>,
    dung_khi: String,
    het_han: Option<NaiveDate>,
    nguoi_dung_id: Option<i64>,
    nguoi: Option<String>,
    han: Option<NaiveDate>,
    phong: String,
    #[serde(skip)]
    nguoi_them_id: Option<i64>,
    ten_nguoi_them: String,
    them_luc: DateTime<Utc>,
    ten_tep: Option<String>,
    loai_tep: Option<String>,
    ma_bam: Option<String>,
    ten_nguoi_duyet: Option<String>,
    duyet_luc: Option<DateTime<Utc>>,
    tra_lai: String,
}

/// Chọn mọi cột của `Ban`, nối thêm phần điều kiện.
macro_rules! chon_ban {
    ($duoi:literal) => {
        concat!(
            "select v.id, v.loai, v.giay_to, v.goi_id, g.ma as goi, v.dung_khi, v.het_han, v.nguoi_dung_id, \
             n.ho_ten as nguoi, v.han, v.phong, v.nguoi_them_id, v.ten_nguoi_them, v.them_luc, v.ten_tep, \
             v.loai_tep, v.ma_bam, v.ten_nguoi_duyet, v.duyet_luc, v.tra_lai \
             from thu_vien v left join goi_thau g on g.id = v.goi_id \
             left join nguoi_dung n on n.id = v.nguoi_dung_id ",
            $duoi
        )
    };
}

impl Ban {
    /// Bản soạn phải có người duyệt mới dùng được. Bản thật dùng được ngay, vì lấy ra vẫn phải duyệt lại.
    fn trang_thai(&self, ngay: NaiveDate) -> &'static str {
        if self.loai == "can_xin" {
            "can_xin"
        } else if self.ten_tep.is_none() {
            "chua_co_tep"
        } else if self.het_han.is_some_and(|h| h < ngay) {
            "het_han"
        } else if !self.tra_lai.is_empty() {
            "bi_tra_lai"
        } else if self.loai == "ban_soan" && self.duyet_luc.is_none() {
            "cho_duyet"
        } else {
            "san_sang"
        }
    }

    fn la_cua(&self, nd: &NguoiDung) -> bool {
        self.nguoi_them_id == Some(nd.id) || self.nguoi_dung_id == Some(nd.id)
    }

    fn thay_duoc(&self, giay_to: &str) -> bool {
        khoa_ten(&self.giay_to) == khoa_ten(giay_to)
    }
}

/// Bản dùng được cho gói này: bản của gói và bản chung.
pub(crate) async fn cua_goi(pool: &PgPool, ma: &str) -> Result<Vec<Ban>, Loi> {
    Ok(sqlx::query_as(chon_ban!(
        "where v.goi_id is null or g.ma = $1 order by v.het_han desc nulls first, v.id desc"
    ))
    .bind(ma)
    .fetch_all(pool)
    .await?)
}

/// Khách chỉ thấy bản thuộc gói, không thấy bản chung của công ty.
pub(crate) fn bo_ban_chung(ds: &mut Vec<Ban>) {
    ds.retain(|b| b.goi_id.is_some());
}

/// Gợi ý bản dự phòng cho một đầu giấy tờ. `dung_duoc` là lấy ra nộp được ngay.
pub(crate) fn thay_cho(ds: &[Ban], giay_to: &str, dong_thau: NaiveDate) -> Vec<serde_json::Value> {
    ds.iter()
        .filter(|b| b.thay_duoc(giay_to))
        .map(|b| {
            let tt = b.trang_thai(hom_nay_vn());
            let con_han = b.het_han.is_none_or(|h| h >= dong_thau);
            serde_json::json!({
                "id": b.id, "loai": b.loai, "trang_thai": tt, "dung_khi": b.dung_khi, "ten_tep": b.ten_tep,
                "het_han": b.het_han, "nguoi": b.nguoi, "han": b.han,
                "dung_duoc": tt == "san_sang" && con_han,
            })
        })
        .collect()
}

/// Rút gọn cho agent rà thông báo.
pub(crate) async fn cho_agent(
    pool: &PgPool,
    ma: &str,
) -> Result<Vec<crate::agent_ai::BanDuPhong>, Loi> {
    let nay = hom_nay_vn();
    Ok(cua_goi(pool, ma)
        .await?
        .into_iter()
        .map(|b| crate::agent_ai::BanDuPhong {
            san_sang: b.trang_thai(nay) == "san_sang",
            id: b.id,
            giay_to: b.giay_to,
            het_han: b.het_han,
            nguoi: b.nguoi.unwrap_or_default(),
        })
        .collect())
}

// ---------- Quyền ----------

/// Những điều quyết định người này thấy và duyệt được bản nào.
struct Tam {
    goi_cua_toi: Vec<i64>,
    goi_lam_chu: Vec<i64>,
    /// Giấy tờ được giao cho mình, hoặc thuộc gói mình làm chủ.
    giay_to: Vec<(i64, String)>,
}

impl Tam {
    async fn nap(pool: &PgPool, nd: &NguoiDung) -> Result<Self, Loi> {
        let tv: Vec<(i64, bool)> =
            sqlx::query_as("select goi_id, chu_du_an from goi_thanh_vien where nguoi_dung_id = $1")
                .bind(nd.id)
                .fetch_all(pool)
                .await?;
        let goi_lam_chu: Vec<i64> = tv.iter().filter(|t| t.1).map(|t| t.0).collect();
        let giay_to = sqlx::query_as(
            "select goi_id, giay_to from yeu_cau where nguoi_dung_id = $1 or goi_id = any($2)",
        )
        .bind(nd.id)
        .bind(&goi_lam_chu)
        .fetch_all(pool)
        .await?;
        Ok(Self {
            goi_cua_toi: tv.iter().map(|t| t.0).collect(),
            goi_lam_chu,
            giay_to,
        })
    }

    fn lam_chu(&self, b: &Ban) -> bool {
        b.goi_id.is_some_and(|g| self.goi_lam_chu.contains(&g))
    }

    fn thay(&self, nd: &NguoiDung, b: &Ban) -> bool {
        let trong_goi =
            // Bản chung của công ty không thuộc gói nào nên khách không thấy.
            nd.co("xem_moi_goi") || b.goi_id.map_or(!nd.chi_xem, |g| self.goi_cua_toi.contains(&g));
        trong_goi
            && (nd.co("xem_ca_ho_so")
                || self.lam_chu(b)
                || b.la_cua(nd)
                || b.phong == nd.phong
                || self
                    .giay_to
                    .iter()
                    .any(|(g, ten)| b.goi_id.is_none_or(|x| x == *g) && b.thay_duoc(ten)))
    }

    fn duyet(&self, nd: &NguoiDung, b: &Ban) -> bool {
        (nd.co("duyet_giay_to") || self.lam_chu(b)) && !b.la_cua(nd)
    }
}

async fn tim(pool: &PgPool, nd: &NguoiDung, id: i64) -> Result<(Ban, Tam), Loi> {
    let khong_co = || Loi::KhongCo("Không có bản này trong thư viện".into());
    let b: Ban = sqlx::query_as(chon_ban!("where v.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(khong_co)?;
    let tam = Tam::nap(pool, nd).await?;
    if tam.thay(nd, &b) {
        Ok((b, tam))
    } else {
        Err(khong_co())
    }
}

async fn ghi(
    db: impl sqlx::PgExecutor<'_>,
    nd: &NguoiDung,
    goi_id: Option<i64>,
    viec: &str,
    ghi_chu: &str,
) -> Result<(), Loi> {
    ghi_nhat_ky(
        db,
        nd,
        GhiNhatKy {
            goi_id,
            viec,
            tu: None,
            den: None,
            ghi_chu,
        },
    )
    .await
}

// ---------- API ----------

#[derive(Deserialize)]
pub struct Loc {
    goi: Option<String>,
}

pub async fn xem(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Query(q): Query<Loc>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    let ds: Vec<Ban> = match &q.goi {
        Some(ma) => {
            kiem_xem(pool, &nd, ma).await?;
            cua_goi(pool, ma).await?
        }
        None => {
            sqlx::query_as(chon_ban!("order by v.giay_to, v.id desc"))
                .fetch_all(pool)
                .await?
        }
    };
    let tam = Tam::nap(pool, &nd).await?;
    let nay = hom_nay_vn();
    let ban = ds
        .iter()
        .filter(|b| tam.thay(&nd, b))
        .map(|b| {
            let tt = b.trang_thai(nay);
            let mut v = serde_json::to_value(b)?;
            v["trang_thai"] = tt.into();
            v["sap_het_han"] = b
                .het_han
                .is_some_and(|h| h >= nay && h <= nay + Duration::days(SAP_HET_HAN))
                .into();
            v["cua_toi"] = b.la_cua(&nd).into();
            v["duyet_duoc"] = (tt == "cho_duyet" && tam.duyet(&nd, b)).into();
            Ok(v)
        })
        .collect::<Result<Vec<_>, serde_json::Error>>()
        .map_err(anyhow::Error::from)?;
    Ok(Json(serde_json::json!({
        "quyen": {"them": nd.co("them_giay_to"), "giao": nd.co("phan_cong")},
        "ban": ban,
    })))
}

#[derive(Deserialize)]
pub struct BanMoi {
    loai: String,
    giay_to: String,
    #[serde(default)]
    goi: Option<String>,
    #[serde(default)]
    dung_khi: String,
    #[serde(default)]
    het_han: Option<String>,
    /// Giao cho người khác đi xin thì cần quyền giao việc. Để trống là tự lo.
    #[serde(default)]
    nguoi_dung_id: Option<i64>,
    #[serde(default)]
    han: Option<String>,
}

fn ngay_neu_co(ten: &str, s: Option<&str>) -> Result<Option<NaiveDate>, Loi> {
    s.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| doc_ngay(ten, s))
        .transpose()
}

/// Ghi một bản vào thư viện. Tệp tải lên sau bằng `tai_tep`.
pub async fn them(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Json(b): Json<BanMoi>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    let nd = match &b.goi {
        Some(ma) => {
            kiem_xem(pool, &nd, ma).await?;
            nd.trong_goi(pool, ma).await?
        }
        None => nd,
    };
    nd.can("them_giay_to")?;
    if !["ban_that", "ban_soan", "can_xin"].contains(&b.loai.as_str()) {
        return Err(Loi::SaiDuLieu("Loại bản dự phòng không hợp lệ".into()));
    }
    let giay_to = o_chu("Thay cho giấy tờ nào", &b.giay_to, 200, true)?;
    let dung_khi = o_chu("Dùng khi nào", &b.dung_khi, 500, false)?;
    let het_han = ngay_neu_co("Ngày hết hạn", b.het_han.as_deref())?;
    let han = ngay_neu_co("Hạn xong", b.han.as_deref())?;
    let nguoi = b.nguoi_dung_id.unwrap_or(nd.id);
    if nguoi != nd.id {
        nd.can("phan_cong")?;
    }
    let mut tx = pool.begin().await?;
    // Người nhận việc phải đang làm và thấy được gói, nếu bản này của riêng một gói.
    let id: Option<(i64, Option<i64>)> = sqlx::query_as(
        "insert into thu_vien (loai, giay_to, goi_id, dung_khi, het_han, nguoi_dung_id, han, phong, nguoi_them_id, ten_nguoi_them) \
         select $1, $2, g.id, $4, $5, n.id, $7, n.phong, $8, $9 from nguoi_dung n \
         left join goi_thau g on g.ma = $3 where n.id = $6 and not n.khoa and ($3::text is null or n.id = $8 \
         or exists (select 1 from goi_thanh_vien t where t.goi_id = g.id and t.nguoi_dung_id = n.id)) returning id, goi_id",
    )
    .bind(&b.loai)
    .bind(&giay_to)
    .bind(&b.goi)
    .bind(&dung_khi)
    .bind(het_han)
    .bind(nguoi)
    .bind(han)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .fetch_optional(&mut *tx)
    .await?;
    let (id, goi_id) = id.ok_or_else(|| {
        Loi::SaiDuLieu("Người này không có trong gói hoặc đã khóa tài khoản".into())
    })?;
    ghi(&mut *tx, &nd, goi_id, "Thêm bản dự phòng", &giay_to).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

/// Tải hoặc thay tệp của một bản. Giấy cần xin có tệp rồi thì thành bản thật. Tệp mới thì duyệt lại.
pub async fn tai_tep(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Query(q): Query<TenTep>,
    than: Body,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let (b, _) = tim(pool, &nd, id).await?;
    if !b.la_cua(&nd) {
        return Err(Loi::KhongCoQuyen(
            "Chỉ người thêm hoặc người được giao mới tải tệp lên được".into(),
        ));
    }
    let t = nhan_tep(&q.ten, than).await?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "update thu_vien set ten_tep = $2, loai_tep = $3, noi_dung = $4, ma_bam = encode(sha256($4), 'hex'), \
         loai = case when loai = 'can_xin' then 'ban_that' else loai end, \
         duyet_luc = null, duyet_boi_id = null, ten_nguoi_duyet = null, tra_lai = '' where id = $1",
    )
    .bind(id)
    .bind(&t.ten)
    .bind(t.loai.ma())
    .bind(&t.noi_dung)
    .execute(&mut *tx)
    .await?;
    let ghi_chu = format!("{}: {}", b.giay_to, t.ten);
    ghi(&mut *tx, &nd, b.goi_id, "Tải tệp dự phòng", &ghi_chu).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn mo_tep(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<Response, Loi> {
    let pool = can_pool(&st)?;
    tim(pool, &nd, id).await?;
    let t: Option<(String, String, Vec<u8>)> = sqlx::query_as(
        "select ten_tep, loai_tep, noi_dung from thu_vien where id = $1 and noi_dung is not null",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let (ten, loai, noi_dung) = t.ok_or_else(|| Loi::KhongCo("Bản này chưa có tệp".into()))?;
    tra_tep(&ten, &loai, noi_dung)
}

#[derive(Deserialize)]
pub struct DuyetBan {
    /// Mã băm của tệp người duyệt đang xem. Tệp vừa bị thay thì từ chối.
    ma_bam: String,
    dat: bool,
    #[serde(default)]
    ghi_chu: String,
}

pub async fn duyet(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Json(d): Json<DuyetBan>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let (b, tam) = tim(pool, &nd, id).await?;
    if !tam.duyet(&nd, &b) {
        return Err(Loi::KhongCoQuyen(
            "Bản này cần trưởng phòng, giám đốc hoặc chủ dự án khác người thêm duyệt".into(),
        ));
    }
    let ghi_chu = o_chu("Cần sửa gì", &d.ghi_chu, 1000, !d.dat)?;
    let mut tx = pool.begin().await?;
    let n = sqlx::query(
        "update thu_vien set tra_lai = case when $3 then '' else $4 end, duyet_luc = case when $3 then now() end, \
         duyet_boi_id = case when $3 then $5 end, ten_nguoi_duyet = case when $3 then $6 end \
         where id = $1 and ma_bam = $2",
    )
    .bind(id)
    .bind(&d.ma_bam)
    .bind(d.dat)
    .bind(&ghi_chu)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(Loi::XungDot(
            "Tệp vừa được thay, tải lại trang để xem".into(),
        ));
    }
    let viec = if d.dat {
        "Duyệt bản dự phòng"
    } else {
        "Trả lại bản dự phòng"
    };
    ghi(&mut *tx, &nd, b.goi_id, viec, &b.giay_to).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Xóa khỏi thư viện. Những lần đã lấy ra nộp vẫn giữ tệp riêng.
pub async fn xoa(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let (b, tam) = tim(pool, &nd, id).await?;
    if b.nguoi_them_id != Some(nd.id) && !tam.duyet(&nd, &b) {
        return Err(Loi::KhongCoQuyen(
            "Chỉ người thêm hoặc người duyệt mới xóa được".into(),
        ));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("delete from thu_vien where id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    ghi(&mut *tx, &nd, b.goi_id, "Xóa bản dự phòng", &b.giay_to).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Thay {
    thu_vien_id: i64,
}

/// Người được giao lấy một bản ra nộp thay bản đang dùng.
pub async fn thay(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, yc)): Path<(String, String)>,
    Json(q): Json<Thay>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    kiem_duoc_giao(pool, &nd, &ma, &yc).await?;
    tim(pool, &nd, q.thu_vien_id).await?;
    let dl = nap_pg(pool, &ma)
        .await?
        .ok_or_else(|| Loi::KhongCo(format!("Không có gói thầu {ma}")))?;
    let dong_thau = ap_dung_sua_doi(&dl.ho_so.goi, &dl.ho_so.sua_doi).ngay_dong_thau;

    let mut tx = pool.begin().await?;
    let goi = khoa_goi(&mut tx, &ma, &DANG_GOM, DA_GUI).await?;
    kiem_duoc_giao(&mut *tx, &nd, &ma, &yc).await?;
    // Khóa bản này để tệp không bị thay giữa lúc kiểm và lúc chép.
    let b: Ban = sqlx::query_as(chon_ban!("where v.id = $1 for share of v"))
        .bind(q.thu_vien_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| Loi::KhongCo("Không có bản này trong thư viện".into()))?;
    let giay_to: String =
        sqlx::query_scalar("select giay_to from yeu_cau where goi_id = $1 and ma = $2")
            .bind(goi)
            .bind(&yc)
            .fetch_one(&mut *tx)
            .await?;
    if !b.thay_duoc(&giay_to) || b.goi_id.is_some_and(|g| g != goi) {
        return Err(Loi::SaiDuLieu(format!(
            "Bản này thay cho {}, không dùng cho {giay_to} của gói này được",
            b.giay_to
        )));
    }
    match b.trang_thai(hom_nay_vn()) {
        "san_sang" => {}
        "cho_duyet" => return Err(Loi::XungDot("Bản này chưa được duyệt".into())),
        "bi_tra_lai" => return Err(Loi::XungDot("Bản này bị trả lại, cần sửa trước".into())),
        "het_han" => return Err(Loi::XungDot("Bản này đã hết hạn".into())),
        _ => return Err(Loi::XungDot("Bản này chưa có tệp".into())),
    }
    if let Some(h) = b.het_han.filter(|h| *h < dong_thau) {
        return Err(Loi::XungDot(format!(
            "Bản này hết hạn {}, trước ngày đóng thầu {}",
            ngay(h),
            ngay(dong_thau)
        )));
    }
    let (ten, loai, noi_dung): (String, String, Vec<u8>) =
        sqlx::query_as("select ten_tep, loai_tep, noi_dung from thu_vien where id = $1")
            .bind(b.id)
            .fetch_one(&mut *tx)
            .await?;
    let loai = LoaiTep::tu_ma(&loai).ok_or_else(|| anyhow::anyhow!("loại tệp lạ"))?;
    let t = TepMoi {
        ten,
        loai,
        noi_dung,
    };
    let (id, lan_nop) = luu_tep(&mut tx, &nd, goi, Some(&yc), &t).await?;
    sqlx::query("update tep set thu_vien_id = $2 where id = $1")
        .bind(id)
        .bind(b.id)
        .execute(&mut *tx)
        .await?;
    let ghi_chu = format!("{yc}, lần {lan_nop}: {}", t.ten);
    nhat_ky(&mut tx, &nd, goi, "Thay bằng bản dự phòng", &ghi_chu).await?;
    tx.commit().await?;
    tokio::spawn(doc_nen(pool.clone(), id));
    let kq = serde_json::json!({ "id": id, "lan_nop": lan_nop });
    Ok((StatusCode::CREATED, Json(kq)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ban() -> Ban {
        Ban {
            id: 1,
            loai: "ban_soan".into(),
            giay_to: "Kế hoạch  triển khai".into(),
            goi_id: None,
            goi: None,
            dung_khi: String::new(),
            het_han: None,
            nguoi_dung_id: None,
            nguoi: None,
            han: None,
            phong: "Kỹ thuật".into(),
            nguoi_them_id: None,
            ten_nguoi_them: String::new(),
            them_luc: Utc::now(),
            ten_tep: Some("a.docx".into()),
            loai_tep: Some("docx".into()),
            ma_bam: Some("x".into()),
            ten_nguoi_duyet: None,
            duyet_luc: None,
            tra_lai: String::new(),
        }
    }

    #[test]
    fn trang_thai_tung_loai() {
        let d = |n| NaiveDate::from_ymd_opt(2027, 1, n).unwrap();
        let mut b = ban();
        assert_eq!(b.trang_thai(d(10)), "cho_duyet");
        b.duyet_luc = Some(Utc::now());
        assert_eq!(b.trang_thai(d(10)), "san_sang");
        b.het_han = Some(d(10));
        assert_eq!(b.trang_thai(d(10)), "san_sang", "ngày cuối vẫn còn hạn");
        assert_eq!(b.trang_thai(d(11)), "het_han");
        b.ten_tep = None;
        assert_eq!(b.trang_thai(d(11)), "chua_co_tep");
        b.loai = "can_xin".into();
        assert_eq!(b.trang_thai(d(11)), "can_xin");
        let mut b = ban();
        b.loai = "ban_that".into();
        assert_eq!(b.trang_thai(d(10)), "san_sang");
        assert!(b.thay_duoc(" kế hoạch triển khai "));
        assert!(!b.thay_duoc("Kế hoạch"));
    }

    /// Bản còn hạn hôm nay nhưng hết trước ngày đóng thầu thì không gợi ý là dùng được.
    #[test]
    fn goi_y_theo_ngay_dong_thau() {
        let mut b = ban();
        b.loai = "ban_that".into();
        b.het_han = Some(hom_nay_vn() + Duration::days(5));
        let ds = [b];
        let co = |n| {
            thay_cho(&ds, "Kế hoạch triển khai", hom_nay_vn() + Duration::days(n))[0]["dung_duoc"]
                .clone()
        };
        assert_eq!(co(5), true);
        assert_eq!(co(6), false);
        assert!(thay_cho(&ds, "Giấy khác", hom_nay_vn()).is_empty());
    }
}
