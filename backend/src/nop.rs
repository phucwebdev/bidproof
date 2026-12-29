//! Nộp giấy tờ theo từng yêu cầu: tải tệp, đọc nền, soi, trả lời nghi vấn, duyệt.
//!
//! Người được giao nộp tệp. Máy đọc chữ, thử các tình huống và ghi nghi vấn. Người nộp xử lý xong
//! thì trưởng phòng, giám đốc hoặc chủ dự án duyệt; không ai duyệt giấy tờ của chính mình.
//! Trạng thái của một đầu giấy tờ luôn tính từ tệp và nghi vấn, không lưu riêng.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum::Json;
use axum::body::{Body, to_bytes};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use tokio::sync::Semaphore;

use crate::doc_tep::{LoaiTep, lay_chu};
use crate::kho::{DuLieuGoi, nap_pg};
use crate::mo_hinh::{YeuCau, ap_dung_sua_doi};
use crate::nguoi_dung::{NguoiDung, can_pool};
use crate::quy_tac::doc_so_lieu::{SoLieu, doc_bao_lanh, doc_han};
use crate::quy_tac::soi::{GiayNop, LoaiGiay, Muc, can_tra_loi, co_so_lieu, loai_giay, soi};
use crate::quy_trinh::{BaoLanhMoi, GhiNhatKy, doc_ngay, ghi_nhat_ky, khoa_goi};
use crate::thu_vien;
use crate::web::{AppState, Loi, kiem_xem, o_chu};

const TEP_TOI_DA: usize = 20 * 1024 * 1024;
/// Quá thời gian này thì coi như không đọc được, để một tệp hỏng không chặn các tệp sau.
const DOC_TOI_DA: Duration = Duration::from_secs(120);
const SO_LAN_DOC: i32 = 3;

/// Nộp và duyệt chỉ khi hồ sơ chưa gửi rà soát, để hồ sơ đã soát không đổi mà không soát lại.
pub(crate) const DANG_GOM: [&str; 3] = ["doc_yeu_cau", "cho_quyet_dinh", "chuan_bi"];
pub(crate) const DA_GUI: &str =
    "Hồ sơ đã gửi rà soát. Muốn đổi giấy tờ thì trả lại bước chuẩn bị trước";

/// Mã dòng ghi lý do người duyệt trả lại. Soi lại không xóa dòng này.
const TRA_LAI: &str = "tra_lai";

// ---------- Tải tệp ----------

#[derive(Deserialize)]
pub struct TenTep {
    #[serde(default)]
    pub(crate) ten: String,
}

pub(crate) struct TepMoi {
    pub(crate) ten: String,
    pub(crate) loai: LoaiTep,
    pub(crate) noi_dung: Vec<u8>,
}

/// Gọi sau khi đã kiểm quyền, để người không có quyền không bắt máy chủ nhận 20 MB.
pub(crate) async fn nhan_tep(ten: &str, than: Body) -> Result<TepMoi, Loi> {
    let ten = o_chu("Tên tệp", ten, 200, true)?;
    if ten.contains(['/', '\\']) || ten.chars().any(char::is_control) {
        return Err(Loi::SaiDuLieu("Tên tệp có ký tự không hợp lệ".into()));
    }
    let noi_dung = to_bytes(than, TEP_TOI_DA)
        .await
        .map_err(|_| Loi::SaiDuLieu("Tệp quá 20 MB hoặc gửi bị ngắt giữa chừng".into()))?;
    let loai = LoaiTep::nhan_biet(&noi_dung)
        .ok_or_else(|| Loi::SaiDuLieu("Chỉ nhận tệp PDF hoặc DOCX".into()))?;
    Ok(TepMoi {
        ten,
        loai,
        noi_dung: noi_dung.into(),
    })
}

pub(crate) async fn luu_tep(
    tx: &mut PgConnection,
    nd: &NguoiDung,
    goi: i64,
    yc: Option<&str>,
    t: &TepMoi,
) -> Result<(i64, i32), Loi> {
    Ok(sqlx::query_as(
        "insert into tep (goi_id, yeu_cau_ma, lan_nop, ten, loai, kich_thuoc, ma_bam, noi_dung, nguoi_nop_id, ten_nguoi_nop) \
         select $1, $2, coalesce(max(lan_nop), 0) + 1, $3, $4, octet_length($5), encode(sha256($5), 'hex'), $5, $6, $7 \
         from tep where goi_id = $1 and yeu_cau_ma is not distinct from $2 returning id, lan_nop",
    )
    .bind(goi)
    .bind(yc)
    .bind(&t.ten)
    .bind(t.loai.ma())
    .bind(&t.noi_dung)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .fetch_one(tx)
    .await?)
}

/// Hồ sơ mời thầu của gói.
pub async fn tai_ho_so_moi_thau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Query(q): Query<TenTep>,
    than: Body,
) -> Result<impl IntoResponse, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let t = nhan_tep(&q.ten, than).await?;
    let mut tx = pool.begin().await?;
    let goi = khoa_goi(&mut tx, &ma, &DANG_GOM, DA_GUI).await?;
    let (id, lan_nop) = luu_tep(&mut tx, &nd, goi, None, &t).await?;
    nhat_ky(&mut tx, &nd, goi, "Tải hồ sơ mời thầu", &t.ten).await?;
    tx.commit().await?;
    tokio::spawn(doc_nen(pool.clone(), id));
    let kq = serde_json::json!({ "id": id, "lan_nop": lan_nop });
    Ok((StatusCode::CREATED, Json(kq)))
}

pub async fn nop(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, yc)): Path<(String, String)>,
    Query(q): Query<TenTep>,
    than: Body,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    kiem_duoc_giao(pool, &nd, &ma, &yc).await?;
    let t = nhan_tep(&q.ten, than).await?;
    let mut tx = pool.begin().await?;
    let goi = khoa_goi(&mut tx, &ma, &DANG_GOM, DA_GUI).await?;
    // Có thể vừa bị giao cho người khác trong lúc tải tệp.
    kiem_duoc_giao(&mut *tx, &nd, &ma, &yc).await?;
    let (id, lan_nop) = luu_tep(&mut tx, &nd, goi, Some(&yc), &t).await?;
    let ghi = format!("{yc}, lần {lan_nop}: {}", t.ten);
    nhat_ky(&mut tx, &nd, goi, "Nộp giấy tờ", &ghi).await?;
    tx.commit().await?;
    tokio::spawn(doc_nen(pool.clone(), id));
    let kq = serde_json::json!({ "id": id, "lan_nop": lan_nop });
    Ok((StatusCode::CREATED, Json(kq)))
}

pub(crate) async fn nhat_ky(
    tx: &mut PgConnection,
    nd: &NguoiDung,
    goi: i64,
    viec: &str,
    ghi_chu: &str,
) -> Result<(), Loi> {
    ghi_nhat_ky(
        tx,
        nd,
        GhiNhatKy {
            goi_id: Some(goi),
            viec,
            tu: None,
            den: None,
            ghi_chu,
        },
    )
    .await
}

pub(crate) async fn kiem_duoc_giao<'e>(
    db: impl sqlx::PgExecutor<'e>,
    nd: &NguoiDung,
    ma: &str,
    yc: &str,
) -> Result<(), Loi> {
    let giao: Option<Option<i64>> = sqlx::query_scalar(
        "select y.nguoi_dung_id from yeu_cau y join goi_thau g on g.id = y.goi_id where g.ma = $1 and y.ma = $2",
    )
    .bind(ma)
    .bind(yc)
    .fetch_optional(db)
    .await?;
    match giao {
        None => Err(Loi::KhongCo(format!("Không có yêu cầu {yc}"))),
        Some(id) if id == Some(nd.id) => Ok(()),
        Some(_) => Err(Loi::KhongCoQuyen("Giấy tờ này không giao cho bạn".into())),
    }
}

/// Mở tệp gốc. Người không thấy yêu cầu thì cũng không mở được tệp của yêu cầu đó.
pub async fn mo_tep(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<Response, Loi> {
    #[derive(sqlx::FromRow)]
    struct Dong {
        ma: String,
        ten: String,
        loai: String,
        nguoi_nop_id: Option<i64>,
        phong: Option<String>,
        nguoi_dung_id: Option<i64>,
    }
    let pool = can_pool(&st)?;
    let khong_co = || Loi::KhongCo("Không có tệp này".into());
    let t: Dong = sqlx::query_as(
        "select g.ma, t.ten, t.loai, t.nguoi_nop_id, y.phong, y.nguoi_dung_id from tep t \
         join goi_thau g on g.id = t.goi_id left join yeu_cau y on y.goi_id = t.goi_id and y.ma = t.yeu_cau_ma \
         where t.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(khong_co)?;
    kiem_xem(pool, &nd, &t.ma).await.map_err(|e| match e {
        Loi::KhongCo(_) => khong_co(),
        e => e,
    })?;
    let nd = nd.trong_goi(pool, &t.ma).await?;
    // Không có phòng nghĩa là hồ sơ mời thầu, ai trong gói cũng xem được.
    let duoc = nd.co("xem_ca_ho_so")
        || t.nguoi_nop_id == Some(nd.id)
        || t.nguoi_dung_id == Some(nd.id)
        || t.phong.is_none_or(|p| p == nd.phong);
    if !duoc {
        return Err(khong_co());
    }
    let noi_dung: Vec<u8> = sqlx::query_scalar("select noi_dung from tep where id = $1")
        .bind(id)
        .fetch_one(pool)
        .await?;
    tra_tep(&t.ten, &t.loai, noi_dung)
}

/// Trả tệp gốc cho trình duyệt: PDF mở ngay, DOCX tải về.
pub(crate) fn tra_tep(ten: &str, loai: &str, noi_dung: Vec<u8>) -> Result<Response, Loi> {
    let loai = LoaiTep::tu_ma(loai).context("loại tệp lạ")?;
    let cach = if loai == LoaiTep::Pdf {
        "inline"
    } else {
        "attachment"
    };
    let ten: String = ten
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    let dat = HeaderValue::from_str(&format!("{cach}; filename*=UTF-8''{ten}"))
        .map_err(anyhow::Error::from)?;
    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(loai.mime())),
            (header::CONTENT_DISPOSITION, dat),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            ),
        ],
        noi_dung,
    )
        .into_response())
}

// ---------- Đọc nền và soi ----------

/// Đọc PDF tốn bộ nhớ, máy chủ nhỏ nên mỗi lúc chỉ đọc một tệp.
static DANG_DOC: Semaphore = Semaphore::const_new(1);

/// Đọc một tệp đang chờ. Lỗi thì ghi log; vòng `chay_nen` sẽ thử lại.
pub(crate) async fn doc_nen(pool: PgPool, id: i64) {
    let _cho = DANG_DOC.acquire().await.expect("semaphore không đóng");
    if let Err(e) = doc_mot_tep(&pool, id).await {
        tracing::error!("đọc tệp {id}: {e:#}");
    }
}

/// Đọc nốt các tệp còn dở khi máy chủ khởi động lại hoặc lần đọc trước lỗi.
pub fn chay_nen(pool: PgPool) {
    tokio::spawn(async move {
        loop {
            let cho: Result<Vec<i64>, _> = sqlx::query_scalar(
                "select id from tep where trang_thai = 'cho_doc' or (trang_thai = 'dang_doc' and doc_luc < now() - interval '5 minutes') order by id limit 20",
            )
            .fetch_all(&pool)
            .await;
            match cho {
                Ok(ds) => {
                    for id in ds {
                        doc_nen(pool.clone(), id).await;
                    }
                }
                Err(e) => tracing::warn!("tìm tệp chờ đọc: {e:#}"),
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}

async fn doc_mot_tep(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    // Nhận việc bằng một câu lệnh, nên hai máy chủ không cùng đọc một tệp.
    #[derive(sqlx::FromRow)]
    struct Nhan {
        ma: String,
        yeu_cau_ma: Option<String>,
        loai: String,
        so_lan_doc: i32,
        noi_dung: Vec<u8>,
    }
    let nhan: Option<Nhan> = sqlx::query_as(
        "update tep t set trang_thai = 'dang_doc', doc_luc = now(), so_lan_doc = so_lan_doc + 1 from goi_thau g \
         where t.id = $1 and g.id = t.goi_id and (t.trang_thai = 'cho_doc' \
         or (t.trang_thai = 'dang_doc' and t.doc_luc < now() - interval '5 minutes')) \
         returning g.ma, t.yeu_cau_ma, t.loai, t.so_lan_doc, t.noi_dung",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(Nhan {
        ma,
        yeu_cau_ma: yc,
        loai,
        so_lan_doc: lan,
        noi_dung,
    }) = nhan
    else {
        return Ok(());
    };
    let loai = LoaiTep::tu_ma(&loai).context("loại tệp lạ")?;
    // Thư viện đọc PDF có thể panic với tệp hỏng; spawn_blocking biến panic thành lỗi.
    // Đã làm sập máy chủ nhiều lần thì thôi không đọc nữa.
    let doc = if lan > SO_LAN_DOC {
        Err(anyhow::anyhow!("đã thử {SO_LAN_DOC} lần"))
    } else {
        let viec = tokio::task::spawn_blocking(move || lay_chu(&noi_dung, loai));
        match tokio::time::timeout(DOC_TOI_DA, viec).await {
            Ok(Ok(kq)) => kq,
            Ok(Err(e)) => Err(e.into()),
            Err(_) => Err(anyhow::anyhow!("quá {} giây", DOC_TOI_DA.as_secs())),
        }
    };
    let (trang, trang_thai) = match doc {
        Ok(t) => (t, "da_doc"),
        Err(e) => {
            tracing::warn!("không đọc được tệp {id}: {e:#}");
            (Vec::new(), "loi")
        }
    };

    let dl = nap_pg(pool, &ma).await?.context("gói đã bị xóa")?;
    let mut tx = pool.begin().await?;
    sqlx::query("delete from tep_trang where tep_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "insert into tep_trang (tep_id, trang, chu, cach_doc) \
         select $1, n, chu, case when chu = '' then 'chua_doc_duoc' else 'co_san' end \
         from unnest($2::text[]) with ordinality as t(chu, n)",
    )
    .bind(id)
    .bind(&trang)
    .execute(&mut *tx)
    .await?;
    let co_so_trang = loai == LoaiTep::Pdf;
    let y = yc.and_then(|yc| dl.ho_so.goi.yeu_cau.iter().find(|y| y.ma == yc));
    let so_lieu = match y.map(loai_giay) {
        Some(LoaiGiay::BaoLanh) => {
            let mut s = doc_bao_lanh(&trang, co_so_trang);
            // Hai điều này thuộc về gói và công ty, không nằm trong thư, nên giữ câu trả lời đã có.
            if let Some(b) = &mut s.bao_lanh {
                b.ngay_phat_hanh = dl.ho_so.bao_lanh.ngay_phat_hanh;
                b.nop_gap_ba = dl.ho_so.bao_lanh.nop_gap_ba;
            }
            s
        }
        Some(LoaiGiay::CoHan) => doc_han(&trang, co_so_trang),
        _ => SoLieu::default(),
    };
    sqlx::query(
        "update tep set trang_thai = $2, so_trang = $3, so_lieu = $4::jsonb, da_kiem_so = false where id = $1",
    )
    .bind(id)
    .bind(trang_thai)
    .bind((co_so_trang && trang_thai == "da_doc").then_some(trang.len() as i32))
    .bind(serde_json::to_string(&so_lieu)?)
    .execute(&mut *tx)
    .await?;
    if let Some(y) = y {
        soi_lai(&mut tx, &dl, y, id).await?;
    }
    // Đọc xong và có nghi vấn trong cùng một lần ghi: không có lúc nào tệp chưa soi mà đã chờ duyệt.
    tx.commit().await?;
    Ok(())
}

/// Soi tệp với dữ liệu mới nhất của gói. Nghi vấn không đổi thì giữ câu trả lời.
/// Giấy tờ đã duyệt mà nay có mức đỏ thì phải duyệt lại.
async fn soi_lai(
    tx: &mut PgConnection,
    dl: &DuLieuGoi,
    yc: &YeuCau,
    tep: i64,
) -> anyhow::Result<()> {
    let (loai, so_lieu): (String, String) =
        sqlx::query_as("select loai, so_lieu::text from tep where id = $1 for update")
            .bind(tep)
            .fetch_one(&mut *tx)
            .await?;
    let trang: Vec<String> =
        sqlx::query_scalar("select chu from tep_trang where tep_id = $1 order by trang")
            .bind(tep)
            .fetch_all(&mut *tx)
            .await?;
    let goi = ap_dung_sua_doi(&dl.ho_so.goi, &dl.ho_so.sua_doi);
    let kq = soi(&GiayNop {
        yc,
        goi: &goi,
        nhan_su: &dl.ho_so.nhan_su,
        so_lieu: &serde_json::from_str(&so_lieu).context("đọc số liệu của tệp")?,
        trang: &trang,
        co_so_trang: loai == LoaiTep::Pdf.ma(),
    });
    let ma: Vec<&str> = kq.iter().map(|n| n.ma.as_str()).collect();
    sqlx::query("delete from nghi_van where tep_id = $1 and ma <> all($2) and ma <> $3")
        .bind(tep)
        .bind(&ma)
        .bind(TRA_LAI)
        .execute(&mut *tx)
        .await?;
    for (i, n) in kq.iter().enumerate() {
        sqlx::query(
            "insert into nghi_van as v (tep_id, ma, muc, can_cu, tieu_de, noi_dung, trang, doan, thu_tu) \
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9) on conflict (tep_id, ma) do update set \
             tra_loi = case when (v.muc, v.noi_dung) = (excluded.muc, excluded.noi_dung) then v.tra_loi else '' end, \
             nguoi_tra_loi = case when (v.muc, v.noi_dung) = (excluded.muc, excluded.noi_dung) then v.nguoi_tra_loi end, \
             tra_loi_luc = case when (v.muc, v.noi_dung) = (excluded.muc, excluded.noi_dung) then v.tra_loi_luc end, \
             muc = excluded.muc, can_cu = excluded.can_cu, tieu_de = excluded.tieu_de, noi_dung = excluded.noi_dung, \
             trang = excluded.trang, doan = excluded.doan, thu_tu = excluded.thu_tu",
        )
        .bind(tep)
        .bind(&n.ma)
        .bind(n.muc.ma())
        .bind(n.can_cu)
        .bind(&n.tieu_de)
        .bind(&n.noi_dung)
        .bind(n.trang)
        .bind(&n.doan)
        .bind(i as i32 + 1)
        .execute(&mut *tx)
        .await?;
    }
    if kq.iter().any(|n| n.muc == Muc::Do) {
        bo_duyet(tx, tep).await?;
    }
    Ok(())
}

async fn bo_duyet(tx: &mut PgConnection, tep: i64) -> sqlx::Result<()> {
    sqlx::query(
        "update tep set duyet_luc = null, duyet_boi_id = null, ten_nguoi_duyet = null where id = $1",
    )
    .bind(tep)
    .execute(&mut *tx)
    .await?;
    sqlx::query("update giay_to set da_xem = false where tep_id = $1")
        .bind(tep)
        .execute(tx)
        .await?;
    Ok(())
}

// ---------- Xem ----------

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
struct TepHien {
    id: i64,
    #[serde(skip)]
    yeu_cau_ma: Option<String>,
    lan_nop: i32,
    ten: String,
    loai: String,
    kich_thuoc: i64,
    trang_thai: String,
    so_trang: Option<i32>,
    #[serde(skip)]
    so_lieu: String,
    da_kiem_so: bool,
    #[serde(skip)]
    nguoi_nop_id: Option<i64>,
    ten_nguoi_nop: String,
    nop_luc: DateTime<Utc>,
    ten_nguoi_duyet: Option<String>,
    duyet_luc: Option<DateTime<Utc>>,
}

/// Chọn mọi cột của `TepHien`, nối thêm phần điều kiện.
macro_rules! chon_tep {
    ($duoi:literal) => {
        concat!(
            "select t.id, t.yeu_cau_ma, t.lan_nop, t.ten, t.loai, t.kich_thuoc, t.trang_thai, t.so_trang, \
             t.so_lieu::text as so_lieu, t.da_kiem_so, t.nguoi_nop_id, t.ten_nguoi_nop, t.nop_luc, \
             t.ten_nguoi_duyet, t.duyet_luc from tep t ",
            $duoi
        )
    };
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
struct NghiVanHien {
    id: i64,
    #[serde(skip)]
    tep_id: i64,
    ma: String,
    muc: String,
    can_cu: Option<String>,
    tieu_de: String,
    noi_dung: String,
    trang: Option<i32>,
    doan: String,
    tra_loi: String,
    nguoi_tra_loi: Option<String>,
    #[sqlx(skip)]
    can_tra_loi: bool,
}

const COT_NGHI_VAN: &str = "select id, tep_id, ma, muc, can_cu, tieu_de, noi_dung, trang, doan, tra_loi, nguoi_tra_loi \
    from nghi_van where tep_id = any($1) \
    order by array_position(array['do','xam','vang','dat'], muc), thu_tu, id";

async fn nghi_van_cua<'e>(
    db: impl sqlx::PgExecutor<'e>,
    tep: &[i64],
) -> sqlx::Result<Vec<NghiVanHien>> {
    let mut ds: Vec<NghiVanHien> = sqlx::query_as(COT_NGHI_VAN).bind(tep).fetch_all(db).await?;
    for n in &mut ds {
        n.can_tra_loi = can_tra_loi(&n.muc, n.can_cu.as_deref());
    }
    Ok(ds)
}

/// Năm trạng thái của một đầu giấy tờ, tính từ lần nộp mới nhất.
fn trang_thai(yc: &YeuCau, tep: Option<&TepHien>, nghi_van: &[NghiVanHien]) -> &'static str {
    let Some(t) = tep else { return "chua_nop" };
    if matches!(t.trang_thai.as_str(), "cho_doc" | "dang_doc") {
        return "dang_doc";
    }
    if t.duyet_luc.is_some() {
        return "da_duyet";
    }
    let vuong = nghi_van
        .iter()
        .any(|n| n.muc == "do" || (n.can_tra_loi && n.tra_loi.is_empty()));
    if vuong || (co_so_lieu(loai_giay(yc)) && !t.da_kiem_so) {
        "con_nghi_van"
    } else {
        "cho_duyet"
    }
}

/// Mọi đầu giấy tờ người này được xem trong gói, kèm tệp mới nhất và nghi vấn.
pub async fn xem(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let nd = nd.trong_goi(pool, &ma).await?;
    let dl = nap_pg(pool, &ma)
        .await?
        .ok_or_else(|| Loi::KhongCo(format!("Không có gói thầu {ma}")))?;
    let dong_thau = ap_dung_sua_doi(&dl.ho_so.goi, &dl.ho_so.sua_doi).ngay_dong_thau;
    let han_nop: HashMap<String, NaiveDate> = sqlx::query_as::<_, (String, NaiveDate)>(
        "select y.ma, y.han_nop from yeu_cau y join goi_thau g on g.id = y.goi_id where g.ma = $1 and y.han_nop is not null",
    )
    .bind(&ma)
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    let tep: Vec<TepHien> = sqlx::query_as(chon_tep!(
        "join goi_thau g on g.id = t.goi_id where g.ma = $1 order by t.lan_nop desc"
    ))
    .bind(&ma)
    .fetch_all(pool)
    .await?;
    let (ho_so, tep): (Vec<_>, Vec<_>) = tep.into_iter().partition(|t| t.yeu_cau_ma.is_none());
    let mut theo_yc: HashMap<String, Vec<TepHien>> = HashMap::new();
    for t in tep {
        theo_yc
            .entry(t.yeu_cau_ma.clone().unwrap_or_default())
            .or_default()
            .push(t);
    }
    let moi_nhat: Vec<i64> = theo_yc.values().map(|v| v[0].id).collect();
    let mut nghi_van: HashMap<i64, Vec<NghiVanHien>> = HashMap::new();
    for n in nghi_van_cua(pool, &moi_nhat).await? {
        nghi_van.entry(n.tep_id).or_default().push(n);
    }
    let mut du_phong = thu_vien::cua_goi(pool, &ma).await?;
    if nd.chi_xem {
        thu_vien::bo_ban_chung(&mut du_phong);
    }
    let duyet = nd.co("duyet_giay_to");
    let mut giay_to = Vec::new();
    for yc in &dl.ho_so.goi.yeu_cau {
        let cua_toi = yc.nguoi_dung_id == Some(nd.id);
        if !(nd.co("xem_ca_ho_so") || cua_toi || yc.phong == nd.phong) {
            continue;
        }
        let cac_lan = theo_yc.remove(&yc.ma).unwrap_or_default();
        let t = cac_lan.first();
        let nv = t.and_then(|t| nghi_van.remove(&t.id)).unwrap_or_default();
        let tt = trang_thai(yc, t, &nv);
        let han = han_nop
            .get(&yc.ma)
            .copied()
            .unwrap_or_else(|| dong_thau - chrono::Duration::days(yc.truoc_dong_thau));
        let so_lieu: Option<serde_json::Value> = t
            .filter(|_| co_so_lieu(loai_giay(yc)))
            .map(|t| serde_json::from_str(&t.so_lieu))
            .transpose()
            .map_err(anyhow::Error::from)?;
        giay_to.push(serde_json::json!({
            "ma": yc.ma, "loai": yc.loai, "nhom": yc.nhom, "noi_dung": yc.noi_dung, "trang": yc.trang,
            "giay_to": yc.giay_to, "phong": yc.phong, "nguoi": yc.nguoi, "nguoi_dung_id": yc.nguoi_dung_id,
            "han": han, "trang_thai": tt, "cua_toi": cua_toi,
            "duyet_duoc": duyet && tt == "cho_duyet" && !cua_toi && t.and_then(|t| t.nguoi_nop_id) != Some(nd.id),
            "tep": t, "so_lieu": so_lieu, "nghi_van": nv,
            "du_phong": thu_vien::thay_cho(&du_phong, &yc.giay_to, dong_thau),
            "lan_truoc": cac_lan.iter().skip(1).map(|t| serde_json::json!({
                "id": t.id, "lan_nop": t.lan_nop, "ten": t.ten, "ten_nguoi_nop": t.ten_nguoi_nop, "nop_luc": t.nop_luc,
            })).collect::<Vec<_>>(),
        }));
    }
    Ok(Json(serde_json::json!({
        "quyen": {"giao": nd.co("phan_cong"), "duyet": duyet, "tai_ho_so_moi_thau": nd.co("sua_yeu_cau")},
        "ho_so_moi_thau": ho_so,
        "giay_to": giay_to,
    })))
}

// ---------- Xử lý nghi vấn và duyệt ----------

/// Tệp mới nhất của một yêu cầu, đã khóa cùng với gói.
struct TepKhoa {
    goi: i64,
    tep: TepHien,
}

async fn khoa_tep(tx: &mut PgConnection, ma: &str, yc: &str, id: i64) -> Result<TepKhoa, Loi> {
    let goi = khoa_goi(&mut *tx, ma, &DANG_GOM, DA_GUI).await?;
    let tep: TepHien = sqlx::query_as(chon_tep!(
        "where t.goi_id = $1 and t.yeu_cau_ma = $2 order by t.lan_nop desc limit 1 for update"
    ))
    .bind(goi)
    .bind(yc)
    .fetch_optional(tx)
    .await?
    .ok_or_else(|| Loi::KhongCo("Chưa nộp tệp nào".into()))?;
    if tep.id != id {
        return Err(Loi::XungDot(
            "Đã có bản nộp mới hơn, tải lại trang để xem".into(),
        ));
    }
    if matches!(tep.trang_thai.as_str(), "cho_doc" | "dang_doc") {
        return Err(Loi::XungDot("Máy đang đọc tệp, chờ một chút".into()));
    }
    Ok(TepKhoa { goi, tep })
}

/// Gói và yêu cầu của một tệp, nếu người này được giao yêu cầu đó.
async fn tep_cua_toi(pool: &PgPool, nd: &NguoiDung, id: i64) -> Result<(String, String), Loi> {
    let khong_co = || Loi::KhongCo("Không có tệp này".into());
    let (ma, yc): (String, String) = sqlx::query_as(
        "select g.ma, t.yeu_cau_ma from tep t join goi_thau g on g.id = t.goi_id where t.id = $1 and t.yeu_cau_ma is not null",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(khong_co)?;
    kiem_xem(pool, nd, &ma).await.map_err(|e| match e {
        Loi::KhongCo(_) => khong_co(),
        e => e,
    })?;
    kiem_duoc_giao(pool, nd, &ma, &yc).await?;
    Ok((ma, yc))
}

fn chua_duyet(t: &TepHien) -> Result<(), Loi> {
    if t.duyet_luc.is_some() {
        Err(Loi::XungDot(
            "Giấy tờ đã duyệt. Muốn đổi thì nộp bản khác".into(),
        ))
    } else {
        Ok(())
    }
}

fn tim_yc<'a>(dl: &'a DuLieuGoi, yc: &str) -> Result<&'a YeuCau, Loi> {
    dl.ho_so
        .goi
        .yeu_cau
        .iter()
        .find(|y| y.ma == yc)
        .ok_or_else(|| Loi::KhongCo(format!("Không có yêu cầu {yc}")))
}

async fn nap_moi(pool: &PgPool, ma: &str) -> Result<DuLieuGoi, Loi> {
    nap_pg(pool, ma)
        .await?
        .ok_or_else(|| Loi::KhongCo(format!("Không có gói thầu {ma}")))
}

#[derive(Deserialize)]
pub struct SoLieuMoi {
    #[serde(default)]
    bao_lanh: Option<BaoLanhMoi>,
    #[serde(default)]
    het_han: Option<String>,
    #[serde(default)]
    khong_thoi_han: bool,
}

/// Người nộp xác nhận hoặc sửa số máy đọc được. Gửi cả bộ số, không gửi riêng từng số.
pub async fn sua_so_lieu(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Json(b): Json<SoLieuMoi>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let (ma, yc) = tep_cua_toi(pool, &nd, id).await?;
    let dl = nap_moi(pool, &ma).await?;
    let y = tim_yc(&dl, &yc)?;
    let mut moi = SoLieu::default();
    match loai_giay(y) {
        LoaiGiay::BaoLanh => {
            let b = b
                .bao_lanh
                .ok_or_else(|| Loi::SaiDuLieu("Thiếu số liệu thư bảo lãnh".into()))?;
            moi.bao_lanh = Some(b.doc()?);
        }
        LoaiGiay::CoHan => {
            moi.het_han = b
                .het_han
                .filter(|s| !s.trim().is_empty())
                .map(|s| doc_ngay("Ngày hết hạn", &s))
                .transpose()?;
            moi.khong_thoi_han = b.khong_thoi_han;
            if moi.khong_thoi_han == moi.het_han.is_some() {
                return Err(Loi::SaiDuLieu(
                    "Nhập ngày hết hạn, hoặc chọn không thời hạn".into(),
                ));
            }
        }
        _ => {
            return Err(Loi::SaiDuLieu(
                "Loại giấy tờ này không có số liệu cần kiểm".into(),
            ));
        }
    }
    let mut tx = pool.begin().await?;
    let k = khoa_tep(&mut tx, &ma, &yc, id).await?;
    kiem_duoc_giao(&mut *tx, &nd, &ma, &yc).await?;
    chua_duyet(&k.tep)?;
    let cu: SoLieu = serde_json::from_str(&k.tep.so_lieu).map_err(anyhow::Error::from)?;
    moi.nguon = giu_nguon(&cu, &moi).map_err(anyhow::Error::from)?;
    sqlx::query("update tep set so_lieu = $2::jsonb, da_kiem_so = true where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&moi).map_err(anyhow::Error::from)?)
        .execute(&mut *tx)
        .await?;
    soi_lai(&mut tx, &dl, y, id).await?;
    nhat_ky(&mut tx, &nd, k.goi, "Kiểm số liệu giấy tờ", &yc).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Số nào người dùng đã sửa thì đoạn trích cũ không còn là nguồn của nó.
fn giu_nguon(
    cu: &SoLieu,
    moi: &SoLieu,
) -> serde_json::Result<indexmap::IndexMap<String, crate::quy_tac::doc_so_lieu::Nguon>> {
    let (a, b) = (serde_json::to_value(cu)?, serde_json::to_value(moi)?);
    let gia_tri = |v: &serde_json::Value, k: &str| {
        let trong_thu = &v["bao_lanh"][k];
        if trong_thu.is_null() {
            v[k].clone()
        } else {
            trong_thu.clone()
        }
    };
    Ok(cu
        .nguon
        .iter()
        .filter(|(k, _)| gia_tri(&a, k) == gia_tri(&b, k))
        .map(|(k, n)| (k.clone(), n.clone()))
        .collect())
}

#[derive(Deserialize)]
pub struct TraLoiMoi {
    tra_loi: String,
}

pub async fn tra_loi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Json(b): Json<TraLoiMoi>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let tra_loi = o_chu("Câu trả lời", &b.tra_loi, 1000, true)?;
    let khong_co = || Loi::KhongCo("Không có nghi vấn này".into());
    let tep: i64 = sqlx::query_scalar("select tep_id from nghi_van where id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(khong_co)?;
    let (ma, yc) = tep_cua_toi(pool, &nd, tep).await.map_err(|e| match e {
        Loi::KhongCo(_) => khong_co(),
        e => e,
    })?;
    let mut tx = pool.begin().await?;
    let k = khoa_tep(&mut tx, &ma, &yc, tep).await?;
    kiem_duoc_giao(&mut *tx, &nd, &ma, &yc).await?;
    chua_duyet(&k.tep)?;
    let muc: String = sqlx::query_scalar(
        "update nghi_van set tra_loi = $2, nguoi_tra_loi = $3, tra_loi_luc = now() where id = $1 returning muc",
    )
    .bind(id)
    .bind(&tra_loi)
    .bind(&nd.ho_ten)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(khong_co)?;
    if muc == "do" {
        return Err(Loi::XungDot(
            "Mức đỏ không trả lời cho qua được: nộp bản khác hoặc sửa số máy đọc sai".into(),
        ));
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct Duyet {
    /// Tệp người duyệt đang xem. Vừa có bản nộp mới thì từ chối.
    tep_id: i64,
    dat: bool,
    #[serde(default)]
    ghi_chu: String,
}

pub async fn duyet(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, yc)): Path<(String, String)>,
    Json(b): Json<Duyet>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let nd = nd.trong_goi(pool, &ma).await?;
    nd.can("duyet_giay_to")?;
    let ghi_chu = o_chu("Cần sửa gì", &b.ghi_chu, 1000, !b.dat)?;
    let dl = nap_moi(pool, &ma).await?;
    let y = tim_yc(&dl, &yc)?;
    let mut tx = pool.begin().await?;
    let k = khoa_tep(&mut tx, &ma, &yc, b.tep_id).await?;
    if k.tep.nguoi_nop_id == Some(nd.id) || y.nguoi_dung_id == Some(nd.id) {
        return Err(Loi::KhongCoQuyen(
            "Không tự duyệt giấy tờ của mình được, cần một người khác".into(),
        ));
    }
    let id = k.tep.id;
    if !b.dat {
        bo_duyet(&mut tx, id).await?;
        sqlx::query(
            "insert into nghi_van (tep_id, ma, muc, tieu_de, noi_dung) values ($1, $2, 'xam', 'Người duyệt trả lại', $3) \
             on conflict (tep_id, ma) do update set noi_dung = excluded.noi_dung, tra_loi = '', nguoi_tra_loi = null, tra_loi_luc = null",
        )
        .bind(id)
        .bind(TRA_LAI)
        .bind(&ghi_chu)
        .execute(&mut *tx)
        .await?;
        let ghi = format!("{yc}: {ghi_chu}");
        nhat_ky(&mut tx, &nd, k.goi, "Trả lại giấy tờ", &ghi).await?;
        tx.commit().await?;
        st.kho.xoa_dem();
        return Ok(StatusCode::NO_CONTENT);
    }
    chua_duyet(&k.tep)?;
    // Gói hoặc danh sách nhân sự có thể đã đổi từ lần soi trước.
    soi_lai(&mut tx, &dl, y, id).await?;
    let nv = nghi_van_cua(&mut *tx, &[id]).await?;
    if trang_thai(y, Some(&k.tep), &nv) != "cho_duyet" {
        // Giữ kết quả soi mới để người nộp thấy vì sao chưa duyệt được.
        tx.commit().await?;
        return Err(Loi::XungDot(
            "Còn nghi vấn chưa xử lý nên chưa duyệt được".into(),
        ));
    }
    sqlx::query(
        "update tep set duyet_luc = now(), duyet_boi_id = $2, ten_nguoi_duyet = $3 where id = $1",
    )
    .bind(id)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .execute(&mut *tx)
    .await?;
    dua_vao_ho_so(&mut tx, &k, y).await?;
    nhat_ky(&mut tx, &nd, k.goi, "Duyệt giấy tờ", &yc).await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

/// Giấy tờ duyệt xong thì bảng yêu cầu của gói dùng ngay: thư bảo lãnh vào gói, giấy khác vào kho.
async fn dua_vao_ho_so(tx: &mut PgConnection, k: &TepKhoa, y: &YeuCau) -> Result<(), Loi> {
    let s: SoLieu = serde_json::from_str(&k.tep.so_lieu).map_err(anyhow::Error::from)?;
    if let Some(b) = &s.bao_lanh {
        sqlx::query("update goi_thau set bao_lanh = $2::jsonb where id = $1")
            .bind(k.goi)
            .bind(serde_json::to_string(b).map_err(anyhow::Error::from)?)
            .execute(&mut *tx)
            .await?;
    }
    let het_han = s.bao_lanh.map_or(s.het_han, |b| b.ngay_het_han);
    // Duyệt lại cùng một tệp thì sửa dòng cũ, không thêm dòng trùng.
    let n = sqlx::query("update giay_to set da_xem = true, het_han = $2 where tep_id = $1")
        .bind(k.tep.id)
        .bind(het_han)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if n == 0 {
        sqlx::query(
            "insert into giay_to (ten, loai, cua_ai, het_han, da_xem, nhap_tay, nguoi_them_id, tep_id) \
             values ($1, $2, 'Công ty', $3, true, true, $4, $5)",
        )
        .bind(&y.giay_to)
        .bind(&y.nhom)
        .bind(het_han)
        .bind(k.tep.nguoi_nop_id)
        .bind(k.tep.id)
        .execute(tx)
        .await?;
    }
    Ok(())
}

// ---------- Danh sách tệp hồ sơ mời thầu & đọc chữ từng trang ----------

#[derive(Serialize, sqlx::FromRow)]
pub struct TomTatHsmt {
    pub id: i64,
    pub lan_nop: i32,
    pub ten: String,
    pub loai: String,
    pub kich_thuoc: i64,
    pub trang_thai: String,
    pub so_trang: Option<i32>,
    pub so_trang_quet: i64,
    pub trang_quet: Vec<i32>,
    pub ten_nguoi_nop: String,
    pub nop_luc: DateTime<Utc>,
}

/// Danh sách tệp hồ sơ mời thầu đã tải lên của gói.
pub async fn ds_ho_so_moi_thau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
) -> Result<Json<Vec<TomTatHsmt>>, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let ds: Vec<TomTatHsmt> = sqlx::query_as(
        "select t.id, t.lan_nop, t.ten, t.loai, t.kich_thuoc, t.trang_thai, t.so_trang, \
         (select count(*) from tep_trang p where p.tep_id = t.id and p.cach_doc = 'chua_doc_duoc') as so_trang_quet, \
         coalesce((select array_agg(p.trang order by p.trang) from tep_trang p where p.tep_id = t.id and p.cach_doc = 'chua_doc_duoc'), '{}') as trang_quet, \
         t.ten_nguoi_nop, t.nop_luc \
         from tep t join goi_thau g on g.id = t.goi_id \
         where g.ma = $1 and t.yeu_cau_ma is null \
         order by t.lan_nop desc",
    )
    .bind(&ma)
    .fetch_all(pool)
    .await?;
    Ok(Json(ds))
}

/// Đưa tệp bị lỗi đọc về trạng thái chờ đọc để xử lý lại mà không phải tải lên lại.
pub async fn doc_lai_tep(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let meta: Option<(String, String, i64)> = sqlx::query_as(
        "select g.ma, t.ten, t.goi_id from tep t join goi_thau g on g.id = t.goi_id where t.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((ma_goi, ten, goi_id)) = meta else {
        return Err(Loi::KhongCo("Không tìm thấy tệp".into()));
    };
    kiem_xem(pool, &nd, &ma_goi).await?;
    let mut tx = pool.begin().await?;
    let updated = sqlx::query(
        "update tep set trang_thai = 'cho_doc', so_lan_doc = 0 where id = $1 and trang_thai = 'loi'",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        return Err(Loi::XungDot(
            "Chỉ đọc lại được tệp đang ở trạng thái lỗi".into(),
        ));
    }
    nhat_ky(&mut tx, &nd, goi_id, "Đọc lại tệp hồ sơ", &ten).await?;
    tx.commit().await?;
    tokio::spawn(doc_nen(pool.clone(), id));
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize)]
pub struct ChonTrang {
    pub trang: Option<i32>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct NoiDungTrang {
    pub trang: i32,
    pub chu: String,
    pub cach_doc: String,
}

#[derive(Serialize)]
pub struct KetQuaTrang {
    pub tep_id: i64,
    pub ten: String,
    pub loai: String,
    pub trang_thai: String,
    pub so_trang: Option<i32>,
    pub trang: Vec<NoiDungTrang>,
}

/// Trả chữ từng trang từ bảng `tep_trang` (có kiểm quyền xem gói sở hữu tệp).
pub async fn xem_trang(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Query(q): Query<ChonTrang>,
) -> Result<Json<KetQuaTrang>, Loi> {
    let pool = can_pool(&st)?;
    let meta: Option<(String, String, String, String, Option<i32>)> = sqlx::query_as(
        "select g.ma, t.ten, t.loai, t.trang_thai, t.so_trang \
         from tep t join goi_thau g on g.id = t.goi_id where t.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((ma_goi, ten, loai, trang_thai, so_trang)) = meta else {
        return Err(Loi::KhongCo("Không tìm thấy tệp".into()));
    };
    kiem_xem(pool, &nd, &ma_goi).await?;
    let ds: Vec<NoiDungTrang> = match q.trang {
        Some(n) => {
            if n < 1 {
                return Err(Loi::SaiDuLieu("Số trang phải từ 1 trở lên".into()));
            }
            sqlx::query_as(
                "select trang, chu, cach_doc from tep_trang where tep_id = $1 and trang = $2 order by trang",
            )
            .bind(id)
            .bind(n)
            .fetch_all(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                "select trang, chu, cach_doc from tep_trang where tep_id = $1 order by trang",
            )
            .bind(id)
            .fetch_all(pool)
            .await?
        }
    };
    Ok(Json(KetQuaTrang {
        tep_id: id,
        ten,
        loai,
        trang_thai,
        so_trang,
        trang: ds,
    }))
}
