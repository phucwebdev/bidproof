//! Tự thu tin đấu thầu từ nguồn công khai vào Postgres và đẩy tin mới cho trình duyệt qua SSE.
//!
//! - `nguon.rs`: danh sách nguồn (RSS Báo Đấu thầu) và cách tải.
//! - `rss.rs`: đọc RSS. `tach.rs`: tách loại tin, tỉnh, giá trị, nhà thầu từ chữ.
//! - `linh_vuc.rs`: xếp tin vào lĩnh vực.
//! - `luu.rs`: ghi, đọc Postgres. `api.rs`: `/api/tin-thau...`.
//!
//! Sự kiện thời gian thực: trigger trong Postgres gọi `pg_notify` khi có tin hay lượt thu mới;
//! mỗi máy chủ LISTEN rồi phát vào kênh `broadcast` của nó, nên mọi pod đều nhận, kể cả khi
//! lượt thu chạy ở pod khác hay ở lệnh `bidproof thu-thap`. Không LISTEN được thì tác vụ thu
//! của chính máy chủ phát thẳng.
pub mod api;
pub mod linh_vuc;
pub mod luu;
pub mod nguon;
pub mod rss;
pub mod tach;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::Utc;
use sqlx::PgPool;
use sqlx::postgres::{PgListener, PgPoolOptions};
use tokio::sync::broadcast;

use luu::{LanThu, Tin};
use nguon::{KetQuaTai, NGUON_MAC_DINH, Nguon};

pub const CHU_KY_MAC_DINH: u64 = 300;
pub const CHU_KY_TOI_THIEU: u64 = 60;
/// Lệch giờ giữa các feed để không gọi dồn một lúc.
const LECH_GIUA_FEED: Duration = Duration::from_secs(7);
/// Lỗi liên tiếp thì chờ gấp đôi mỗi lần, tối đa chừng này.
const CHO_TOI_DA: Duration = Duration::from_secs(3600);
const GIU_NHAT_KY_NGAY: i32 = 30;

#[derive(Debug, Clone)]
pub enum SuKien {
    Tin(Box<Tin>),
    LanThu(LanThu),
}

/// Trạng thái thu thập của một máy chủ, nằm trong `AppState`.
pub struct TrungTam {
    tx: broadcast::Sender<SuKien>,
    dang_chay: AtomicUsize,
    nghe_pg: AtomicBool,
    tu_thu: AtomicBool,
    pub chu_ky: Duration,
}

impl TrungTam {
    pub fn moi(chu_ky: Duration) -> Self {
        Self {
            tx: broadcast::channel(256).0,
            dang_chay: AtomicUsize::new(0),
            nghe_pg: AtomicBool::new(false),
            tu_thu: AtomicBool::new(false),
            chu_ky,
        }
    }

    pub fn dang_ky(&self) -> broadcast::Receiver<SuKien> {
        self.tx.subscribe()
    }

    /// Máy chủ này có đang tải nguồn nào không.
    pub fn dang_thu(&self) -> bool {
        self.dang_chay.load(Ordering::Relaxed) > 0
    }

    /// Máy chủ này có chạy vòng thu định kỳ không.
    pub fn tu_thu(&self) -> bool {
        self.tu_thu.load(Ordering::Relaxed)
    }

    fn phat(&self, s: SuKien) {
        // Không ai nghe thì bỏ, không phải lỗi.
        let _ = self.tx.send(s);
    }
}

impl Default for TrungTam {
    fn default() -> Self {
        Self::moi(Duration::from_secs(CHU_KY_MAC_DINH))
    }
}

struct DangChay<'a>(&'a AtomicUsize);

impl<'a> DangChay<'a> {
    fn bat(n: &'a AtomicUsize) -> Self {
        n.fetch_add(1, Ordering::Relaxed);
        Self(n)
    }
}

impl Drop for DangChay<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Kết quả một lượt của một nguồn.
pub struct KetQuaLuot {
    pub lan_thu: LanThu,
    pub id_moi: Vec<i64>,
    pub etag: Option<String>,
    pub ttl: Option<Duration>,
}

/// Tải một nguồn, lưu tin mới, ghi `lan_thu`. Lỗi tải hay đọc được ghi vào `lan_thu.loi`;
/// chỉ lỗi ghi Postgres mới trả `Err`.
pub async fn thu_mot(
    pool: &PgPool,
    http: &reqwest::Client,
    nguon: &Nguon,
    etag: Option<&str>,
    tt: Option<&TrungTam>,
) -> anyhow::Result<KetQuaLuot> {
    let _dang = tt.map(|t| DangChay::bat(&t.dang_chay));
    let bat_dau = Utc::now();
    let (so_doc, id_moi, loi, etag_moi, ttl) = match nguon.tai(http, etag).await {
        Ok(KetQuaTai::KhongDoi) => (0, Vec::new(), None, etag.map(str::to_string), None),
        Ok(KetQuaTai::Moi { tin, etag, ttl }) => {
            let ids = luu::luu_tin(pool, &tin).await?;
            (tin.len(), ids, None, etag, ttl)
        }
        Err(e) => (0, Vec::new(), Some(format!("{e:#}")), None, None),
    };
    let lan_thu = LanThu {
        nguon: nguon.ma().to_string(),
        bat_dau,
        ket_thuc: Utc::now(),
        so_doc: i32::try_from(so_doc).unwrap_or(i32::MAX),
        so_moi: i32::try_from(id_moi.len()).unwrap_or(i32::MAX),
        loi,
    };
    luu::ghi_lan_thu(pool, &lan_thu).await?;
    if let Some(tt) = tt
        && !tt.nghe_pg.load(Ordering::Relaxed)
    {
        for t in luu::doc_tin(pool, &id_moi).await? {
            tt.phat(SuKien::Tin(Box::new(t)));
        }
        tt.phat(SuKien::LanThu(lan_thu.clone()));
    }
    Ok(KetQuaLuot {
        lan_thu,
        id_moi,
        etag: etag_moi,
        ttl,
    })
}

/// Một lượt cho mọi nguồn, dùng cho `bidproof thu-thap` (cron, CronJob).
pub async fn thu_mot_luot(pool: &PgPool) -> anyhow::Result<Vec<LanThu>> {
    let http = nguon::tao_http()?;
    let mut ds = Vec::new();
    for (i, n) in NGUON_MAC_DINH.iter().enumerate() {
        if i > 0 {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        ds.push(thu_mot(pool, &http, n, None, None).await?.lan_thu);
    }
    luu::don_lan_thu(pool, GIU_NHAT_KY_NGAY).await?;
    Ok(ds)
}

/// Lệch ngẫu nhiên nhỏ (0..toi_da) để nhiều pod không gọi trùng nhịp. Không cần ngẫu nhiên mạnh.
fn lech(toi_da: Duration) -> Duration {
    let ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let ms = toi_da.as_millis().max(1) as u64;
    Duration::from_millis(u64::from(ns) % ms)
}

/// Thời gian chờ đến lượt sau: lỗi thì lùi dần, không thì theo chu kỳ và `<ttl>` của feed.
fn cho_lan_sau(chu_ky: Duration, ttl: Option<Duration>, loi_lien_tiep: u32) -> Duration {
    if loi_lien_tiep == 0 {
        return chu_ky.max(ttl.unwrap_or_default());
    }
    let mu = loi_lien_tiep.saturating_sub(1).min(10);
    (Duration::from_secs(60) * 2u32.pow(mu)).clamp(Duration::from_secs(60), CHO_TOI_DA)
}

/// Chạy mãi: mỗi nguồn một vòng riêng, lượt đầu chạy ngay (lệch vài giây giữa các feed).
pub fn chay_nen(pool: PgPool, tt: Arc<TrungTam>) -> anyhow::Result<()> {
    let http = nguon::tao_http()?;
    tt.tu_thu.store(true, Ordering::Relaxed);
    // Quy tắc tách vừa đổi thì tin cũ được tách lại một lần, không cần chạy lệnh tay.
    let pool_cu = pool.clone();
    tokio::spawn(async move {
        match luu::tach_lai(&pool_cu).await {
            Ok(0) => {}
            Ok(n) => tracing::info!("đã tách lại {n} tin cũ theo quy tắc mới"),
            Err(e) => tracing::warn!("tách lại tin cũ: {e:#}"),
        }
    });
    for (i, n) in NGUON_MAC_DINH.into_iter().enumerate() {
        let (pool, tt, http) = (pool.clone(), tt.clone(), http.clone());
        tokio::spawn(async move {
            tokio::time::sleep(LECH_GIUA_FEED * i as u32).await;
            let mut etag: Option<String> = None;
            let mut loi_lien_tiep = 0u32;
            loop {
                let ttl = match thu_mot(&pool, &http, &n, etag.as_deref(), Some(&tt)).await {
                    Ok(k) => {
                        if let Some(l) = &k.lan_thu.loi {
                            loi_lien_tiep += 1;
                            tracing::warn!("thu {}: {l}", n.ma());
                        } else {
                            loi_lien_tiep = 0;
                            etag = k.etag;
                            if !k.id_moi.is_empty() {
                                tracing::info!(
                                    "thu {}: {} tin mới / {} mục",
                                    n.ma(),
                                    k.lan_thu.so_moi,
                                    k.lan_thu.so_doc
                                );
                            }
                        }
                        k.ttl
                    }
                    Err(e) => {
                        loi_lien_tiep += 1;
                        tracing::error!("thu {}: không ghi được Postgres: {e:#}", n.ma());
                        None
                    }
                };
                if i == 0
                    && loi_lien_tiep == 0
                    && let Err(e) = luu::don_lan_thu(&pool, GIU_NHAT_KY_NGAY).await
                {
                    tracing::warn!("dọn nhật ký thu: {e:#}");
                }
                let cho =
                    cho_lan_sau(tt.chu_ky, ttl, loi_lien_tiep) + lech(Duration::from_secs(15));
                tokio::time::sleep(cho).await;
            }
        });
    }
    Ok(())
}

/// LISTEN `tin_thau_moi`, `lan_thu_moi` bằng một kết nối riêng và phát vào `broadcast`.
/// Mất kết nối thì `PgListener` tự nối lại; tin báo trong lúc mất kết nối thì mất.
pub fn nghe_postgres(pool: PgPool, tt: Arc<TrungTam>) {
    tokio::spawn(async move {
        let mut cho = Duration::from_secs(1);
        loop {
            if let Err(e) = nghe_mot_lan(&pool, &tt).await {
                tracing::warn!("LISTEN Postgres lỗi, thử lại sau {}s: {e:#}", cho.as_secs());
            }
            tt.nghe_pg.store(false, Ordering::Relaxed);
            tokio::time::sleep(cho).await;
            cho = (cho * 2).min(Duration::from_secs(60));
        }
    });
}

async fn nghe_mot_lan(pool: &PgPool, tt: &TrungTam) -> anyhow::Result<()> {
    // Pool riêng một kết nối: LISTEN giữ kết nối mãi, không lấy bớt của pool chính.
    let rieng = PgPoolOptions::new()
        .max_connections(1)
        .max_lifetime(None)
        .idle_timeout(None)
        .connect_with((*pool.connect_options()).clone())
        .await?;
    let mut nghe = PgListener::connect_with(&rieng).await?;
    nghe.listen_all(["tin_thau_moi", "lan_thu_moi"]).await?;
    tt.nghe_pg.store(true, Ordering::Relaxed);
    tracing::info!("đang LISTEN tin_thau_moi, lan_thu_moi");
    loop {
        let Some(bao) = nghe.try_recv().await? else {
            // Mất kết nối, PgListener đã nối lại và LISTEN lại.
            tracing::warn!("LISTEN Postgres vừa nối lại, có thể đã lỡ vài sự kiện");
            continue;
        };
        let Ok(id) = bao.payload().parse::<i64>() else {
            continue;
        };
        match bao.channel() {
            "tin_thau_moi" => {
                for t in luu::doc_tin(pool, &[id]).await? {
                    tt.phat(SuKien::Tin(Box::new(t)));
                }
            }
            "lan_thu_moi" => {
                if let Some(l) = luu::doc_lan_thu(pool, id).await? {
                    tt.phat(SuKien::LanThu(l));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cho_theo_ttl_va_lui_khi_loi() {
        let ck = Duration::from_secs(300);
        assert_eq!(cho_lan_sau(ck, None, 0), ck);
        assert_eq!(
            cho_lan_sau(ck, Some(Duration::from_secs(600)), 0),
            Duration::from_secs(600)
        );
        assert_eq!(cho_lan_sau(ck, Some(Duration::from_secs(60)), 0), ck);
        assert_eq!(cho_lan_sau(ck, None, 1), Duration::from_secs(60));
        assert_eq!(cho_lan_sau(ck, None, 3), Duration::from_secs(240));
        assert_eq!(cho_lan_sau(ck, None, 30), CHO_TOI_DA);
        assert!(lech(Duration::from_secs(15)) < Duration::from_secs(15));
    }
}
