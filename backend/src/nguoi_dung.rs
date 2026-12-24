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
use axum::http::{HeaderMap, StatusCode, header, request::Parts};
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
/// Quyền chủ dự án có thêm, chỉ trong gói của mình.
const QUYEN_CHU_DU_AN: [&str; 3] = ["xem_ca_ho_so", "phan_cong", "duyet_giay_to"];
const MAT_KHAU_TOI_THIEU: usize = 10;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct NguoiDung {
    pub id: i64,
    pub ten_dang_nhap: String,
    pub ho_ten: String,
    pub phong: String,
    pub vai_tro: String,
    pub ten_vai_tro: String,
    pub quyen: Vec<String>,
    /// Vai trò chỉ xem: mọi thao tác ghi bị chặn trước khi vào từng API.
    pub chi_xem: bool,
}

impl NguoiDung {
    /// Dùng khi chạy không có database: đủ quyền xem và sửa dữ liệu mẫu.
    pub fn bo_nho() -> Self {
        Self {
            id: 0,
            ten_dang_nhap: String::new(),
            ho_ten: "Người dùng thử".into(),
            phong: "Đấu thầu".into(),
            vai_tro: "truong_phong".into(),
            ten_vai_tro: "Trưởng phòng đấu thầu".into(),
            quyen: [
                "xem_moi_goi",
                "xem_ca_ho_so",
                "xem_gia",
                "cap_nhat_viec",
                "them_giay_to",
                "sua_bao_lanh",
                "sua_tim_hieu",
            ]
            .map(String::from)
            .to_vec(),
            chi_xem: false,
        }
    }

    pub fn co(&self, quyen: &str) -> bool {
        self.quyen.iter().any(|q| q == quyen)
    }

    /// Thêm quyền của chủ dự án nếu người này là chủ dự án của gói `ma`.
    pub async fn trong_goi(mut self, pool: &PgPool, ma: &str) -> Result<Self, Loi> {
        let chu: bool = sqlx::query_scalar(
            "select exists(select 1 from goi_thanh_vien t join goi_thau g on g.id = t.goi_id \
             where g.ma = $1 and t.nguoi_dung_id = $2 and t.chu_du_an)",
        )
        .bind(ma)
        .bind(self.id)
        .fetch_one(pool)
        .await?;
        if chu {
            for q in QUYEN_CHU_DU_AN {
                if !self.co(q) {
                    self.quyen.push(q.into());
                }
            }
        }
        Ok(self)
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
        let ma = ma_phien(&p.headers).ok_or(Loi::ChuaDangNhap)?;
        let nd: Option<Self> = sqlx::query_as(
            "select n.id, n.ten_dang_nhap, n.ho_ten, n.phong, n.vai_tro, v.ten as ten_vai_tro, v.chi_xem, \
             array(select q.quyen from vai_tro_quyen q where q.vai_tro = n.vai_tro order by q.quyen) as quyen \
             from phien p join nguoi_dung n on n.id = p.nguoi_dung_id join vai_tro v on v.ma = n.vai_tro \
             where p.ma_bam = encode(sha256(convert_to($1, 'UTF8')), 'hex') and p.het_han > now() and not n.khoa",
        )
        .bind(ma)
        .fetch_optional(pool)
        .await?;
        let nd = nd.ok_or(Loi::ChuaDangNhap)?;
        // Chặn ở đây để API ghi thêm sau này cũng không lọt. Thử thay đổi chỉ tính, không lưu.
        if nd.chi_xem && !p.method.is_safe() && !p.uri.path().ends_with("/thu-doi") {
            return Err(Loi::KhongCoQuyen("Tài khoản này chỉ được xem".into()));
        }
        Ok(nd)
    }
}

fn ma_phien(h: &HeaderMap) -> Option<&str> {
    h.get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// Đọc một tài khoản theo tên đăng nhập, dùng cho lệnh chạy tay, không dùng cho yêu cầu từ mạng.
pub(crate) async fn theo_ten(pool: &PgPool, ten: &str) -> anyhow::Result<NguoiDung> {
    sqlx::query_as(
        "select n.id, n.ten_dang_nhap, n.ho_ten, n.phong, n.vai_tro, v.ten as ten_vai_tro, v.chi_xem, \
         array(select q.quyen from vai_tro_quyen q where q.vai_tro = n.vai_tro order by q.quyen) as quyen \
         from nguoi_dung n join vai_tro v on v.ma = n.vai_tro where n.ten_dang_nhap = $1",
    )
    .bind(ten)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| anyhow::anyhow!("chưa có tài khoản {ten}, chạy máy chủ với BIDPROOF_NAP_MAU=1 trước"))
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

/// Tên không có trong hệ thống vẫn phải tốn thời gian băm như thường, để không dò được tên.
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
    ten_dang_nhap: String,
    mat_khau: String,
}

pub async fn dang_nhap(
    State(st): State<Arc<AppState>>,
    Json(b): Json<DangNhap>,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    let sai = || Loi::SaiDuLieu("Tên đăng nhập hoặc mật khẩu không đúng".into());
    if b.mat_khau.chars().count() > 200 {
        return Err(sai());
    }
    let dong: Option<(i64, Option<String>, bool, bool)> = sqlx::query_as(
        "select n.id, n.mat_khau_bam, n.khoa or coalesce(n.tam_khoa_den > now(), false), v.chi_xem \
         from nguoi_dung n join vai_tro v on v.ma = n.vai_tro where n.ten_dang_nhap = $1",
    )
    .bind(b.ten_dang_nhap.trim().to_lowercase())
    .fetch_optional(pool)
    .await?;
    let (id, chuoi, chan, chi_xem) = match dong {
        Some((id, c, chan, xem)) => (Some(id), c, chan, xem),
        None => (None, None, false, false),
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
        // Tài khoản khách dùng chung và công khai: không tạm khóa, kẻo một người gõ sai là chặn hết mọi người.
        if chi_xem {
            return Err(sai());
        }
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

pub async fn dang_xuat(State(st): State<Arc<AppState>>, h: HeaderMap) -> Result<StatusCode, Loi> {
    if let (Some(pool), Some(ma)) = (st.kho.pool(), ma_phien(&h)) {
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

#[derive(Deserialize)]
pub struct DoiMatKhau {
    cu: String,
    moi: String,
}

/// Tự đổi mật khẩu. Các máy khác đang đăng nhập bằng tài khoản này bị thoát, máy đang dùng thì giữ.
pub async fn doi_mat_khau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    h: HeaderMap,
    Json(b): Json<DoiMatKhau>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    kiem_mat_khau(&b.moi)?;
    if b.moi == b.cu {
        return Err(Loi::SaiDuLieu("Mật khẩu mới phải khác mật khẩu cũ".into()));
    }
    let chuoi: Option<String> =
        sqlx::query_scalar("select mat_khau_bam from nguoi_dung where id = $1")
            .bind(nd.id)
            .fetch_one(pool)
            .await?;
    let cu = b.cu;
    let khop = cu.chars().count() <= 200
        && tokio::task::spawn_blocking(move || chuoi.is_some_and(|c| dung(&cu, &c)))
            .await
            .context("kiểm tra mật khẩu")?;
    if !khop {
        return Err(Loi::SaiDuLieu("Mật khẩu đang dùng không đúng".into()));
    }
    let moi = bam_nen(b.moi).await?;
    let mut tx = pool.begin().await?;
    sqlx::query("update nguoi_dung set mat_khau_bam = $2 where id = $1")
        .bind(nd.id)
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "delete from phien where nguoi_dung_id = $1 and ma_bam <> encode(sha256(convert_to($2, 'UTF8')), 'hex')",
    )
    .bind(nd.id)
    .bind(ma_phien(&h).unwrap_or_default())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Quản lý tài khoản ----------

#[derive(Serialize, sqlx::FromRow)]
struct DongNguoiDung {
    id: i64,
    ten_dang_nhap: String,
    ho_ten: String,
    phong: String,
    vai_tro: String,
    ten_vai_tro: String,
    khoa: bool,
    /// Chưa có mật khẩu thì người này chưa đăng nhập được.
    co_mat_khau: bool,
}

pub async fn ds_nguoi_dung(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
) -> Result<impl IntoResponse, Loi> {
    let pool = can_pool(&st)?;
    if !nd.co("phan_cong") {
        // Chủ dự án cần danh sách này để chọn người giao việc.
        let chu: bool = sqlx::query_scalar(
            "select exists(select 1 from goi_thanh_vien where nguoi_dung_id = $1 and chu_du_an)",
        )
        .bind(nd.id)
        .fetch_one(pool)
        .await?;
        if !chu {
            nd.can("quan_ly_nguoi_dung")?;
        }
    }
    let ds: Vec<DongNguoiDung> = sqlx::query_as(
        "select n.id, n.ten_dang_nhap, n.ho_ten, n.phong, n.vai_tro, v.ten as ten_vai_tro, n.khoa, \
         n.mat_khau_bam is not null as co_mat_khau \
         from nguoi_dung n join vai_tro v on v.ma = n.vai_tro order by v.thu_tu, n.ho_ten, n.id",
    )
    .fetch_all(pool)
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

const TEN_SAI: &str = "Tên đăng nhập có 3 đến 40 ký tự: chữ thường không dấu, số, dấu chấm, gạch ngang hoặc gạch dưới";

/// Cùng quy tắc với ràng buộc của cột `nguoi_dung.ten_dang_nhap`.
fn ten_hop_le(t: &str) -> bool {
    let chu = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    (3..=40).contains(&t.len())
        && t.starts_with(chu)
        && t.chars().all(|c| chu(c) || matches!(c, '.' | '_' | '-'))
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
    ten_dang_nhap: String,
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
    nd.can("quan_ly_nguoi_dung")?;
    let pool = can_pool(&st)?;
    let ten = o_chu("Tên đăng nhập", &b.ten_dang_nhap, 40, true)?.to_lowercase();
    if !ten_hop_le(&ten) {
        return Err(Loi::SaiDuLieu(TEN_SAI.into()));
    }
    let ho_ten = o_chu("Họ tên", &b.ho_ten, 100, true)?;
    kiem_vai_tro(pool, &b.vai_tro, &b.phong).await?;
    kiem_mat_khau(&b.mat_khau)?;
    let id: Option<i64> = sqlx::query_scalar(
        "insert into nguoi_dung (ten_dang_nhap, ho_ten, phong, vai_tro, mat_khau_bam) values ($1, $2, $3, $4, $5) \
         on conflict (ten_dang_nhap) do nothing returning id",
    )
    .bind(&ten)
    .bind(&ho_ten)
    .bind(&b.phong)
    .bind(&b.vai_tro)
    .bind(bam_nen(b.mat_khau).await?)
    .fetch_optional(pool)
    .await?;
    let id = id.ok_or_else(|| Loi::XungDot("Tên đăng nhập này đã có người dùng".into()))?;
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
    nd.can("quan_ly_nguoi_dung")?;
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
    let n = sqlx::query(
        "update nguoi_dung set phong = $2, vai_tro = $3, khoa = $4, mat_khau_bam = coalesce($5, mat_khau_bam), \
         sai_lien_tiep = 0, tam_khoa_den = null where id = $1",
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
        return Err(Loi::KhongCo("Không có tài khoản này".into()));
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

/// Tạo quản trị đầu tiên từ biến môi trường. Tên đã có thì không đổi gì.
pub async fn tao_quan_tri(pool: &PgPool, ten: &str, mat_khau: &str) -> anyhow::Result<bool> {
    anyhow::ensure!(
        mat_khau.chars().count() >= MAT_KHAU_TOI_THIEU,
        "BIDPROOF_QUAN_TRI_MAT_KHAU phải có ít nhất {MAT_KHAU_TOI_THIEU} ký tự"
    );
    let ten = ten.trim().to_lowercase();
    anyhow::ensure!(ten_hop_le(&ten), "BIDPROOF_QUAN_TRI_TEN: {TEN_SAI}");
    let n = sqlx::query(
        "insert into nguoi_dung (ten_dang_nhap, ho_ten, phong, vai_tro, mat_khau_bam) \
         values ($1, 'Quản trị', 'Hành chính', 'quan_tri', $2) on conflict (ten_dang_nhap) do nothing",
    )
    .bind(&ten)
    .bind(bam(mat_khau)?)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

/// Nhân sự của gói mẫu, trùng tên người phụ trách trong bảng yêu cầu, và một tài khoản khách chỉ xem. Mật khẩu không nằm trong mã nguồn,
/// lấy từ `BIDPROOF_TAI_KHOAN` lúc khởi động (xem `dat_mat_khau`).
const NGUOI_MAU: [(&str, &str, &str, &str); 11] = [
    ("tranquocviet", "Trần Quốc Việt", "Ban giám đốc", "giam_doc"),
    ("nguyenhaiyen", "Nguyễn Hải Yến", "Đấu thầu", "truong_phong"),
    ("phanminhtu", "Phan Minh Tú", "Đấu thầu", "nhan_vien"),
    ("lethanhmai", "Lê Thanh Mai", "Đấu thầu", "nhan_vien"),
    ("dangthuha", "Đặng Thu Hà", "Kế toán", "lam_gia"),
    ("caovanson", "Cao Văn Sơn", "Kỹ thuật", "phong_ban"),
    ("tangocanh", "Tạ Ngọc Ánh", "Nhân sự", "phong_ban"),
    ("maiduclong", "Mai Đức Long", "Kinh doanh", "phong_ban"),
    ("lyquocbao", "Lý Quốc Bảo", "Hành chính", "phong_ban"),
    ("quantri", "Quản trị", "Hành chính", "quan_tri"),
    ("bantochuc", "Ban tổ chức", "Hành chính", "khach_xem"),
];

pub async fn nap_nguoi_mau(pool: &PgPool) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(2027015)")
        .execute(&mut *tx)
        .await?;
    let mut moi: Vec<&str> = Vec::new();
    for (ten, ho_ten, phong, vai_tro) in NGUOI_MAU {
        let n = sqlx::query(
            "insert into nguoi_dung (ten_dang_nhap, ho_ten, phong, vai_tro) values ($1, $2, $3, $4) \
             on conflict (ten_dang_nhap) do nothing",
        )
        .bind(ten)
        .bind(ho_ten)
        .bind(phong)
        .bind(vai_tro)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if n > 0 {
            moi.push(ten);
        }
    }
    // Chỉ gắn người vừa tạo vào gói mẫu, để lần khởi động sau không ghi đè việc đã giao lại.
    if !moi.is_empty() {
        let ma = crate::kho::nap_ho_so_mau().goi.ma;
        sqlx::query(
            "insert into goi_thanh_vien (goi_id, nguoi_dung_id) select g.id, n.id from goi_thau g, nguoi_dung n \
             where g.ma = $1 and n.ten_dang_nhap = any($2) and n.vai_tro <> 'quan_tri' on conflict do nothing",
        )
        .bind(&ma)
        .bind(&moi)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "update yeu_cau y set nguoi_dung_id = n.id from goi_thau g, nguoi_dung n \
             where y.goi_id = g.id and g.ma = $1 and n.ten_dang_nhap = any($2) and n.ho_ten = y.nguoi and y.nguoi_dung_id is null",
        )
        .bind(&ma)
        .bind(&moi)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Tài khoản khách công khai: tên và mật khẩu được in trong video và bài dự thi, nên để ngay trong mã nguồn.
/// An toàn vì vai trò `khach_xem` bị chặn mọi thao tác ghi và chỉ thấy gói mẫu. Đừng thêm tài khoản nào khác vào đây.
pub const KHACH_CONG_KHAI: &str = "bantochuc:xem-ho-so-mau";

/// Có nhân sự nào vào được chưa. Không tính khách chỉ xem.
pub async fn co_ai_vao_duoc(pool: &PgPool) -> anyhow::Result<bool> {
    Ok(sqlx::query_scalar(
        "select exists(select 1 from nguoi_dung n join vai_tro v on v.ma = n.vai_tro \
         where n.mat_khau_bam is not null and not n.khoa and not v.chi_xem)",
    )
    .fetch_one(pool)
    .await?)
}

/// Đặt mật khẩu lần đầu từ `BIDPROOF_TAI_KHOAN`, dạng `ten:mat-khau`, cách nhau bằng dấu phẩy hoặc xuống dòng.
/// Ai đã có mật khẩu thì giữ nguyên, nên người dùng đổi rồi thì khởi động lại không bị trả về mật khẩu cũ.
/// Dòng sai chỉ cảnh báo, không làm máy chủ dừng, và không bao giờ ghi mật khẩu ra log.
pub async fn dat_mat_khau(pool: &PgPool, danh_sach: &str) -> anyhow::Result<u64> {
    let mut so = 0;
    for dong in danh_sach.split([',', '\n']).map(str::trim) {
        if dong.is_empty() {
            continue;
        }
        let Some((ten, mk)) = dong.split_once(':') else {
            tracing::warn!("BIDPROOF_TAI_KHOAN có dòng thiếu dấu hai chấm, bỏ qua");
            continue;
        };
        let (ten, mk) = (ten.trim().to_lowercase(), mk.trim().to_string());
        if kiem_mat_khau(&mk).is_err() {
            tracing::warn!(
                "BIDPROOF_TAI_KHOAN: mật khẩu của {ten} phải có từ {MAT_KHAU_TOI_THIEU} ký tự, bỏ qua"
            );
            continue;
        }
        let trong: Option<bool> = sqlx::query_scalar(
            "select mat_khau_bam is null from nguoi_dung where ten_dang_nhap = $1",
        )
        .bind(&ten)
        .fetch_optional(pool)
        .await?;
        match trong {
            None => tracing::warn!("BIDPROOF_TAI_KHOAN: không có tài khoản {ten}, bỏ qua"),
            Some(false) => {}
            Some(true) => {
                so += sqlx::query(
                    "update nguoi_dung set mat_khau_bam = $2 where ten_dang_nhap = $1 and mat_khau_bam is null",
                )
                .bind(&ten)
                .bind(tokio::task::spawn_blocking(move || bam(&mk)).await??)
                .execute(pool)
                .await?
                .rows_affected();
            }
        }
    }
    Ok(so)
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

    #[test]
    fn ten_dang_nhap() {
        for t in ["nguyenhaiyen", "yen.nguyen", "ke-toan_2"] {
            assert!(ten_hop_le(t), "{t}");
        }
        for t in [
            "ab",
            ".yen",
            "Yen",
            "yến",
            "a b c",
            "yen@cong-ty",
            &"a".repeat(41),
        ] {
            assert!(!ten_hop_le(t), "{t}");
        }
        assert!(NGUOI_MAU.iter().all(|n| ten_hop_le(n.0)));
    }
}
