//! Người dùng: đăng nhập, phiên, quyền và quản lý tài khoản.
//!
//! Vai trò và quyền đọc từ Postgres ở mỗi yêu cầu, nên khóa tài khoản hay đổi vai trò có tác dụng ngay.
//! Không có `DATABASE_URL` thì chỉ có gói mẫu trong bộ nhớ, mọi yêu cầu chạy bằng `NguoiDung::bo_nho()`.
use std::sync::{Arc, LazyLock};

use anyhow::Context;
use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};
use axum::Json;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::{StatusCode, header, request::Parts};
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::web::{AppState, Loi, o_chu};

/// Các phòng, đúng như ràng buộc của cột `nguoi_dung.phong`.
pub const PHONG: [&str; 7] = [
    "Ban giám đốc",
    "Đấu thầu",
    "Kế toán",
    "Kỹ thuật",
    "Nhân sự",
    "Kinh doanh",
    "Hành chính",
];
const MAT_KHAU_TOI_THIEU: usize = 10;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct NguoiDung {
    pub id: i64,
    pub email: String,
    pub ho_ten: String,
    pub phong: String,
    pub vai_tro: String,
    pub ten_vai_tro: String,
    /// Tài khoản mẫu, ai cũng vào được khi bật chế độ xem thử.
    pub la_mau: bool,
    pub quyen: Vec<String>,
}

impl NguoiDung {
    /// Dùng khi chạy không có database: đủ quyền xem và sửa dữ liệu mẫu.
    pub fn bo_nho() -> Self {
        Self {
            id: 0,
            email: String::new(),
            ho_ten: "Người dùng thử".into(),
            phong: "Đấu thầu".into(),
            vai_tro: "truong_phong".into(),
            ten_vai_tro: "Trưởng phòng đấu thầu".into(),
            la_mau: true,
            quyen: [
                "xem_moi_goi",
                "xem_ca_ho_so",
                "xem_gia",
                "cap_nhat_viec",
                "them_giay_to",
                "sua_bao_lanh",
            ]
            .map(String::from)
            .to_vec(),
        }
    }

    pub fn co(&self, quyen: &str) -> bool {
        self.quyen.iter().any(|q| q == quyen)
    }

    pub fn can(&self, quyen: &str) -> Result<(), Loi> {
        if self.co(quyen) {
            Ok(())
        } else {
            Err(Loi::KhongCoQuyen(format!(
                "Vai trò {} không làm được việc này",
                self.ten_vai_tro
            )))
        }
    }
}

impl FromRequestParts<Arc<AppState>> for NguoiDung {
    type Rejection = Loi;

    async fn from_request_parts(p: &mut Parts, st: &Arc<AppState>) -> Result<Self, Loi> {
        let Some(pool) = st.kho.pool() else {
            return Ok(Self::bo_nho());
        };
        let ma = ma_phien(p).ok_or(Loi::ChuaDangNhap)?;
        let nd: Option<Self> = sqlx::query_as(
            "select n.id, n.email, n.ho_ten, n.phong, n.vai_tro, v.ten as ten_vai_tro, n.la_mau, \
             array(select q.quyen from vai_tro_quyen q where q.vai_tro = n.vai_tro order by q.quyen) as quyen \
             from phien p join nguoi_dung n on n.id = p.nguoi_dung_id join vai_tro v on v.ma = n.vai_tro \
             where p.ma_bam = encode(sha256(convert_to($1, 'UTF8')), 'hex') and p.het_han > now() and not n.khoa \
             and (not n.la_mau or $2)",
        )
        .bind(ma)
        .bind(st.dang_nhap_mau)
        .fetch_optional(pool)
        .await?;
        nd.ok_or(Loi::ChuaDangNhap)
    }
}

fn ma_phien(p: &Parts) -> Option<&str> {
    p.headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// Mọi API ghi của phần này cần Postgres.
pub fn can_pool(st: &AppState) -> Result<&PgPool, Loi> {
    st.kho.pool().ok_or_else(|| {
        Loi::XungDot("Bản chạy thử không có cơ sở dữ liệu nên chưa làm được việc này".into())
    })
}

// ---------- Mật khẩu ----------

pub fn bam(mat_khau: &str) -> anyhow::Result<String> {
    Ok(Argon2::default()
        .hash_password(mat_khau.as_bytes())
        .map_err(|e| anyhow::anyhow!("băm mật khẩu: {e}"))?
        .to_string())
}

fn dung(mat_khau: &str, chuoi_bam: &str) -> bool {
    PasswordHash::new(chuoi_bam).is_ok_and(|h| {
        Argon2::default()
            .verify_password(mat_khau.as_bytes(), &h)
            .is_ok()
    })
}

fn kiem_mat_khau(m: &str) -> Result<(), Loi> {
    let n = m.chars().count();
    if (MAT_KHAU_TOI_THIEU..=200).contains(&n) {
        Ok(())
    } else {
        Err(Loi::SaiDuLieu(format!(
            "Mật khẩu phải có từ {MAT_KHAU_TOI_THIEU} đến 200 ký tự"
        )))
    }
}

async fn bam_nen(m: String) -> Result<String, Loi> {
    Ok(tokio::task::spawn_blocking(move || bam(&m))
        .await
        .context("băm mật khẩu")??)
}

/// Email không có trong hệ thống vẫn phải tốn thời gian băm như thường, để không dò được email.
static BAM_GIA: LazyLock<String> =
    LazyLock::new(|| bam("khong-ai-dung-mat-khau-nay").expect("băm được"));

// ---------- Đăng nhập ----------

#[derive(Serialize)]
struct PhienMoi {
    ma_phien: String,
    giay: i64,
}

const PHIEN_GIAY: i64 = 7 * 24 * 3600;

async fn tao_phien(pool: &PgPool, id: i64) -> Result<Json<PhienMoi>, Loi> {
    sqlx::query("delete from phien where het_han < now()")
        .execute(pool)
        .await?;
    // Hai UUID v4 của Postgres là 244 bit ngẫu nhiên từ nguồn mã hóa.
    let ma: String = sqlx::query_scalar(
        "with m as (select replace(gen_random_uuid()::text || gen_random_uuid()::text, '-', '') as ma), \
         t as (insert into phien (ma_bam, nguoi_dung_id, het_han) \
               select encode(sha256(convert_to(ma, 'UTF8')), 'hex'), $1, now() + make_interval(secs => $2) from m) \
         select ma from m",
    )
    .bind(id)
    .bind(PHIEN_GIAY as f64)
    .fetch_one(pool)
    .await?;
    Ok(Json(PhienMoi {
        ma_phien: ma,
        giay: PHIEN_GIAY,
    }))
}

#[derive(Deserialize)]
pub struct DangNhap {
    email: String,
    mat_khau: String,
}

pub async fn dang_nhap(
    State(st): State<Arc<AppState>>,
    Json(b): Json<DangNhap>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    let sai = || Loi::SaiDuLieu("Email hoặc mật khẩu không đúng".into());
    if b.mat_khau.chars().count() > 200 {
        return Err(sai());
    }
    let dong: Option<(i64, Option<String>, bool)> = sqlx::query_as(
        "select id, mat_khau_bam, khoa or coalesce(tam_khoa_den > now(), false) from nguoi_dung where email = $1",
    )
    .bind(b.email.trim().to_lowercase())
    .fetch_optional(pool)
    .await?;
    let (id, chuoi, chan) = match dong {
        Some((id, c, chan)) => (Some(id), c, chan),
        None => (None, None, false),
    };
    let co_mat_khau = chuoi.is_some();
    let khop = tokio::task::spawn_blocking(move || {
        dung(&b.mat_khau, chuoi.as_deref().unwrap_or(&BAM_GIA))
    })
    .await
    .context("kiểm tra mật khẩu")?;
    let Some(id) = id else { return Err(sai()) };
    if chan {
        return Err(Loi::KhongCoQuyen(
            "Tài khoản đang bị khóa. Nhập sai nhiều lần thì chờ 5 phút, không thì hỏi người quản trị"
                .into(),
        ));
    }
    if !khop || !co_mat_khau {
        sqlx::query(
            "update nguoi_dung set tam_khoa_den = case when sai_lien_tiep >= 4 then now() + interval '5 minutes' end, \
             sai_lien_tiep = case when sai_lien_tiep >= 4 then 0 else sai_lien_tiep + 1 end where id = $1",
        )
        .bind(id)
        .execute(pool)
        .await?;
        return Err(sai());
    }
    sqlx::query("update nguoi_dung set sai_lien_tiep = 0, tam_khoa_den = null where id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    tao_phien(pool, id).await
}

#[derive(Serialize, sqlx::FromRow)]
struct TaiKhoanMau {
    id: i64,
    ho_ten: String,
    phong: String,
    ten_vai_tro: String,
    mo_ta: String,
}

/// Danh sách tài khoản mẫu ở trang đăng nhập; rỗng khi không bật chế độ xem thử.
pub async fn ds_tai_khoan_mau(State(st): State<Arc<AppState>>) -> Result<impl IntoResponse, Loi> {
    let ds: Vec<TaiKhoanMau> = match st.kho.pool() {
        Some(pool) if st.dang_nhap_mau => {
            sqlx::query_as(
                "select n.id, n.ho_ten, n.phong, v.ten as ten_vai_tro, v.mo_ta from nguoi_dung n \
                 join vai_tro v on v.ma = n.vai_tro where n.la_mau and not n.khoa order by v.thu_tu, n.id",
            )
            .fetch_all(pool)
            .await?
        }
        _ => Vec::new(),
    };
    Ok(Json(ds))
}

#[derive(Deserialize)]
pub struct ChonMau {
    id: i64,
}

pub async fn dang_nhap_mau(
    State(st): State<Arc<AppState>>,
    Json(b): Json<ChonMau>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    let co: bool = sqlx::query_scalar(
        "select exists(select 1 from nguoi_dung where id = $1 and la_mau and not khoa)",
    )
    .bind(b.id)
    .fetch_one(pool)
    .await?;
    if !st.dang_nhap_mau || !co {
        return Err(Loi::KhongCo("Không có tài khoản mẫu này".into()));
    }
    tao_phien(pool, b.id).await
}

pub async fn dang_xuat(
    State(st): State<Arc<AppState>>,
    req: axum::extract::Request,
) -> Result<StatusCode, Loi> {
    let (p, _) = req.into_parts();
    if let (Some(pool), Some(ma)) = (st.kho.pool(), ma_phien(&p)) {
        sqlx::query(
            "delete from phien where ma_bam = encode(sha256(convert_to($1, 'UTF8')), 'hex')",
        )
        .bind(ma)
        .execute(pool)
        .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn toi(nd: NguoiDung) -> Json<NguoiDung> {
    Json(nd)
}

// ---------- Quản lý tài khoản ----------

#[derive(Serialize, sqlx::FromRow)]
struct DongNguoiDung {
    id: i64,
    email: String,
    ho_ten: String,
    phong: String,
    vai_tro: String,
    ten_vai_tro: String,
    la_mau: bool,
    khoa: bool,
}

pub async fn ds_nguoi_dung(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
) -> Result<impl IntoResponse, Loi> {
    if !nd.co("phan_cong") {
        nd.can("quan_ly_nguoi_dung")?;
    }
    let ds: Vec<DongNguoiDung> = sqlx::query_as(
        "select n.id, n.email, n.ho_ten, n.phong, n.vai_tro, v.ten as ten_vai_tro, n.la_mau, n.khoa \
         from nguoi_dung n join vai_tro v on v.ma = n.vai_tro order by v.thu_tu, n.ho_ten, n.id",
    )
    .fetch_all(can_pool(&st)?)
    .await?;
    Ok(Json(ds))
}

#[derive(Serialize, sqlx::FromRow)]
struct DongVaiTro {
    ma: String,
    ten: String,
    mo_ta: String,
    quyen: Vec<String>,
}

#[derive(Serialize, sqlx::FromRow)]
struct DongQuyen {
    ma: String,
    mo_ta: String,
}

/// Bảng vai trò và quyền. Người đã đăng nhập nào cũng xem được để biết ai làm việc gì.
pub async fn ds_vai_tro(
    State(st): State<Arc<AppState>>,
    _nd: NguoiDung,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    let vai_tro: Vec<DongVaiTro> = sqlx::query_as(
        "select v.ma, v.ten, v.mo_ta, array(select q.quyen from vai_tro_quyen q where q.vai_tro = v.ma) as quyen \
         from vai_tro v order by v.thu_tu",
    )
    .fetch_all(pool)
    .await?;
    let quyen: Vec<DongQuyen> = sqlx::query_as("select ma, mo_ta from quyen order by thu_tu")
        .fetch_all(pool)
        .await?;
    Ok(Json(
        serde_json::json!({ "vai_tro": vai_tro, "quyen": quyen, "phong": PHONG, "linh_vuc": crate::quy_trinh::LINH_VUC }),
    ))
}

fn chan_mau(nd: &NguoiDung) -> Result<(), Loi> {
    nd.can("quan_ly_nguoi_dung")?;
    if nd.la_mau {
        return Err(Loi::KhongCoQuyen(
            "Tài khoản mẫu chỉ xem được danh sách, không sửa tài khoản".into(),
        ));
    }
    Ok(())
}

async fn kiem_vai_tro(pool: &PgPool, vai_tro: &str, phong: &str) -> Result<(), Loi> {
    if !PHONG.contains(&phong) {
        return Err(Loi::SaiDuLieu(format!(
            "Phòng phải là một trong: {}",
            PHONG.join(", ")
        )));
    }
    let co: bool = sqlx::query_scalar("select exists(select 1 from vai_tro where ma = $1)")
        .bind(vai_tro)
        .fetch_one(pool)
        .await?;
    if co {
        Ok(())
    } else {
        Err(Loi::SaiDuLieu("Không có vai trò này".into()))
    }
}

#[derive(Deserialize)]
pub struct NguoiDungMoi {
    email: String,
    ho_ten: String,
    phong: String,
    vai_tro: String,
    mat_khau: String,
}

pub async fn them_nguoi_dung(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Json(b): Json<NguoiDungMoi>,
) -> Result<impl IntoResponse, Loi> {
    chan_mau(&nd)?;
    let pool = can_pool(&st)?;
    let email = o_chu("Email", &b.email, 200, true)?.to_lowercase();
    if !email
        .split_once('@')
        .is_some_and(|(a, m)| !a.is_empty() && m.contains('.') && !email.contains(' '))
    {
        return Err(Loi::SaiDuLieu("Email không đúng dạng".into()));
    }
    let ho_ten = o_chu("Họ tên", &b.ho_ten, 100, true)?;
    kiem_vai_tro(pool, &b.vai_tro, &b.phong).await?;
    kiem_mat_khau(&b.mat_khau)?;
    let id: Option<i64> = sqlx::query_scalar(
        "insert into nguoi_dung (email, ho_ten, phong, vai_tro, mat_khau_bam) values ($1, $2, $3, $4, $5) \
         on conflict (email) do nothing returning id",
    )
    .bind(&email)
    .bind(&ho_ten)
    .bind(&b.phong)
    .bind(&b.vai_tro)
    .bind(bam_nen(b.mat_khau).await?)
    .fetch_optional(pool)
    .await?;
    let id = id.ok_or_else(|| Loi::XungDot("Email này đã có tài khoản".into()))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

#[derive(Deserialize)]
pub struct SuaNguoiDung {
    phong: String,
    vai_tro: String,
    khoa: bool,
    /// Để trống thì giữ mật khẩu cũ.
    #[serde(default)]
    mat_khau: Option<String>,
}

pub async fn sua_nguoi_dung(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Json(b): Json<SuaNguoiDung>,
) -> Result<StatusCode, Loi> {
    chan_mau(&nd)?;
    let pool = can_pool(&st)?;
    kiem_vai_tro(pool, &b.vai_tro, &b.phong).await?;
    if id == nd.id && (b.khoa || b.vai_tro != nd.vai_tro) {
        return Err(Loi::XungDot(
            "Không tự khóa hay tự đổi vai trò của mình được".into(),
        ));
    }
    let moi = b.mat_khau.filter(|m| !m.is_empty());
    let doi_mat_khau = moi.is_some();
    let chuoi = match moi {
        Some(m) => {
            kiem_mat_khau(&m)?;
            Some(bam_nen(m).await?)
        }
        None => None,
    };
    // Tài khoản mẫu không cần mật khẩu, đặt mật khẩu hay đổi vai trò cho nó dễ gây nhầm.
    let n = sqlx::query(
        "update nguoi_dung set phong = $2, vai_tro = $3, khoa = $4, mat_khau_bam = coalesce($5, mat_khau_bam), \
         sai_lien_tiep = 0, tam_khoa_den = null where id = $1 and not la_mau",
    )
    .bind(id)
    .bind(&b.phong)
    .bind(&b.vai_tro)
    .bind(b.khoa)
    .bind(chuoi)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(Loi::KhongCo(
            "Không có tài khoản này, hoặc đây là tài khoản mẫu".into(),
        ));
    }
    if b.khoa || doi_mat_khau {
        sqlx::query("delete from phien where nguoi_dung_id = $1")
            .bind(id)
            .execute(pool)
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Tài khoản ban đầu ----------

/// Tạo quản trị đầu tiên từ biến môi trường. Email đã có thì không đổi gì.
pub async fn tao_quan_tri(pool: &PgPool, email: &str, mat_khau: &str) -> anyhow::Result<bool> {
    anyhow::ensure!(
        mat_khau.chars().count() >= MAT_KHAU_TOI_THIEU,
        "BIDPROOF_QUAN_TRI_MAT_KHAU phải có ít nhất {MAT_KHAU_TOI_THIEU} ký tự"
    );
    let n = sqlx::query(
        "insert into nguoi_dung (email, ho_ten, phong, vai_tro, mat_khau_bam) \
         values ($1, 'Quản trị', 'Hành chính', 'quan_tri', $2) on conflict (email) do nothing",
    )
    .bind(email.trim().to_lowercase())
    .bind(bam(mat_khau)?)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

/// Tài khoản mẫu cho gói mẫu, trùng tên người phụ trách trong bảng yêu cầu. Không có mật khẩu.
const NGUOI_MAU: [(&str, &str, &str, &str); 10] = [
    (
        "giamdoc@mau.bidproof",
        "Trần Quốc Việt",
        "Ban giám đốc",
        "giam_doc",
    ),
    (
        "truongphong@mau.bidproof",
        "Nguyễn Hải Yến",
        "Đấu thầu",
        "truong_phong",
    ),
    (
        "hoso1@mau.bidproof",
        "Phan Minh Tú",
        "Đấu thầu",
        "nhan_vien",
    ),
    (
        "hoso2@mau.bidproof",
        "Lê Thanh Mai",
        "Đấu thầu",
        "nhan_vien",
    ),
    ("ketoan@mau.bidproof", "Đặng Thu Hà", "Kế toán", "lam_gia"),
    (
        "kythuat@mau.bidproof",
        "Cao Văn Sơn",
        "Kỹ thuật",
        "phong_ban",
    ),
    ("nhansu@mau.bidproof", "Tạ Ngọc Ánh", "Nhân sự", "phong_ban"),
    (
        "kinhdoanh@mau.bidproof",
        "Mai Đức Long",
        "Kinh doanh",
        "phong_ban",
    ),
    (
        "hanhchinh@mau.bidproof",
        "Lý Quốc Bảo",
        "Hành chính",
        "phong_ban",
    ),
    (
        "quantri@mau.bidproof",
        "Quản trị mẫu",
        "Hành chính",
        "quan_tri",
    ),
];

pub async fn nap_nguoi_mau(pool: &PgPool) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(2027015)")
        .execute(&mut *tx)
        .await?;
    let mut moi = 0;
    for (email, ho_ten, phong, vai_tro) in NGUOI_MAU {
        moi += sqlx::query(
            "insert into nguoi_dung (email, ho_ten, phong, vai_tro, la_mau) values ($1, $2, $3, $4, true) \
             on conflict (email) do nothing",
        )
        .bind(email)
        .bind(ho_ten)
        .bind(phong)
        .bind(vai_tro)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    }
    // Chỉ gắn vào gói mẫu ở lần đầu, để lần khởi động sau không ghi đè việc đã giao lại.
    if moi > 0 {
        let ma = crate::kho::nap_ho_so_mau().goi.ma;
        sqlx::query(
            "insert into goi_thanh_vien (goi_id, nguoi_dung_id) select g.id, n.id from goi_thau g, nguoi_dung n \
             where g.ma = $1 and n.la_mau and n.vai_tro <> 'quan_tri' on conflict do nothing",
        )
        .bind(&ma)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "update yeu_cau y set nguoi_dung_id = n.id from goi_thau g, nguoi_dung n \
             where y.goi_id = g.id and g.ma = $1 and n.la_mau and n.ho_ten = y.nguoi and y.nguoi_dung_id is null",
        )
        .bind(&ma)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod kiem_thu {
    use super::*;

    #[test]
    fn mat_khau_dung_va_sai() {
        let b = bam("mat-khau-that-dai").unwrap();
        assert!(b.starts_with("$argon2id$"));
        assert!(dung("mat-khau-that-dai", &b));
        assert!(!dung("mat-khau-that-dai ", &b));
        assert!(!dung("x", "không phải chuỗi băm"));
    }
}
