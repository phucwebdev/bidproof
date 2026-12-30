//! Nguồn tin. Hiện có RSS của Báo Đấu thầu. Muốn thêm nguồn khác thì thêm biến thể vào `Nguon`
//! và cài `tai` cho nó; phần lưu, lịch thu và SSE dùng chung.
//!
//! Không dùng muasamcong.mof.gov.vn: API tìm kiếm của trang đó đòi token reCAPTCHA mỗi lần gọi.
use std::time::Duration;

use anyhow::Context;
use chrono::{DateTime, Utc};
use reqwest::StatusCode;
use reqwest::header::{ETAG, IF_NONE_MATCH};

use super::rss::{MucRss, doc_feed};
use super::tach::{KetQuaTach, chuan_hoa, tach};

/// User-Agent chung, không chứa thông tin người hay máy chủ.
pub const USER_AGENT: &str = "BidProofBot/0.1 (+thu thap tin dau thau cong khai)";
/// Feed lớn hơn mức này thì coi là lỗi, không đọc tiếp.
const TOI_DA_BYTE: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeedRss {
    /// Khóa ghi vào `lan_thu.nguon`, ví dụ `baodauthau/dau-thau`.
    pub ma: &'static str,
    /// Ghi vào `tin_thau.nguon`.
    pub trang: &'static str,
    /// Dùng khi mục không có `<category>`.
    pub chuyen_muc: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nguon {
    Rss(FeedRss),
}

/// Các feed của Báo Đấu thầu (Bộ Tài chính); robots.txt cho phép, `<ttl>` 5 phút.
pub const NGUON_MAC_DINH: [Nguon; 4] = [
    Nguon::Rss(FeedRss {
        ma: "baodauthau/dau-thau",
        trang: "baodauthau.vn",
        chuyen_muc: "Đấu thầu",
        url: "https://baodauthau.vn/rss/dau-thau-2.rss",
    }),
    Nguon::Rss(FeedRss {
        ma: "baodauthau/ho-so-nha-thau",
        trang: "baodauthau.vn",
        chuyen_muc: "Hồ sơ nhà thầu",
        url: "https://baodauthau.vn/rss/ho-so-nha-thau-57.rss",
    }),
    Nguon::Rss(FeedRss {
        ma: "baodauthau/dau-gia",
        trang: "baodauthau.vn",
        chuyen_muc: "Đấu giá",
        url: "https://baodauthau.vn/rss/dau-gia-16.rss",
    }),
    Nguon::Rss(FeedRss {
        ma: "baodauthau/dau-tu",
        trang: "baodauthau.vn",
        chuyen_muc: "Dự án đầu tư",
        url: "https://baodauthau.vn/rss/dau-tu-3.rss",
    }),
];

/// Một tin đã đọc và tách, chưa lưu.
#[derive(Debug, Clone)]
pub struct TinMoi {
    pub nguon: String,
    pub chuyen_muc: String,
    pub tieu_de: String,
    pub tom_tat: String,
    pub link: String,
    pub anh: Option<String>,
    pub dang_luc: Option<DateTime<Utc>>,
    pub tach: KetQuaTach,
}

pub enum KetQuaTai {
    /// Máy chủ trả 304: feed không đổi từ lần trước.
    KhongDoi,
    Moi {
        tin: Vec<TinMoi>,
        etag: Option<String>,
        /// Theo `<ttl>` của feed.
        ttl: Option<Duration>,
    },
}

/// Gọi trước khi tạo mọi `reqwest::Client`; thiếu thì lần gọi HTTPS đầu tiên làm sập luồng.
pub fn bat_ma_hoa() {
    // reqwest dùng rustls không kèm bộ mã hóa; chọn ring như sqlx (aws-lc-rs cần thêm công cụ
    // biên dịch C trong ảnh Docker). ring bị đánh dấu cũ chỉ vì chưa có trao đổi khóa hậu lượng
    // tử, đủ cho việc đọc RSS công khai. Đã cài thì bỏ qua.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
}

pub fn tao_http() -> anyhow::Result<reqwest::Client> {
    bat_ma_hoa();
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(20))
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .context("không tạo được HTTP client")
}

impl Nguon {
    pub fn ma(&self) -> &'static str {
        match self {
            Self::Rss(f) => f.ma,
        }
    }

    /// Tải và tách. `etag` là ETag lần trước để máy chủ trả 304 nếu không đổi.
    pub async fn tai(
        &self,
        http: &reqwest::Client,
        etag: Option<&str>,
    ) -> anyhow::Result<KetQuaTai> {
        match self {
            Self::Rss(f) => tai_rss(f, http, etag).await,
        }
    }
}

async fn tai_rss(
    f: &FeedRss,
    http: &reqwest::Client,
    etag: Option<&str>,
) -> anyhow::Result<KetQuaTai> {
    let mut req = http.get(f.url);
    if let Some(e) = etag {
        req = req.header(IF_NONE_MATCH, e);
    }
    let mut r = req
        .send()
        .await
        .with_context(|| format!("không tải được {}", f.url))?;
    if r.status() == StatusCode::NOT_MODIFIED {
        return Ok(KetQuaTai::KhongDoi);
    }
    anyhow::ensure!(
        r.status().is_success(),
        "{} trả về HTTP {}",
        f.url,
        r.status()
    );
    let etag = r
        .headers()
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let mut than = Vec::new();
    while let Some(phan) = r.chunk().await.context("đọc dở thì mất kết nối")? {
        than.extend_from_slice(&phan);
        anyhow::ensure!(
            than.len() <= TOI_DA_BYTE,
            "{} lớn hơn {} MB",
            f.url,
            TOI_DA_BYTE >> 20
        );
    }
    let xml = String::from_utf8(than).context("feed không phải UTF-8")?;
    let feed = doc_feed(&xml).with_context(|| format!("đọc RSS {}", f.url))?;
    let tin = feed.muc.into_iter().map(|m| tin_tu_rss(f, m)).collect();
    Ok(KetQuaTai::Moi {
        tin,
        etag,
        ttl: feed
            .ttl_phut
            .filter(|p| *p > 0)
            .map(|p| Duration::from_secs(u64::from(p.min(24 * 60)) * 60)),
    })
}

pub fn tin_tu_rss(f: &FeedRss, m: MucRss) -> TinMoi {
    let chuyen_muc = m.chuyen_muc.unwrap_or_else(|| chuan_hoa(f.chuyen_muc));
    TinMoi {
        tach: tach(&m.tieu_de, &m.tom_tat, &chuyen_muc),
        nguon: f.trang.to_string(),
        chuyen_muc,
        tieu_de: m.tieu_de,
        tom_tat: m.tom_tat,
        link: m.link,
        anh: m.anh,
        dang_luc: m.dang_luc.map(|d| d.with_timezone(&Utc)),
    }
}
