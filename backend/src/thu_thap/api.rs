//! `/api/tin-thau`, `/api/tin-thau/thong-ke`, `/api/tin-thau/su-kien` (SSE).
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use chrono::NaiveDate;
use serde::Serialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use super::linh_vuc::LinhVuc;
use super::luu::{self, Loc, SoLieu, Tin};
use super::tach::LoaiTin;
use super::{SuKien, TrungTam};
use crate::web::{AppState, Loi};

pub const SO_MAC_DINH: u32 = 30;
pub const SO_TOI_DA: u32 = 100;
const TRANG_TOI_DA: u32 = 10_000;

/// Đọc tham số truy vấn; ô trống coi như không lọc.
pub fn doc_loc(q: &HashMap<String, String>) -> Result<Loc, String> {
    let o = |k: &str| {
        q.get(k)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let ngay = |k: &str| {
        o(k).map(|s| {
            NaiveDate::parse_from_str(&s, "%Y-%m-%d")
                .map_err(|_| format!("{k} phải dạng YYYY-MM-DD"))
        })
        .transpose()
    };
    let so_nguyen = |k: &str, mac_dinh: u32| {
        o(k).map_or(Ok(mac_dinh), |s| {
            s.parse::<u32>()
                .ok()
                .filter(|n| *n >= 1)
                .ok_or_else(|| format!("{k} phải là số nguyên từ 1"))
        })
    };
    let loai = o("loai")
        .map(|s| {
            LoaiTin::tu_ma(&s).ok_or_else(|| {
                format!(
                    "loai phải là một trong: {}",
                    LoaiTin::TAT_CA.map(LoaiTin::ma).join(", ")
                )
            })
        })
        .transpose()?;
    let linh_vuc = o("linh_vuc")
        .map(|s| {
            LinhVuc::tu_ma(&s).ok_or_else(|| {
                format!(
                    "linh_vuc phải là một trong: {}",
                    LinhVuc::TAT_CA.map(LinhVuc::ma).join(", ")
                )
            })
        })
        .transpose()?;
    let q_chu = o("q");
    if q_chu.as_ref().is_some_and(|s| s.chars().count() > 200) {
        return Err("q tối đa 200 ký tự".into());
    }
    let loc = Loc {
        q: q_chu,
        loai,
        linh_vuc,
        tinh: o("tinh"),
        tu: ngay("tu")?,
        den: ngay("den")?,
        trang: so_nguyen("trang", 1)?.min(TRANG_TOI_DA),
        so: so_nguyen("so", SO_MAC_DINH)?.min(SO_TOI_DA),
    };
    if let (Some(tu), Some(den)) = (loc.tu, loc.den)
        && tu > den
    {
        return Err("tu phải trước hoặc bằng den".into());
    }
    Ok(loc)
}

#[derive(Serialize)]
pub struct DanhSach {
    pub tong: i64,
    pub trang: u32,
    pub so: u32,
    pub muc: Vec<Tin>,
    /// `false` khi máy chủ chạy không có Postgres: không thu tin, danh sách luôn rỗng.
    pub co_csdl: bool,
}

pub async fn ds_tin(
    State(st): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, Loi> {
    let loc = doc_loc(&q).map_err(Loi::SaiDuLieu)?;
    let (tong, muc) = match st.kho.pool() {
        Some(pool) => luu::danh_sach(pool, &loc).await?,
        None => (0, Vec::new()),
    };
    Ok(Json(DanhSach {
        tong,
        trang: loc.trang,
        so: loc.so,
        muc,
        co_csdl: st.kho.pool().is_some(),
    }))
}

#[derive(Serialize)]
pub struct ThongKe {
    #[serde(flatten)]
    pub so_lieu: SoLieu,
    /// Máy chủ này đang tải một nguồn nào đó.
    pub dang_thu: bool,
    pub chu_ky_giay: u64,
    pub co_csdl: bool,
    /// Máy chủ này có tự thu định kỳ không (`BIDPROOF_THU_THAP`).
    pub tu_thu: bool,
}

pub async fn thong_ke(State(st): State<Arc<AppState>>) -> Result<impl IntoResponse, Loi> {
    let so_lieu = match st.kho.pool() {
        Some(pool) => luu::so_lieu(pool).await?,
        None => luu::so_lieu_rong(),
    };
    let tt: &TrungTam = &st.thu_thap;
    Ok(Json(ThongKe {
        so_lieu,
        dang_thu: tt.dang_thu(),
        chu_ky_giay: tt.chu_ky.as_secs(),
        co_csdl: st.kho.pool().is_some(),
        tu_thu: tt.tu_thu(),
    }))
}

fn thanh_su_kien(s: SuKien) -> Option<Event> {
    match s {
        SuKien::Tin(t) => Event::default()
            .event("tin")
            .id(t.id.to_string())
            .json_data(&*t)
            .ok(),
        SuKien::LanThu(l) => Event::default().event("lan_thu").json_data(&l).ok(),
    }
}

/// SSE: `event: tin` (một `Tin`), `event: lan_thu` (một lượt thu). Keep-alive mỗi 15 giây.
/// Trình duyệt chậm bị lỡ sự kiện thì nhận `event: tre` để tự tải lại danh sách.
pub async fn su_kien(State(st): State<Arc<AppState>>) -> impl IntoResponse {
    let dong = BroadcastStream::new(st.thu_thap.dang_ky()).filter_map(|r| match r {
        Ok(s) => thanh_su_kien(s).map(Ok::<_, Infallible>),
        Err(tokio_stream::wrappers::errors::BroadcastStreamRecvError::Lagged(n)) => {
            Some(Ok(Event::default().event("tre").data(n.to_string())))
        }
    });
    let mo_dau = tokio_stream::once(Ok(Event::default()
        .retry(Duration::from_secs(5))
        .comment("ket noi")));
    (
        [("x-accel-buffering", "no"), ("cache-control", "no-cache")],
        Sse::new(mo_dau.chain(dong)).keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("song"),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(cap: &[(&str, &str)]) -> HashMap<String, String> {
        cap.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn loc_mac_dinh_va_gioi_han() {
        let l = doc_loc(&q(&[("q", " "), ("loai", ""), ("so", "500")])).unwrap();
        assert_eq!(l.q, None);
        assert_eq!(l.loai, None);
        assert_eq!(l.so, SO_TOI_DA);
        assert_eq!(l.trang, 1);
        let l = doc_loc(&q(&[
            ("loai", "dau_gia"),
            ("tu", "2026-12-01"),
            ("den", "2026-12-23"),
        ]))
        .unwrap();
        assert_eq!(l.loai, Some(LoaiTin::DauGia));
        let l = doc_loc(&q(&[("linh_vuc", "so_hoa")])).unwrap();
        assert_eq!(l.linh_vuc, Some(LinhVuc::SoHoa));
        assert!(doc_loc(&q(&[("linh_vuc", "dat")])).is_err());
        assert!(doc_loc(&q(&[("loai", "dat")])).is_err());
        assert!(doc_loc(&q(&[("tu", "23/12/2026")])).is_err());
        assert!(doc_loc(&q(&[("so", "0")])).is_err());
        assert!(doc_loc(&q(&[("tu", "2026-12-24"), ("den", "2026-12-23")])).is_err());
    }
}
