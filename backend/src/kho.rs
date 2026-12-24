//! Nơi lưu dữ liệu: Postgres (Supabase) khi có `DATABASE_URL`, không thì dữ liệu mẫu trong bộ nhớ.
//!
//! Mỗi lần mở trang chỉ tốn một truy vấn: Postgres gộp sẵn gói thầu, yêu cầu, giấy tờ, nhân sự
//! và trạng thái thành JSON. Kết quả được giữ trong bộ đệm ngắn hạn, ghi gì thì xóa bộ đệm.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use anyhow::Context;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::mo_hinh::{GiayTo, HoSo};
use crate::quy_tac::nghien_cuu::{CongKhai, NghienCuu};

pub const GOI_MAU: &str = include_str!("../du_lieu_mau/goi_mau.json");
pub const NGHIEN_CUU_MAU: &str = include_str!("../du_lieu_mau/nghien_cuu_mau.json");
/// Lĩnh vực của gói mẫu, giống lệnh cập nhật trong migration.
const LINH_VUC_MAU: &str = "Số hóa và lưu trữ";
pub const CONG_KHAI: &str = include_str!("../du_lieu_cong_khai/so_hoa.json");

/// Giá trị trạng thái được phép lưu: việc trong bảng yêu cầu và điểm cần xác minh.
pub const TRANG_THAI_HOP_LE: [&str; 6] = [
    "Chưa làm",
    "Đang chờ",
    "Đã gửi",
    "Chưa hỏi",
    "Đã hỏi",
    "Đã rõ",
];

pub fn nap_ho_so_mau() -> HoSo {
    serde_json::from_str(GOI_MAU).expect("du_lieu_mau/goi_mau.json hợp lệ")
}

pub fn nap_nghien_cuu_mau() -> NghienCuu {
    serde_json::from_str(NGHIEN_CUU_MAU).expect("du_lieu_mau/nghien_cuu_mau.json hợp lệ")
}

pub fn nap_cong_khai() -> CongKhai {
    serde_json::from_str(CONG_KHAI).expect("du_lieu_cong_khai/so_hoa.json hợp lệ")
}

/// Mọi thứ một trang cần về một gói thầu.
#[derive(Debug, Clone)]
pub struct DuLieuGoi {
    /// `goi.yeu_cau[].trang_thai` đã thay bằng trạng thái người dùng lưu.
    pub ho_so: HoSo,
    pub nghien_cuu: NghienCuu,
    /// Khóa `data-viec` -> trạng thái, gồm cả điểm cần xác minh.
    pub trang_thai: HashMap<String, String>,
}

impl DuLieuGoi {
    fn moi(mut ho_so: HoSo, nghien_cuu: NghienCuu, trang_thai: HashMap<String, String>) -> Self {
        for yc in &mut ho_so.goi.yeu_cau {
            if let Some(tt) = trang_thai.get(&yc.ma) {
                yc.trang_thai.clone_from(tt);
            }
        }
        Self {
            ho_so,
            nghien_cuu,
            trang_thai,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TomTatGoi {
    pub ma: String,
    pub ten: String,
    pub ben_moi_thau: String,
    pub linh_vuc: String,
    pub buoc: String,
    pub ngay_dong_thau: NaiveDate,
}

struct BoNho {
    ho_so: HoSo,
    nghien_cuu: NghienCuu,
    trang_thai: HashMap<String, String>,
}

enum Nguon {
    BoNho(Box<Mutex<BoNho>>),
    Pg(PgPool),
}

pub struct Kho {
    nguon: Nguon,
    dem: RwLock<HashMap<String, (Instant, Arc<DuLieuGoi>)>>,
    dem_ds: RwLock<Option<(Instant, Vec<TomTatGoi>)>>,
    giu: Duration,
}

impl Kho {
    /// Dữ liệu mẫu, sửa gì cũng mất khi tắt máy chủ.
    pub fn bo_nho() -> Self {
        Self {
            nguon: Nguon::BoNho(Box::new(Mutex::new(BoNho {
                ho_so: nap_ho_so_mau(),
                nghien_cuu: nap_nghien_cuu_mau(),
                trang_thai: HashMap::new(),
            }))),
            dem: RwLock::default(),
            dem_ds: RwLock::default(),
            giu: Duration::ZERO,
        }
    }

    pub fn postgres(pool: PgPool, giu: Duration) -> Self {
        Self {
            nguon: Nguon::Pg(pool),
            dem: RwLock::default(),
            dem_ds: RwLock::default(),
            giu,
        }
    }

    pub async fn ket_noi(url: &str, so_ket_noi: u32) -> anyhow::Result<PgPool> {
        PgPoolOptions::new()
            .max_connections(so_ket_noi)
            .min_connections(1)
            .acquire_timeout(Duration::from_secs(15))
            .idle_timeout(Duration::from_secs(300))
            .connect(url)
            .await
            .context("không kết nối được Postgres, kiểm tra DATABASE_URL")
    }

    pub fn pool(&self) -> Option<&PgPool> {
        match &self.nguon {
            Nguon::Pg(p) => Some(p),
            Nguon::BoNho(_) => None,
        }
    }

    pub fn ten_nguon(&self) -> &'static str {
        match self.nguon {
            Nguon::Pg(_) => "postgres",
            Nguon::BoNho(_) => "bộ nhớ (dữ liệu mẫu)",
        }
    }

    pub fn xoa_dem(&self) {
        self.dem.write().expect("khóa bộ đệm").clear();
        *self.dem_ds.write().expect("khóa bộ đệm") = None;
    }

    /// Chạy đúng truy vấn mà mỗi trang dùng, nên thiếu bảng hay thiếu cột cũng lộ ra. Không đọc
    /// nội dung: một gói có dữ liệu hỏng không được làm cả máy chủ bị gỡ khỏi Service.
    pub async fn kiem_tra(&self) -> anyhow::Result<()> {
        if let Nguon::Pg(pool) = &self.nguon {
            sqlx::query(NAP_GOI).bind("").execute(pool).await?;
        }
        Ok(())
    }

    pub async fn ds_goi(&self) -> anyhow::Result<Vec<TomTatGoi>> {
        match &self.nguon {
            Nguon::BoNho(m) => {
                let m = m.lock().expect("khóa bộ nhớ");
                Ok(vec![TomTatGoi {
                    ma: m.ho_so.goi.ma.clone(),
                    ten: m.ho_so.goi.ten.clone(),
                    ben_moi_thau: m.ho_so.goi.ben_moi_thau.clone(),
                    linh_vuc: LINH_VUC_MAU.into(),
                    buoc: "chuan_bi".into(),
                    ngay_dong_thau: m.ho_so.goi.ngay_dong_thau,
                }])
            }
            Nguon::Pg(pool) => {
                if !self.giu.is_zero()
                    && let Some((luc, ds)) = &*self.dem_ds.read().expect("khóa bộ đệm")
                    && luc.elapsed() < self.giu
                {
                    return Ok(ds.clone());
                }
                let ds: Vec<TomTatGoi> = sqlx::query_as(
                    "select ma, ten, ben_moi_thau, linh_vuc, buoc, ngay_dong_thau from goi_thau order by tao_luc, id",
                )
                .fetch_all(pool)
                .await?;
                if !self.giu.is_zero() {
                    *self.dem_ds.write().expect("khóa bộ đệm") = Some((Instant::now(), ds.clone()));
                }
                Ok(ds)
            }
        }
    }

    pub async fn goi_mac_dinh(&self) -> anyhow::Result<Option<String>> {
        Ok(self.ds_goi().await?.into_iter().next().map(|g| g.ma))
    }

    pub async fn nap(&self, ma: &str) -> anyhow::Result<Option<Arc<DuLieuGoi>>> {
        if !self.giu.is_zero()
            && let Some((luc, dl)) = self.dem.read().expect("khóa bộ đệm").get(ma)
            && luc.elapsed() < self.giu
        {
            return Ok(Some(dl.clone()));
        }
        let dl = match &self.nguon {
            Nguon::BoNho(m) => {
                let m = m.lock().expect("khóa bộ nhớ");
                (m.ho_so.goi.ma == ma).then(|| {
                    DuLieuGoi::moi(m.ho_so.clone(), m.nghien_cuu.clone(), m.trang_thai.clone())
                })
            }
            Nguon::Pg(pool) => nap_pg(pool, ma).await?,
        };
        let Some(dl) = dl else { return Ok(None) };
        let dl = Arc::new(dl);
        if !self.giu.is_zero() {
            self.dem
                .write()
                .expect("khóa bộ đệm")
                .insert(ma.to_string(), (Instant::now(), dl.clone()));
        }
        Ok(Some(dl))
    }

    /// Trả về `false` khi không có gói thầu này.
    pub async fn dat_trang_thai(
        &self,
        ma: &str,
        khoa: &str,
        gia_tri: &str,
    ) -> anyhow::Result<bool> {
        let co = match &self.nguon {
            Nguon::BoNho(m) => {
                let mut m = m.lock().expect("khóa bộ nhớ");
                let co = m.ho_so.goi.ma == ma;
                if co {
                    m.trang_thai.insert(khoa.into(), gia_tri.into());
                }
                co
            }
            Nguon::Pg(pool) => {
                sqlx::query(
                    "insert into trang_thai (goi_id, khoa, gia_tri) select id, $2, $3 from goi_thau where ma = $1 \
                     on conflict (goi_id, khoa) do update set gia_tri = excluded.gia_tri, sua_luc = now()",
                )
                .bind(ma)
                .bind(khoa)
                .bind(gia_tri)
                .execute(pool)
                .await?
                .rows_affected()
                    > 0
            }
        };
        self.xoa_dem();
        Ok(co)
    }

    pub async fn ds_giay_to(&self) -> anyhow::Result<Vec<GiayTo>> {
        match &self.nguon {
            Nguon::BoNho(m) => Ok(m.lock().expect("khóa bộ nhớ").ho_so.giay_to.clone()),
            Nguon::Pg(pool) => {
                let json: String = sqlx::query_scalar(
                    "select coalesce(json_agg(t order by t.id), '[]')::text from giay_to t",
                )
                .fetch_one(pool)
                .await?;
                Ok(serde_json::from_str(&json)?)
            }
        }
    }

    pub async fn them_giay_to(&self, g: GiayTo) -> anyhow::Result<GiayTo> {
        match &self.nguon {
            Nguon::BoNho(m) => m.lock().expect("khóa bộ nhớ").ho_so.giay_to.push(g.clone()),
            Nguon::Pg(pool) => {
                sqlx::query(
                    "insert into giay_to (ten, loai, cua_ai, het_han, ghi_chu, da_xem, nguoi_them_id, nhap_tay) \
                     values ($1, $2, $3, $4, $5, $6, $7, true)",
                )
                .bind(&g.ten)
                .bind(&g.loai)
                .bind(&g.cua_ai)
                .bind(g.het_han)
                .bind(&g.ghi_chu)
                .bind(g.da_xem)
                .bind(g.nguoi_them_id)
                .execute(pool)
                .await?;
            }
        }
        self.xoa_dem();
        Ok(g)
    }
}

/// Một truy vấn duy nhất. `nhan_su_can` và `sua_doi` lưu kiểu `json` (không phải `jsonb`)
/// để giữ thứ tự vai trò như trong hồ sơ mời thầu.
const NAP_GOI: &str = r#"
select json_build_object(
    'goi', json_build_object(
        'ten', g.ten, 'ma', g.ma, 'ben_moi_thau', g.ben_moi_thau, 'ngay_dong_thau', g.ngay_dong_thau,
        'bao_lanh_so_ngay', g.bao_lanh_so_ngay, 'bao_lanh_so_tien', g.bao_lanh_so_tien,
        'nhan_su_can', g.nhan_su_can,
        'yeu_cau', coalesce((select json_agg(y order by y.thu_tu) from yeu_cau y where y.goi_id = g.id), '[]')),
    'sua_doi', g.sua_doi,
    'giay_to', coalesce((select json_agg(t order by t.id) from giay_to t), '[]'),
    'nhan_su', coalesce((select json_agg(n order by n.id) from nhan_su n), '[]'),
    'bao_lanh', g.bao_lanh
)::text,
g.nghien_cuu::text,
coalesce((select json_object_agg(s.khoa, s.gia_tri) from trang_thai s where s.goi_id = g.id), '{}')::text
from goi_thau g where g.ma = $1
"#;

/// Đọc thẳng từ Postgres, không qua bộ đệm.
pub async fn nap_pg(pool: &PgPool, ma: &str) -> anyhow::Result<Option<DuLieuGoi>> {
    let Some((ho_so, nghien_cuu, trang_thai)) =
        sqlx::query_as::<_, (String, String, String)>(NAP_GOI)
            .bind(ma)
            .fetch_optional(pool)
            .await?
    else {
        return Ok(None);
    };
    Ok(Some(DuLieuGoi::moi(
        serde_json::from_str(&ho_so).context("đọc hồ sơ từ Postgres")?,
        serde_json::from_str(&nghien_cuu).context("đọc phần tìm hiểu gói thầu từ Postgres")?,
        serde_json::from_str(&trang_thai)?,
    )))
}

pub async fn chay_migration(pool: &PgPool) -> anyhow::Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("chạy migration")?;
    Ok(())
}

/// Đưa gói thầu mẫu vào Postgres. Chạy lại không sao: gói đã có thì bỏ qua,
/// giấy tờ và nhân sự chỉ thêm khi bảng còn trống.
pub async fn nap_mau(pool: &PgPool) -> anyhow::Result<bool> {
    let hs = nap_ho_so_mau();
    let nc = nap_nghien_cuu_mau();
    let mut tx = pool.begin().await?;
    // Khóa để hai máy chủ khởi động cùng lúc không cùng nạp.
    sqlx::query("select pg_advisory_xact_lock(2027014)")
        .execute(&mut *tx)
        .await?;
    let co: bool = sqlx::query_scalar("select exists(select 1 from goi_thau where ma = $1)")
        .bind(&hs.goi.ma)
        .fetch_one(&mut *tx)
        .await?;
    if co {
        return Ok(false);
    }
    let id: i64 = sqlx::query_scalar(
        "insert into goi_thau (ma, ten, ben_moi_thau, ngay_dong_thau, bao_lanh_so_ngay, bao_lanh_so_tien, \
         nhan_su_can, sua_doi, bao_lanh, nghien_cuu, linh_vuc, buoc) \
         values ($1, $2, $3, $4, $5, $6, $7::json, $8::json, $9::jsonb, $10::jsonb, $11, 'chuan_bi') returning id",
    )
    .bind(&hs.goi.ma)
    .bind(&hs.goi.ten)
    .bind(&hs.goi.ben_moi_thau)
    .bind(hs.goi.ngay_dong_thau)
    .bind(i32::try_from(hs.goi.bao_lanh_so_ngay)?)
    .bind(hs.goi.bao_lanh_so_tien)
    .bind(serde_json::to_string(&hs.goi.nhan_su_can)?)
    .bind(serde_json::to_string(&hs.sua_doi)?)
    .bind(serde_json::to_string(&hs.bao_lanh)?)
    .bind(serde_json::to_string(&nc)?)
    .bind(LINH_VUC_MAU)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "insert into yeu_cau (goi_id, thu_tu, ma, loai, nhom, noi_dung, trang, phong, nguoi, giay_to, \
         truoc_dong_thau, trang_thai) \
         select $1, e.n, r.ma, r.loai, r.nhom, r.noi_dung, r.trang, r.phong, r.nguoi, r.giay_to, \
         r.truoc_dong_thau, r.trang_thai \
         from json_array_elements($2::json) with ordinality as e(v, n), json_to_record(e.v) as r(ma text, loai text, nhom text, noi_dung text, \
         trang int, phong text, nguoi text, giay_to text, truoc_dong_thau int, trang_thai text)",
    )
    .bind(id)
    .bind(serde_json::to_string(&hs.goi.yeu_cau)?)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "insert into giay_to (ten, loai, cua_ai, het_han, ghi_chu, da_xem) \
         select r.ten, r.loai, r.cua_ai, r.het_han, r.ghi_chu, r.da_xem \
         from json_array_elements($1::json) with ordinality as e(v, n), json_to_record(e.v) as r(ten text, loai text, cua_ai text, het_han date, \
         ghi_chu text, da_xem boolean) \
         where not exists (select 1 from giay_to) order by e.n",
    )
    .bind(serde_json::to_string(&hs.giay_to)?)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "insert into nhan_su (ho_ten, so_dinh_danh, vai_tro, chung_chi_het_han) \
         select r.ho_ten, r.so_dinh_danh, r.vai_tro, r.chung_chi_het_han \
         from json_array_elements($1::json) with ordinality as e(v, n), json_to_record(e.v) as r(ho_ten text, so_dinh_danh text, vai_tro text[], \
         chung_chi_het_han date) \
         where not exists (select 1 from nhan_su) order by e.n",
    )
    .bind(serde_json::to_string(&hs.nhan_su)?)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(true)
}
