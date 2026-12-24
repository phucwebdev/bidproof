//! Chạy máy chủ: `bidproof`. Nạp gói mẫu vào Postgres: `bidproof nap-mau`.
//! Thêm tệp nộp và thư viện mẫu để xem trọn luồng: `bidproof nap-luong-mau`.
//! Nạp gói thầu đã công khai từ thư mục CSV: `bidproof nap-goi <thư mục>`.
//! Xuất bản demo một tệp: `bidproof xuat-demo demo.html`.
//! Thu tin đấu thầu một lượt rồi thoát: `bidproof thu-thap`.
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use bidproof::kho::{self, Kho};
use bidproof::luong_mau;
use bidproof::nguoi_dung;
use bidproof::nop;
use bidproof::tham_muu;
use bidproof::thu_thap::{self, TrungTam};
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::{AppState, app};
use tracing_subscriber::EnvFilter;

fn bien(ten: &str) -> Option<String> {
    std::env::var(ten).ok().filter(|s| !s.trim().is_empty())
}

fn bien_so<T: std::str::FromStr>(ten: &str, mac_dinh: T) -> anyhow::Result<T> {
    bien(ten).map_or(Ok(mac_dinh), |s| {
        s.parse()
            .map_err(|_| anyhow::anyhow!("{ten}={s} không phải số"))
    })
}

async fn tao_kho(chay_migration: bool) -> anyhow::Result<Kho> {
    let Some(url) = bien("DATABASE_URL") else {
        return Ok(Kho::bo_nho());
    };
    let pool = Kho::ket_noi(&url, bien_so("DB_MAX_CONN", 10)?).await?;
    if chay_migration {
        kho::chay_migration(&pool).await?;
    }
    Ok(Kho::postgres(
        pool,
        Duration::from_secs(bien_so("BIDPROOF_CACHE_GIAY", 30)?),
    ))
}

/// Chu kỳ thu (`BIDPROOF_THU_GIAY`), tối thiểu 60 giây.
fn chu_ky_thu() -> anyhow::Result<Duration> {
    let giay = bien_so("BIDPROOF_THU_GIAY", thu_thap::CHU_KY_MAC_DINH)?;
    if giay < thu_thap::CHU_KY_TOI_THIEU {
        tracing::warn!(
            "BIDPROOF_THU_GIAY={giay} nhỏ quá, dùng {} giây",
            thu_thap::CHU_KY_TOI_THIEU
        );
    }
    Ok(Duration::from_secs(giay.max(thu_thap::CHU_KY_TOI_THIEU)))
}

async fn tat() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.ok() };
    #[cfg(unix)]
    let sigterm = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("nghe SIGTERM")
            .recv()
            .await
    };
    #[cfg(not(unix))]
    let sigterm = std::future::pending::<Option<()>>();
    tokio::select! { _ = ctrl_c => {}, _ = sigterm => {} }
    tracing::info!("đang tắt máy chủ");
}

/// Gọi /healthz của máy chủ đang chạy trong cùng máy. Dùng cho HEALTHCHECK của Docker,
/// vì ảnh distroless không có curl hay shell.
async fn kiem_tra_song(cong: u16) -> anyhow::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let lam = async {
        let mut tcp = tokio::net::TcpStream::connect(("127.0.0.1", cong)).await?;
        tcp.write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        let mut dau = [0u8; 12];
        tcp.read_exact(&mut dau).await?;
        anyhow::Ok(dau)
    };
    let dau = tokio::time::timeout(Duration::from_secs(3), lam)
        .await
        .context("quá 3 giây không trả lời")??;
    anyhow::ensure!(
        dau.ends_with(b" 200"),
        "/healthz trả về {}",
        String::from_utf8_lossy(&dau)
    );
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Đọc .env nếu có; biến môi trường đặt sẵn được ưu tiên.
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "bidproof=info,tower_http=info".into()),
        )
        .init();
    let dich_vu = tao_dich_vu(bien("BIDPROOF_VNPT").as_deref())?;
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("nap-mau") => {
            let kho = tao_kho(true).await?;
            let pool = kho.pool().context("nap-mau cần DATABASE_URL")?;
            let moi = kho::nap_mau(pool).await?;
            tham_muu::nap_mau(pool).await?;
            println!(
                "{}",
                if moi {
                    "Đã nạp gói thầu mẫu"
                } else {
                    "Gói thầu mẫu đã có, bỏ qua"
                }
            );
        }
        Some("nap-luong-mau") => {
            let kho = tao_kho(true).await?;
            let pool = kho
                .pool()
                .context("nap-luong-mau cần DATABASE_URL")?
                .clone();
            kho::nap_mau(&pool).await?;
            tham_muu::nap_mau(&pool).await?;
            nguoi_dung::nap_nguoi_mau(&pool).await?;
            let moi = luong_mau::nap(Arc::new(AppState::moi(kho, dich_vu)), &pool).await?;
            println!(
                "{}",
                if moi {
                    "Đã nạp tệp nộp và thư viện mẫu"
                } else {
                    "Gói mẫu đã có tệp hoặc thư viện, bỏ qua"
                }
            );
        }
        Some("nap-goi") => {
            let thu_muc = args
                .get(1)
                .context("cách dùng: bidproof nap-goi <thư mục CSV>")?;
            let kho = tao_kho(true).await?;
            let pool = kho.pool().context("nap-goi cần DATABASE_URL")?;
            let kq = tham_muu::nap_csv(pool, std::path::Path::new(thu_muc)).await?;
            println!(
                "Đã nạp {} gói, {} nhà thầu; bỏ qua {} dòng thiếu giá hoặc ngày đăng",
                kq.goi, kq.nha_thau, kq.bo_qua
            );
        }
        Some("migrate") => {
            let kho = tao_kho(true).await?;
            kho.pool().context("migrate cần DATABASE_URL")?;
            println!("Đã chạy migration");
        }
        Some("xuat-demo") => {
            let duong = args
                .get(1)
                .context("cách dùng: bidproof xuat-demo demo.html")?;
            // Bản demo luôn dùng dữ liệu mẫu, không đọc Postgres.
            let st = AppState::moi(Kho::bo_nho(), dich_vu);
            std::fs::write(duong, bidproof::xuat_demo::xuat(&st).await?)?;
            println!("Đã ghi {duong}");
        }
        Some("kiem-tra-song") => kiem_tra_song(bien_so("PORT", 8000u16)?).await?,
        Some("thu-thap") => {
            let kho = tao_kho(bien("BIDPROOF_MIGRATE").as_deref() != Some("0")).await?;
            let pool = kho.pool().context("thu-thap cần DATABASE_URL")?;
            let mut loi = 0;
            for l in thu_thap::thu_mot_luot(pool).await? {
                match &l.loi {
                    Some(e) => {
                        loi += 1;
                        println!("{}: lỗi: {e}", l.nguon);
                    }
                    None => println!("{}: đọc {}, mới {}", l.nguon, l.so_doc, l.so_moi),
                }
            }
            // Mọi nguồn đều lỗi thì trả mã lỗi để cron/CronJob báo.
            anyhow::ensure!(
                loi < thu_thap::nguon::NGUON_MAC_DINH.len(),
                "không thu được nguồn nào"
            );
        }
        Some("tach-lai") => {
            let kho = tao_kho(true).await?;
            let pool = kho.pool().context("tach-lai cần DATABASE_URL")?;
            println!(
                "Đã tách lại, {} tin thay đổi",
                thu_thap::luu::tach_lai(pool).await?
            );
        }
        Some(khac) => {
            anyhow::bail!(
                "không biết lệnh {khac}; dùng: nap-mau, nap-luong-mau, nap-goi <thư mục>, migrate, xuat-demo <tệp>, kiem-tra-song, thu-thap, tach-lai"
            )
        }
        None => {
            let kho = tao_kho(bien("BIDPROOF_MIGRATE").as_deref() != Some("0")).await?;
            if let Some(pool) = kho.pool()
                && bien("BIDPROOF_NAP_MAU").as_deref() == Some("1")
                && kho::nap_mau(pool).await?
            {
                tracing::info!("đã nạp gói thầu mẫu vào Postgres");
            }
            if let Some(pool) = kho.pool() {
                if bien("BIDPROOF_NAP_MAU").as_deref() == Some("1") {
                    nguoi_dung::nap_nguoi_mau(pool).await?;
                    tham_muu::nap_mau(pool).await?;
                }
                if let (Some(ten), Some(mk)) = (
                    bien("BIDPROOF_QUAN_TRI_TEN"),
                    bien("BIDPROOF_QUAN_TRI_MAT_KHAU"),
                ) && nguoi_dung::tao_quan_tri(pool, &ten, &mk).await?
                {
                    tracing::info!("đã tạo tài khoản quản trị đầu tiên");
                }
                if let Some(ds) = bien("BIDPROOF_TAI_KHOAN") {
                    let so = nguoi_dung::dat_mat_khau(pool, &ds).await?;
                    tracing::info!("đã đặt mật khẩu lần đầu cho {so} tài khoản");
                }
                // Sau BIDPROOF_TAI_KHOAN, để máy chủ nào muốn thì đặt mật khẩu khác cho khách.
                if bien("BIDPROOF_NAP_MAU").as_deref() == Some("1") {
                    nguoi_dung::dat_mat_khau(pool, nguoi_dung::KHACH_CONG_KHAI).await?;
                }
                if !nguoi_dung::co_ai_vao_duoc(pool).await? {
                    tracing::warn!(
                        "chưa nhân sự nào có mật khẩu nên không nhân sự nào đăng nhập được: đặt BIDPROOF_TAI_KHOAN hoặc BIDPROOF_QUAN_TRI_TEN và BIDPROOF_QUAN_TRI_MAT_KHAU"
                    );
                }
            }
            tracing::info!("dữ liệu: {}", kho.ten_nguon());
            let dia_chi = format!(
                "{}:{}",
                bien("HOST").unwrap_or("127.0.0.1".into()),
                bien_so("PORT", 8000u16)?
            );
            let nghe = tokio::net::TcpListener::bind(&dia_chi)
                .await
                .with_context(|| format!("không mở được {dia_chi}"))?;
            let tt = Arc::new(TrungTam::moi(chu_ky_thu()?));
            match kho.pool() {
                Some(pool) => {
                    nop::chay_nen(pool.clone());
                    thu_thap::nghe_postgres(pool.clone(), tt.clone());
                    if bien("BIDPROOF_THU_THAP").as_deref() != Some("0") {
                        thu_thap::chay_nen(pool.clone(), tt.clone())?;
                        tracing::info!("tự thu tin đấu thầu mỗi {} giây", tt.chu_ky.as_secs());
                    } else {
                        tracing::info!("BIDPROOF_THU_THAP=0: không tự thu, chỉ đẩy sự kiện");
                    }
                }
                None => tracing::info!("không có DATABASE_URL: không thu tin đấu thầu"),
            }
            let mut st = AppState::moi(kho, dich_vu);
            st.thu_thap = tt;
            tracing::info!("BidProof chạy ở http://{dia_chi}");
            axum::serve(nghe, app(Arc::new(st)))
                .with_graceful_shutdown(tat())
                .await?;
        }
    }
    Ok(())
}
