//! Đọc, ghi `tin_thau` và `lan_thu` trong Postgres.
use chrono::{DateTime, Duration as KhoangNgay, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, PgPool};

use super::linh_vuc::LinhVuc;
use super::nguon::TinMoi;
use super::tach::{LoaiTin, PHIEN_BAN, tach};

/// Một tin như API trả về. `loai`, `tinh`, `gia_tri_dong`, `nha_thau` do máy tách từ chữ,
/// `tach_tu_dong` luôn `true` để giao diện ghi rõ là chưa xác nhận.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct Tin {
    pub id: i64,
    pub nguon: String,
    pub chuyen_muc: String,
    pub tieu_de: String,
    pub tom_tat: String,
    pub link: String,
    pub anh: Option<String>,
    pub dang_luc: DateTime<Utc>,
    pub thu_luc: DateTime<Utc>,
    pub loai: String,
    pub linh_vuc: String,
    pub tinh: Option<String>,
    pub gia_tri_dong: Option<i64>,
    pub nha_thau: Option<String>,
    pub tach_tu_dong: bool,
}

const COT_TIN: &str = "id, nguon, chuyen_muc, tieu_de, tom_tat, link, anh, dang_luc, thu_luc, \
                       loai, linh_vuc, tinh, gia_tri_dong, nha_thau, true as tach_tu_dong";

/// Một lượt thu của một nguồn.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct LanThu {
    pub nguon: String,
    pub bat_dau: DateTime<Utc>,
    pub ket_thuc: DateTime<Utc>,
    pub so_doc: i32,
    pub so_moi: i32,
    pub loi: Option<String>,
}

/// Lưu các tin chưa có (theo `link`). Trả về id các tin mới, cũ trước mới sau.
pub async fn luu_tin(pool: &PgPool, ds: &[TinMoi]) -> anyhow::Result<Vec<i64>> {
    if ds.is_empty() {
        return Ok(Vec::new());
    }
    let cot = |f: fn(&TinMoi) -> String| ds.iter().map(f).collect::<Vec<_>>();
    let ids: Vec<i64> = sqlx::query_scalar(
        "insert into tin_thau (nguon, chuyen_muc, tieu_de, tom_tat, link, anh, dang_luc, loai, tinh, \
         gia_tri_dong, nha_thau, linh_vuc, phien_ban_tach) \
         select n, c, t, s, l, a, coalesce(d, now()), lo, ti, g, nt, lv, $13 \
         from unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], \
                     $7::timestamptz[], $8::text[], $9::text[], $10::int8[], $11::text[], $12::text[]) \
              with ordinality as x(n, c, t, s, l, a, d, lo, ti, g, nt, lv, thu_tu) \
         order by d nulls last, thu_tu desc \
         on conflict (link) do nothing \
         returning id",
    )
    .bind(cot(|t| t.nguon.clone()))
    .bind(cot(|t| t.chuyen_muc.clone()))
    .bind(cot(|t| t.tieu_de.clone()))
    .bind(cot(|t| t.tom_tat.clone()))
    .bind(cot(|t| t.link.clone()))
    .bind(ds.iter().map(|t| t.anh.clone()).collect::<Vec<_>>())
    .bind(ds.iter().map(|t| t.dang_luc).collect::<Vec<_>>())
    .bind(cot(|t| t.tach.loai.ma().to_string()))
    .bind(
        ds.iter()
            .map(|t| t.tach.tinh.map(str::to_string))
            .collect::<Vec<_>>(),
    )
    .bind(ds.iter().map(|t| t.tach.gia_tri_dong).collect::<Vec<_>>())
    .bind(ds.iter().map(|t| t.tach.nha_thau.clone()).collect::<Vec<_>>())
    .bind(cot(|t| t.tach.linh_vuc.ma().to_string()))
    .bind(PHIEN_BAN)
    .fetch_all(pool)
    .await?;
    let mut ids = ids;
    ids.sort_unstable();
    Ok(ids)
}

pub async fn ghi_lan_thu(pool: &PgPool, l: &LanThu) -> anyhow::Result<()> {
    sqlx::query(
        "insert into lan_thu (nguon, bat_dau, ket_thuc, so_doc, so_moi, loi) values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&l.nguon)
    .bind(l.bat_dau)
    .bind(l.ket_thuc)
    .bind(l.so_doc)
    .bind(l.so_moi)
    .bind(&l.loi)
    .execute(pool)
    .await?;
    Ok(())
}

/// Bỏ nhật ký thu cũ hơn `so_ngay` ngày.
pub async fn don_lan_thu(pool: &PgPool, so_ngay: i32) -> anyhow::Result<u64> {
    Ok(
        sqlx::query("delete from lan_thu where bat_dau < now() - make_interval(days => $1)")
            .bind(so_ngay)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

pub async fn doc_tin(pool: &PgPool, ids: &[i64]) -> anyhow::Result<Vec<Tin>> {
    // Chuỗi SQL chỉ ghép từ hằng trong tệp này, không có dữ liệu người dùng.
    Ok(sqlx::query_as(AssertSqlSafe(format!(
        "select {COT_TIN} from tin_thau where id = any($1) order by id"
    )))
    .bind(ids)
    .fetch_all(pool)
    .await?)
}

pub async fn doc_lan_thu(pool: &PgPool, id: i64) -> anyhow::Result<Option<LanThu>> {
    Ok(sqlx::query_as(
        "select nguon, bat_dau, ket_thuc, so_doc, so_moi, loi from lan_thu where id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?)
}

/// Bộ lọc danh sách, đã kiểm tra.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Loc {
    pub q: Option<String>,
    pub loai: Option<LoaiTin>,
    pub linh_vuc: Option<LinhVuc>,
    pub tinh: Option<String>,
    pub tu: Option<NaiveDate>,
    /// Tính cả ngày này.
    pub den: Option<NaiveDate>,
    pub trang: u32,
    pub so: u32,
}

/// Thoát `%`, `_`, `\` để người dùng gõ gì cũng là chữ thường, không phải mẫu.
fn mau_ilike(q: &str) -> String {
    let mut s = String::with_capacity(q.len() + 2);
    s.push('%');
    for c in q.chars() {
        if matches!(c, '%' | '_' | '\\') {
            s.push('\\');
        }
        s.push(c);
    }
    s.push('%');
    s
}

const DIEU_KIEN: &str = "($1::text is null or tieu_de ilike $1 or tom_tat ilike $1 or nha_thau ilike $1) \
     and ($2::text is null or loai = $2) \
     and ($3::text is null or tinh = $3) \
     and ($4::date is null or dang_luc >= $4::timestamp at time zone 'Asia/Ho_Chi_Minh') \
     and ($5::date is null or dang_luc < ($5::date + 1)::timestamp at time zone 'Asia/Ho_Chi_Minh') \
     and ($6::text is null or linh_vuc = $6)";

/// (tổng số tin khớp, các tin của trang).
pub async fn danh_sach(pool: &PgPool, loc: &Loc) -> anyhow::Result<(i64, Vec<Tin>)> {
    let q = loc.q.as_deref().map(mau_ilike);
    let loai = loc.loai.map(LoaiTin::ma);
    let linh_vuc = loc.linh_vuc.map(LinhVuc::ma);
    let tong: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
        "select count(*) from tin_thau where {DIEU_KIEN}"
    )))
    .bind(&q)
    .bind(loai)
    .bind(&loc.tinh)
    .bind(loc.tu)
    .bind(loc.den)
    .bind(linh_vuc)
    .fetch_one(pool)
    .await?;
    let muc = sqlx::query_as(AssertSqlSafe(format!(
        "select {COT_TIN} from tin_thau where {DIEU_KIEN} \
         order by dang_luc desc, id desc limit $7 offset $8"
    )))
    .bind(&q)
    .bind(loai)
    .bind(&loc.tinh)
    .bind(loc.tu)
    .bind(loc.den)
    .bind(linh_vuc)
    .bind(i64::from(loc.so))
    .bind(i64::from(loc.trang.saturating_sub(1)) * i64::from(loc.so))
    .fetch_all(pool)
    .await?;
    Ok((tong, muc))
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct TheoLoai {
    pub loai: String,
    pub so: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct TheoLinhVuc {
    pub linh_vuc: String,
    pub so: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct TheoTinh {
    pub tinh: String,
    pub so: i64,
    /// Tổng giá trị tách được của tin trúng thầu, chỉ định, mời thầu (bỏ đấu giá và bài
    /// tổng hợp, vì số ở đó thường là tổng vốn đầu tư). Tin không tách được giá trị thì không cộng.
    pub tong_gia_tri: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct TheoNgay {
    pub ngay: NaiveDate,
    pub so: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SoLieu {
    pub tong: i64,
    pub hom_nay: i64,
    pub theo_loai: Vec<TheoLoai>,
    pub theo_linh_vuc: Vec<TheoLinhVuc>,
    pub theo_tinh: Vec<TheoTinh>,
    pub theo_ngay: Vec<TheoNgay>,
    pub lan_thu_cuoi: Option<LanThu>,
}

/// Hôm nay theo giờ Việt Nam.
pub fn hom_nay_vn() -> NaiveDate {
    (Utc::now() + KhoangNgay::hours(7)).date_naive()
}

/// Số liệu rỗng cho máy chủ không có Postgres: đủ 14 ngày, mỗi ngày 0 tin.
pub fn so_lieu_rong() -> SoLieu {
    let hom_nay = hom_nay_vn();
    SoLieu {
        tong: 0,
        hom_nay: 0,
        theo_loai: Vec::new(),
        theo_linh_vuc: Vec::new(),
        theo_tinh: Vec::new(),
        theo_ngay: (0..14)
            .rev()
            .map(|i| TheoNgay {
                ngay: hom_nay - KhoangNgay::days(i),
                so: 0,
            })
            .collect(),
        lan_thu_cuoi: None,
    }
}

pub async fn so_lieu(pool: &PgPool) -> anyhow::Result<SoLieu> {
    let hom_nay = hom_nay_vn();
    let (tong, so_hom_nay): (i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where dang_luc >= $1::timestamp at time zone 'Asia/Ho_Chi_Minh') \
         from tin_thau",
    )
    .bind(hom_nay)
    .fetch_one(pool)
    .await?;
    let theo_loai = sqlx::query_as(
        "select loai, count(*) as so from tin_thau group by loai order by so desc, loai",
    )
    .fetch_all(pool)
    .await?;
    let theo_linh_vuc = sqlx::query_as(
        "select linh_vuc, count(*) as so from tin_thau group by linh_vuc order by so desc, linh_vuc",
    )
    .fetch_all(pool)
    .await?;
    let theo_tinh = sqlx::query_as(
        "select tinh, count(*) as so, \
         coalesce(sum(gia_tri_dong) filter (where loai in ('trung_thau', 'chi_dinh', 'moi_thau')), 0)::int8 \
           as tong_gia_tri \
         from tin_thau where tinh is not null group by tinh order by so desc, tinh limit 15",
    )
    .fetch_all(pool)
    .await?;
    let theo_ngay = sqlx::query_as(
        "select n::date as ngay, count(t.id) as so \
         from generate_series($1::date - 13, $1::date, interval '1 day') as n \
         left join tin_thau t on t.dang_luc >= n::date::timestamp at time zone 'Asia/Ho_Chi_Minh' \
                             and t.dang_luc < (n::date + 1)::timestamp at time zone 'Asia/Ho_Chi_Minh' \
         group by n order by n",
    )
    .bind(hom_nay)
    .fetch_all(pool)
    .await?;
    let lan_thu_cuoi = sqlx::query_as(
        "select nguon, bat_dau, ket_thuc, so_doc, so_moi, loi from lan_thu order by bat_dau desc, id desc limit 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(SoLieu {
        tong,
        hom_nay: so_hom_nay,
        theo_loai,
        theo_linh_vuc,
        theo_tinh,
        theo_ngay,
        lan_thu_cuoi,
    })
}

/// Tách lại các tin do phiên bản quy tắc khác tạo ra. Trả về số tin đã ghi lại.
pub async fn tach_lai(pool: &PgPool) -> anyhow::Result<u64> {
    let ds: Vec<(i64, String, String, String)> = sqlx::query_as(
        "select id, tieu_de, tom_tat, chuyen_muc from tin_thau where phien_ban_tach <> $1 order by id",
    )
    .bind(PHIEN_BAN)
    .fetch_all(pool)
    .await?;
    let mut doi = 0;
    for (id, tieu_de, tom_tat, chuyen_muc) in ds {
        let k = tach(&tieu_de, &tom_tat, &chuyen_muc);
        doi += sqlx::query(
            "update tin_thau set loai = $2, tinh = $3, gia_tri_dong = $4, nha_thau = $5, linh_vuc = $6, \
             phien_ban_tach = $7 where id = $1",
        )
        .bind(id)
        .bind(k.loai.ma())
        .bind(k.tinh)
        .bind(k.gia_tri_dong)
        .bind(&k.nha_thau)
        .bind(k.linh_vuc.ma())
        .bind(PHIEN_BAN)
        .execute(pool)
        .await?
        .rows_affected();
    }
    Ok(doi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ilike_thoat_ky_tu_dac_biet() {
        assert_eq!(mau_ilike("50%_a\\b"), "%50\\%\\_a\\\\b%");
    }

    #[test]
    fn so_lieu_rong_du_14_ngay() {
        let s = so_lieu_rong();
        assert_eq!(s.theo_ngay.len(), 14);
        assert_eq!(s.theo_ngay.last().unwrap().ngay, hom_nay_vn());
    }
}
