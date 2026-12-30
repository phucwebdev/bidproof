//! Chỗ cắm mô hình AI chung cho BidProof (`BIDPROOF_AI=tat|gemini|vnpt`).
//!
//! Mọi số tiền, ngày tháng và kết luận "Đạt" vẫn do quy tắc Rust tính.
//! AI chỉ lập bản nháp yêu cầu kèm số trang và câu gốc để người duyệt kiểm lại.
//! Kết quả AI và lịch sử gọi luôn lưu vào Postgres; chạy AI lần hai không ghi đè dòng người đã sửa.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use unicode_normalization::UnicodeNormalization;

use crate::nguoi_dung::{NguoiDung, PHONG, can_pool};
use crate::quy_trinh::{GhiNhatKy, ghi_nhat_ky, khoa_goi};
use crate::web::{AppState, Loi, kiem_xem, o_chu};

const GIOI_HAN_MAC_DINH: i64 = 20;
const SO_CHU_TOI_DA_PROMPT: usize = 280_000;

/// `GEMINI_MODEL`, để trống thì dùng mô hình mặc định.
pub fn ten_mo_hinh() -> String {
    std::env::var("GEMINI_MODEL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| crate::agent_ai::MO_HINH_MAC_DINH.into())
}

pub(crate) fn gioi_han_ngay() -> i64 {
    std::env::var("BIDPROOF_AI_GIOI_HAN_NGAY")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .filter(|n| (1..=1000).contains(n))
        .unwrap_or(GIOI_HAN_MAC_DINH)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheDoAi {
    Tat,
    Gemini,
    Vnpt,
}

impl CheDoAi {
    pub fn tu_env() -> Self {
        match std::env::var("BIDPROOF_AI")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str()
        {
            "gemini" => Self::Gemini,
            "vnpt" => Self::Vnpt,
            _ => Self::Tat,
        }
    }

    pub fn ma(self) -> &'static str {
        match self {
            Self::Tat => "tat",
            Self::Gemini => "gemini",
            Self::Vnpt => "vnpt",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YeuCauTrich {
    pub loai: String,
    #[serde(default)]
    pub nhom: String,
    pub noi_dung: String,
    pub trang: i32,
    #[serde(default)]
    pub cau_goc: String,
    #[serde(default)]
    pub giay_to: String,
    #[serde(default)]
    pub phong: String,
    #[serde(default = "mac_dinh_true")]
    pub bat_buoc: bool,
}

fn mac_dinh_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct DongAiNhap {
    pub id: i64,
    pub tep_id: i64,
    pub lan_goi_id: Option<i64>,
    pub loai: String,
    pub nhom: String,
    pub noi_dung: String,
    pub trang: i32,
    pub cau_goc: String,
    pub giay_to: String,
    pub phong: String,
    pub bat_buoc: bool,
    pub tim_thay_cau_goc: bool,
    pub trang_thai: String,
    pub da_sua_tay: bool,
    pub yeu_cau_ma: Option<String>,
    pub ten_nguoi_duyet: Option<String>,
    pub duyet_luc: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TomTatLanGoi {
    pub id: i64,
    pub tep_id: Option<i64>,
    pub ten_nguoi_goi: String,
    pub nha_cung_cap: String,
    pub mo_hinh: String,
    pub muc_dich: String,
    pub trang_thai: String,
    pub thoi_gian_ms: i32,
    pub token_vao: i32,
    pub token_ra: i32,
    pub tong_dong: i32,
    pub so_khop: i32,
    pub loi: String,
    pub tao_luc: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KetQuaTrich {
    pub lan_goi_id: i64,
    pub nha_cung_cap: String,
    pub mo_hinh: String,
    pub thoi_gian_ms: i32,
    pub token_vao: i32,
    pub token_ra: i32,
    pub tong_dong: usize,
    pub so_khop_cau_goc: usize,
    pub so_can_xem: usize,
    pub so_giu_nguyen: usize,
    pub con_luot_hom_nay: i64,
}

/// Chuẩn hóa NFC, khoảng trắng và chữ thường để tìm câu gốc ổn định trên tiếng Việt.
fn chuan_hoa(s: &str) -> String {
    s.nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Kiểm tra câu gốc có thật trong đúng trang đã trích dẫn không.
pub fn kiem_cau_goc(trang_chu: &[String], trang: i32, cau_goc: &str) -> bool {
    if trang < 1 {
        return false;
    }
    let Some(noi_dung) = trang_chu.get((trang - 1) as usize) else {
        return false;
    };
    let cau = chuan_hoa(cau_goc);
    if cau.chars().count() < 8 {
        return false;
    }
    chuan_hoa(noi_dung).contains(&cau)
}

/// Khóa ổn định theo trang + câu gốc/nội dung để chạy lại AI không tạo dòng trùng.
pub fn khoa_gop(trang: i32, cau_goc: &str, noi_dung: &str) -> String {
    let nguon = if cau_goc.trim().chars().count() >= 8 {
        cau_goc
    } else {
        noi_dung
    };
    let norm: String = chuan_hoa(nguon).chars().take(120).collect();
    format!("p{trang}:{norm}")
}

fn chuan_loai(loai: &str) -> &'static str {
    match loai.trim() {
        "bao_lanh" => "bao_lanh",
        "nhan_su" => "nhan_su",
        "han" => "han",
        _ => "khac",
    }
}

fn chuan_phong(phong: &str) -> String {
    let p = phong.trim();
    if PHONG.contains(&p) {
        p.to_string()
    } else {
        "Đấu thầu".to_string()
    }
}

/// Gỡ vỏ ```json ... ``` nếu mô hình vô tình bọc JSON trong khối markdown.
fn tach_json_sach(raw: &str) -> &str {
    let t = raw.trim();
    if let Some(rest) = t.strip_prefix("```") {
        let rest = rest
            .strip_prefix("json")
            .or_else(|| rest.strip_prefix("JSON"))
            .unwrap_or(rest);
        if let Some(inner) = rest.trim().strip_suffix("```") {
            return inner.trim();
        }
    }
    t
}

fn tao_yeu_cau_prompt(trang_chu: &[String]) -> String {
    let mut gop = String::new();
    for (i, chu) in trang_chu.iter().enumerate() {
        let p = i + 1;
        if chu.trim().is_empty() {
            continue;
        }
        let muc = format!("\n--- TRANG {p} ---\n{}\n", chu.trim());
        if gop.len() + muc.len() > SO_CHU_TOI_DA_PROMPT {
            break;
        }
        gop.push_str(&muc);
    }
    format!(
        "Bạn là trợ lý rà hồ sơ mời thầu số hóa, chỉnh lý tài liệu. \
Hãy trích xuất toàn bộ yêu cầu quan trọng trong văn bản dưới đây thành JSON array. \
Mỗi phần tử gồm: loai (bao_lanh | nhan_su | han | khac), nhom (tên nhóm ngắn), \
noi_dung (tóm tắt yêu cầu tiếng Việt ngắn gọn, rõ nghĩa), \
trang (số nguyên đúng số trang chứa yêu cầu), \
cau_goc (trích nguyên văn từ đúng trang đó, không sửa chữ, tối thiểu 12 ký tự), \
giay_to (tên giấy tờ cần nộp), \
phong (Đấu thầu | Kế toán | Kỹ thuật | Nhân sự | Kinh doanh | Hành chính), \
bat_buoc (true nếu bắt buộc, false nếu ưu tiên/khuyến khích). \
Không bịa yêu cầu không có trong văn bản. Chỉ trả về JSON array.\n{gop}"
    )
}

struct PhanHoiAi {
    mo_hinh: String,
    thoi_gian_ms: i32,
    token_vao: i32,
    token_ra: i32,
    dong: Vec<YeuCauTrich>,
}

async fn goi_gemini(
    trang_chu: &[String],
) -> Result<(String, i32, PhanHoiAi), (String, i32, String)> {
    let mo_hinh = ten_mo_hinh();
    let key = match std::env::var("GEMINI_API_KEY") {
        Ok(k) if !k.trim().is_empty() => k.trim().to_string(),
        _ => return Err((mo_hinh, 0, "Chưa đặt biến môi trường GEMINI_API_KEY".into())),
    };
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{mo_hinh}:generateContent"
    );
    let schema = json!({
        "type": "ARRAY",
        "items": {
            "type": "OBJECT",
            "properties": {
                "loai": { "type": "STRING", "enum": ["bao_lanh", "nhan_su", "han", "khac"] },
                "nhom": { "type": "STRING" },
                "noi_dung": { "type": "STRING" },
                "trang": { "type": "INTEGER" },
                "cau_goc": { "type": "STRING" },
                "giay_to": { "type": "STRING" },
                "phong": { "type": "STRING", "enum": ["Đấu thầu", "Kế toán", "Kỹ thuật", "Nhân sự", "Kinh doanh", "Hành chính"] },
                "bat_buoc": { "type": "BOOLEAN" }
            },
            "required": ["loai", "noi_dung", "trang", "cau_goc", "giay_to", "phong", "bat_buoc"]
        }
    });
    let body = json!({
        "contents": [{ "parts": [{ "text": tao_yeu_cau_prompt(trang_chu) }] }],
        "generationConfig": {
            "temperature": 0.1,
            "responseMimeType": "application/json",
            "responseSchema": schema
        }
    });
    let bat_dau = Instant::now();
    crate::thu_thap::nguon::bat_ma_hoa();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| {
            (
                mo_hinh.clone(),
                0,
                format!("Không tạo được kết nối HTTP: {e}"),
            )
        })?;
    let resp = client
        .post(&url)
        .header("x-goog-api-key", key)
        .header("content-type", "application/json")
        .body(serde_json::to_vec(&body).unwrap_or_default())
        .send()
        .await
        .map_err(|_| {
            let ms = bat_dau.elapsed().as_millis().min(i32::MAX as u128) as i32;
            (mo_hinh.clone(), ms, "Không kết nối được Gemini API".into())
        })?;
    let ms = bat_dau.elapsed().as_millis().min(i32::MAX as u128) as i32;
    let status = resp.status();
    let raw = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err((
            mo_hinh,
            ms,
            format!(
                "Gemini API trả mã lỗi {status}. Vui lòng kiểm tra khóa hoặc hạn mức và thử lại."
            ),
        ));
    }
    let v: serde_json::Value = serde_json::from_str(&raw).map_err(|_| {
        (
            mo_hinh.clone(),
            ms,
            "Phản hồi từ Gemini không phải JSON hợp lệ".into(),
        )
    })?;
    let token_vao = v["usageMetadata"]["promptTokenCount"]
        .as_i64()
        .unwrap_or(0)
        .clamp(0, i32::MAX as i64) as i32;
    let token_ra = v["usageMetadata"]["candidatesTokenCount"]
        .as_i64()
        .unwrap_or(0)
        .clamp(0, i32::MAX as i64) as i32;
    let text = v["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| {
            (
                mo_hinh.clone(),
                ms,
                "Gemini không trả nội dung yêu cầu".into(),
            )
        })?;
    let clean = tach_json_sach(text);
    let dong: Vec<YeuCauTrich> = serde_json::from_str(clean).map_err(|_| {
        (
            mo_hinh.clone(),
            ms,
            "JSON danh sách yêu cầu từ Gemini không đúng khung".into(),
        )
    })?;
    Ok((
        mo_hinh.clone(),
        ms,
        PhanHoiAi {
            mo_hinh,
            thoi_gian_ms: ms,
            token_vao,
            token_ra,
            dong,
        },
    ))
}

pub(crate) async fn da_goi_hom_nay(pool: &PgPool, nguoi_dung_id: i64) -> Result<i64, Loi> {
    let n: i64 = sqlx::query_scalar(
        "select count(*) from ai_lan_goi where nguoi_dung_id = $1 and tao_luc >= current_date",
    )
    .bind(nguoi_dung_id)
    .fetch_one(pool)
    .await?;
    Ok(n)
}

async fn luu_lan_goi_loi(
    pool: &PgPool,
    goi_id: i64,
    tep_id: i64,
    nd: &NguoiDung,
    nha_cung_cap: &str,
    mo_hinh: &str,
    ms: i32,
    loi: &str,
) {
    let _ = sqlx::query(
        "insert into ai_lan_goi (goi_id, tep_id, nguoi_dung_id, ten_nguoi_goi, nha_cung_cap, mo_hinh, trang_thai, thoi_gian_ms, loi) \
         values ($1, $2, $3, $4, $5, $6, 'loi', $7, $8)",
    )
    .bind(goi_id)
    .bind(tep_id)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .bind(nha_cung_cap)
    .bind(mo_hinh)
    .bind(ms)
    .bind(loi.chars().take(500).collect::<String>())
    .execute(pool)
    .await;
}

/// Trạng thái AI hiện tại (không bao giờ trả khóa API).
pub async fn trang_thai_ai() -> Json<serde_json::Value> {
    let che_do = CheDoAi::tu_env();
    let san_sang = match che_do {
        CheDoAi::Tat => false,
        CheDoAi::Gemini => std::env::var("GEMINI_API_KEY")
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false),
        CheDoAi::Vnpt => false,
    };
    let mo_hinh = match che_do {
        CheDoAi::Gemini => ten_mo_hinh(),
        CheDoAi::Vnpt => "chua-noi".into(),
        CheDoAi::Tat => String::new(),
    };
    Json(json!({
        "che_do": che_do.ma(),
        "mo_hinh": mo_hinh,
        "san_sang": san_sang,
        "gioi_han_ngay": gioi_han_ngay(),
    }))
}

/// Lập bảng nháp yêu cầu từ một tệp hồ sơ mời thầu đã đọc chữ (`tep_trang`), lưu lịch sử và bảng nháp.
pub async fn trich_yeu_cau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<Json<KetQuaTrich>, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let meta: Option<(i64, String, String)> = sqlx::query_as(
        "select g.id, g.ma, t.trang_thai from tep t join goi_thau g on g.id = t.goi_id where t.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((goi_id, ma_goi, tt_tep)) = meta else {
        return Err(Loi::KhongCo("Không tìm thấy tệp".into()));
    };
    kiem_xem(pool, &nd, &ma_goi).await?;
    if tt_tep != "da_doc" {
        return Err(Loi::XungDot(
            "Tệp chưa đọc xong chữ. Vui lòng đợi hoặc đọc lại.".into(),
        ));
    }
    let che_do = CheDoAi::tu_env();
    match che_do {
        CheDoAi::Tat => {
            return Err(Loi::XungDot(
                "Chưa bật AI (đặt BIDPROOF_AI=gemini hoặc vnpt)".into(),
            ));
        }
        CheDoAi::Vnpt => {
            return Err(Loi::XungDot(
                "Phần nối API VNPT AI chưa có thông tin tài khoản, sẽ hoàn thiện khi được cấp"
                    .into(),
            ));
        }
        CheDoAi::Gemini => {}
    }
    let da_goi = da_goi_hom_nay(pool, nd.id).await?;
    let han_muc = gioi_han_ngay();
    if da_goi >= han_muc {
        return Err(Loi::XungDot(format!(
            "Đã dùng hết giới hạn {han_muc} lượt gọi AI hôm nay"
        )));
    }
    let trang_chu: Vec<String> =
        sqlx::query_scalar("select chu from tep_trang where tep_id = $1 order by trang")
            .bind(id)
            .fetch_all(pool)
            .await?;
    if trang_chu.iter().all(|c| c.trim().is_empty()) {
        return Err(Loi::XungDot(
            "Tệp chưa có lớp chữ (có thể là bản quét hoàn toàn).".into(),
        ));
    }

    let ph = match goi_gemini(&trang_chu).await {
        Ok((_, _, ph)) => ph,
        Err((mo_hinh, ms, loi)) => {
            luu_lan_goi_loi(pool, goi_id, id, &nd, "gemini", &mo_hinh, ms, &loi).await;
            return Err(Loi::XungDot(loi));
        }
    };

    let mut tx = pool.begin().await?;
    let mut so_khop = 0usize;
    let mut chuan_hoa_ds = Vec::with_capacity(ph.dong.len());
    for y in ph.dong {
        let noi_dung: String = y.noi_dung.trim().chars().take(1000).collect();
        if noi_dung.is_empty() {
            continue;
        }
        let trang = y.trang.max(1);
        let cau_goc: String = y.cau_goc.trim().chars().take(1000).collect();
        let nhom: String = y.nhom.trim().chars().take(60).collect();
        let giay_to: String = y.giay_to.trim().chars().take(120).collect();
        let loai = chuan_loai(&y.loai);
        let phong = chuan_phong(&y.phong);
        let khop = kiem_cau_goc(&trang_chu, trang, &cau_goc);
        if khop {
            so_khop += 1;
        }
        let kg = khoa_gop(trang, &cau_goc, &noi_dung);
        chuan_hoa_ds.push((
            kg, loai, nhom, noi_dung, trang, cau_goc, giay_to, phong, y.bat_buoc, khop,
        ));
    }
    let tong_dong = chuan_hoa_ds.len();
    let lan_goi_id: i64 = sqlx::query_scalar(
        "insert into ai_lan_goi (goi_id, tep_id, nguoi_dung_id, ten_nguoi_goi, nha_cung_cap, mo_hinh, trang_thai, thoi_gian_ms, token_vao, token_ra, tong_dong, so_khop) \
         values ($1, $2, $3, $4, 'gemini', $5, 'thanh_cong', $6, $7, $8, $9, $10) returning id",
    )
    .bind(goi_id)
    .bind(id)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .bind(&ph.mo_hinh)
    .bind(ph.thoi_gian_ms)
    .bind(ph.token_vao)
    .bind(ph.token_ra)
    .bind(tong_dong as i32)
    .bind(so_khop as i32)
    .fetch_one(&mut *tx)
    .await?;

    let mut so_giu_nguyen = 0usize;
    for (kg, loai, nhom, noi_dung, trang, cau_goc, giay_to, phong, bat_buoc, khop) in chuan_hoa_ds {
        // Không ghi đè dòng người đã sửa tay hoặc đã nhận/đã bỏ.
        let affected = sqlx::query(
            "insert into yeu_cau_nhap (goi_id, tep_id, lan_goi_id, khoa_gop, loai, nhom, noi_dung, trang, cau_goc, giay_to, phong, bat_buoc, tim_thay_cau_goc) \
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
             on conflict (goi_id, khoa_gop) do update set \
               tep_id = excluded.tep_id, \
               lan_goi_id = excluded.lan_goi_id, \
               loai = excluded.loai, \
               nhom = excluded.nhom, \
               noi_dung = excluded.noi_dung, \
               trang = excluded.trang, \
               cau_goc = excluded.cau_goc, \
               giay_to = excluded.giay_to, \
               phong = excluded.phong, \
               bat_buoc = excluded.bat_buoc, \
               tim_thay_cau_goc = excluded.tim_thay_cau_goc, \
               sua_luc = now() \
             where not yeu_cau_nhap.da_sua_tay and yeu_cau_nhap.trang_thai = 'cho_duyet'",
        )
        .bind(goi_id)
        .bind(id)
        .bind(lan_goi_id)
        .bind(&kg)
        .bind(loai)
        .bind(&nhom)
        .bind(&noi_dung)
        .bind(trang)
        .bind(&cau_goc)
        .bind(&giay_to)
        .bind(&phong)
        .bind(bat_buoc)
        .bind(khop)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if affected == 0 {
            so_giu_nguyen += 1;
        }
    }
    let ghi = format!(
        "AI ({}) trích {tong_dong} dòng nháp ({so_khop} khớp câu gốc, giữ nguyên {so_giu_nguyen} dòng đã sửa/duyệt)",
        ph.mo_hinh
    );
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(goi_id),
            viec: "Lập bảng nháp bằng AI",
            tu: None,
            den: None,
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;

    let con_luot_hom_nay = (han_muc - (da_goi + 1)).max(0);
    Ok(Json(KetQuaTrich {
        lan_goi_id,
        nha_cung_cap: "gemini".into(),
        mo_hinh: ph.mo_hinh,
        thoi_gian_ms: ph.thoi_gian_ms,
        token_vao: ph.token_vao,
        token_ra: ph.token_ra,
        tong_dong,
        so_khop_cau_goc: so_khop,
        so_can_xem: tong_dong - so_khop,
        so_giu_nguyen,
        con_luot_hom_nay,
    }))
}

/// Xem toàn bộ bảng nháp yêu cầu AI và lịch sử gọi AI của gói (tài khoản khách xem được, không sửa được).
pub async fn ds_ai_nhap(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
) -> Result<Json<serde_json::Value>, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let goi_id: i64 = sqlx::query_scalar("select id from goi_thau where ma = $1")
        .bind(&ma)
        .fetch_one(pool)
        .await?;
    let nhap: Vec<DongAiNhap> = sqlx::query_as(
        "select id, tep_id, lan_goi_id, loai, nhom, noi_dung, trang, cau_goc, giay_to, phong, bat_buoc, \
         tim_thay_cau_goc, trang_thai, da_sua_tay, yeu_cau_ma, ten_nguoi_duyet, duyet_luc \
         from yeu_cau_nhap where goi_id = $1 order by trang, id",
    )
    .bind(goi_id)
    .fetch_all(pool)
    .await?;
    let lan_goi: Vec<TomTatLanGoi> = sqlx::query_as(
        "select id, tep_id, ten_nguoi_goi, nha_cung_cap, mo_hinh, muc_dich, trang_thai, \
         thoi_gian_ms, token_vao, token_ra, tong_dong, so_khop, loi, tao_luc \
         from ai_lan_goi where goi_id = $1 order by tao_luc desc limit 20",
    )
    .bind(goi_id)
    .fetch_all(pool)
    .await?;
    let da_goi = da_goi_hom_nay(pool, nd.id).await?;
    let han_muc = gioi_han_ngay();
    Ok(Json(json!({
        "nhap": nhap,
        "lan_goi": lan_goi,
        "con_luot_hom_nay": (han_muc - da_goi).max(0),
        "gioi_han_ngay": han_muc,
    })))
}

#[derive(Deserialize)]
pub struct SuaNhap {
    pub loai: String,
    #[serde(default)]
    pub nhom: String,
    pub noi_dung: String,
    pub trang: i32,
    #[serde(default)]
    pub cau_goc: String,
    #[serde(default)]
    pub giay_to: String,
    pub phong: String,
    #[serde(default = "mac_dinh_true")]
    pub bat_buoc: bool,
}

/// Người duyệt sửa một dòng nháp AI (đánh dấu `da_sua_tay = true` và kiểm lại câu gốc đúng trang).
pub async fn sua_ai_nhap(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Json(b): Json<SuaNhap>,
) -> Result<Json<serde_json::Value>, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let meta: Option<(i64, String, i64, String)> = sqlx::query_as(
        "select n.goi_id, g.ma, n.tep_id, n.trang_thai from yeu_cau_nhap n join goi_thau g on g.id = n.goi_id where n.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((goi_id, ma_goi, tep_id, tt)) = meta else {
        return Err(Loi::KhongCo("Không tìm thấy dòng nháp".into()));
    };
    kiem_xem(pool, &nd, &ma_goi).await?;
    if tt == "da_nhan" {
        return Err(Loi::XungDot(
            "Dòng này đã được nhận vào bảng yêu cầu".into(),
        ));
    }
    let loai = chuan_loai(&b.loai);
    let nhom = o_chu("Nhóm", &b.nhom, 60, false)?;
    let noi_dung = o_chu("Nội dung", &b.noi_dung, 1000, true)?;
    let giay_to = o_chu("Giấy tờ cần nộp", &b.giay_to, 120, false)?;
    let cau_goc = o_chu("Câu gốc", &b.cau_goc, 1000, false)?;
    if b.trang < 1 {
        return Err(Loi::SaiDuLieu("Số trang phải từ 1 trở lên".into()));
    }
    let phong = chuan_phong(&b.phong);
    let trang_chu: Vec<String> =
        sqlx::query_scalar("select chu from tep_trang where tep_id = $1 order by trang")
            .bind(tep_id)
            .fetch_all(pool)
            .await?;
    let khop = kiem_cau_goc(&trang_chu, b.trang, &cau_goc);
    let mut tx = pool.begin().await?;
    sqlx::query(
        "update yeu_cau_nhap set loai = $2, nhom = $3, noi_dung = $4, trang = $5, cau_goc = $6, \
         giay_to = $7, phong = $8, bat_buoc = $9, tim_thay_cau_goc = $10, da_sua_tay = true, sua_luc = now() \
         where id = $1",
    )
    .bind(id)
    .bind(loai)
    .bind(&nhom)
    .bind(&noi_dung)
    .bind(b.trang)
    .bind(&cau_goc)
    .bind(&giay_to)
    .bind(&phong)
    .bind(b.bat_buoc)
    .bind(khop)
    .execute(&mut *tx)
    .await?;
    let ghi = format!("Sửa dòng nháp #{id}: {noi_dung}");
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(goi_id),
            viec: "Sửa kết quả AI",
            tu: None,
            den: None,
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "tim_thay_cau_goc": khop })))
}

async fn chen_yeu_cau_tu_nhap(
    tx: &mut PgConnection,
    goi_id: i64,
    loai: &str,
    nhom: &str,
    noi_dung: &str,
    trang: i32,
    phong: &str,
    giay_to: &str,
) -> Result<String, Loi> {
    let gt = if giay_to.trim().is_empty() {
        noi_dung.chars().take(80).collect::<String>()
    } else {
        giay_to.trim().chars().take(80).collect::<String>()
    };
    let ma: String = sqlx::query_scalar(
        "insert into yeu_cau (goi_id, ma, thu_tu, loai, nhom, noi_dung, trang, phong, giay_to, truoc_dong_thau) \
         select $1, 'YC-' || lpad(n::text, greatest(2, length(n::text)), '0'), n, $2, $3, $4, $5, $6, $7, 7 \
         from (select coalesce(max(thu_tu), 0) + 1 as n from yeu_cau where goi_id = $1) t returning ma",
    )
    .bind(goi_id)
    .bind(loai)
    .bind(nhom)
    .bind(noi_dung)
    .bind(trang)
    .bind(phong)
    .bind(gt)
    .fetch_one(tx)
    .await?;
    Ok(ma)
}

/// Nhận một dòng nháp AI vào bảng yêu cầu thật của gói (chỉ khi gói đang ở bước `doc_yeu_cau`).
pub async fn nhan_ai_nhap(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let meta: Option<(String, String, String, String, i32, String, String, String)> =
        sqlx::query_as(
            "select g.ma, n.loai, n.nhom, n.noi_dung, n.trang, n.phong, n.giay_to, n.trang_thai \
         from yeu_cau_nhap n join goi_thau g on g.id = n.goi_id where n.id = $1",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let Some((ma_goi, loai, nhom, noi_dung, trang, phong, giay_to, tt)) = meta else {
        return Err(Loi::KhongCo("Không tìm thấy dòng nháp".into()));
    };
    kiem_xem(pool, &nd, &ma_goi).await?;
    if tt == "da_nhan" {
        return Err(Loi::XungDot("Dòng này đã được nhận trước đó".into()));
    }
    let mut tx = pool.begin().await?;
    let goi_id = khoa_goi(
        &mut tx,
        &ma_goi,
        &["doc_yeu_cau"],
        "Bảng yêu cầu đã chốt. Trưởng phòng mở lại thì mới thêm dòng được",
    )
    .await?;
    let yc_ma = chen_yeu_cau_tu_nhap(
        &mut tx, goi_id, &loai, &nhom, &noi_dung, trang, &phong, &giay_to,
    )
    .await?;
    sqlx::query(
        "update yeu_cau_nhap set trang_thai = 'da_nhan', yeu_cau_ma = $2, nguoi_duyet_id = $3, \
         ten_nguoi_duyet = $4, duyet_luc = now(), sua_luc = now() where id = $1",
    )
    .bind(id)
    .bind(&yc_ma)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .execute(&mut *tx)
    .await?;
    let ghi = format!("Nhận dòng nháp #{id} → {yc_ma}: {noi_dung}");
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(goi_id),
            viec: "Nhận kết quả AI",
            tu: None,
            den: Some(&yc_ma),
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(Json(json!({ "yeu_cau_ma": yc_ma })))
}

/// Bỏ qua một dòng nháp AI.
pub async fn bo_ai_nhap(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let meta: Option<(i64, String, String, String)> = sqlx::query_as(
        "select n.goi_id, g.ma, n.noi_dung, n.trang_thai from yeu_cau_nhap n join goi_thau g on g.id = n.goi_id where n.id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((goi_id, ma_goi, noi_dung, tt)) = meta else {
        return Err(Loi::KhongCo("Không tìm thấy dòng nháp".into()));
    };
    kiem_xem(pool, &nd, &ma_goi).await?;
    if tt == "da_nhan" {
        return Err(Loi::XungDot(
            "Dòng đã nhận không bỏ được từ màn nháp".into(),
        ));
    }
    let mut tx = pool.begin().await?;
    sqlx::query(
        "update yeu_cau_nhap set trang_thai = 'da_bo', nguoi_duyet_id = $2, ten_nguoi_duyet = $3, \
         duyet_luc = now(), sua_luc = now() where id = $1",
    )
    .bind(id)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .execute(&mut *tx)
    .await?;
    let ghi = format!("Bỏ dòng nháp #{id}: {noi_dung}");
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(goi_id),
            viec: "Bỏ kết quả AI",
            tu: None,
            den: None,
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct NhanNhanh {
    pub ids: Vec<i64>,
}

/// Nhận nhanh nhiều dòng nháp — chỉ áp dụng cho dòng đã khớp câu gốc (`tim_thay_cau_goc = true`).
pub async fn nhan_nhanh_ai_nhap(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<NhanNhanh>,
) -> Result<Json<serde_json::Value>, Loi> {
    nd.can("sua_yeu_cau")?;
    if b.ids.is_empty() {
        return Err(Loi::SaiDuLieu("Chưa chọn dòng nào".into()));
    }
    if b.ids.len() > 200 {
        return Err(Loi::SaiDuLieu("Mỗi lần nhận nhanh tối đa 200 dòng".into()));
    }
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let mut tx = pool.begin().await?;
    let goi_id = khoa_goi(
        &mut tx,
        &ma,
        &["doc_yeu_cau"],
        "Bảng yêu cầu đã chốt. Trưởng phòng mở lại thì mới thêm dòng được",
    )
    .await?;
    let rows: Vec<(
        i64,
        String,
        String,
        String,
        i32,
        String,
        String,
        bool,
        String,
    )> = sqlx::query_as(
        "select id, loai, nhom, noi_dung, trang, phong, giay_to, tim_thay_cau_goc, trang_thai \
         from yeu_cau_nhap where goi_id = $1 and id = any($2) order by trang, id",
    )
    .bind(goi_id)
    .bind(&b.ids)
    .fetch_all(&mut *tx)
    .await?;
    let mut da_nhan = Vec::<String>::new();
    let mut bo_qua_chua_khop = 0usize;
    for (id, loai, nhom, noi_dung, trang, phong, giay_to, khop, tt) in rows {
        if tt != "cho_duyet" {
            continue;
        }
        if !khop {
            bo_qua_chua_khop += 1;
            continue;
        }
        let yc_ma = chen_yeu_cau_tu_nhap(
            &mut tx, goi_id, &loai, &nhom, &noi_dung, trang, &phong, &giay_to,
        )
        .await?;
        sqlx::query(
            "update yeu_cau_nhap set trang_thai = 'da_nhan', yeu_cau_ma = $2, nguoi_duyet_id = $3, \
             ten_nguoi_duyet = $4, duyet_luc = now(), sua_luc = now() where id = $1",
        )
        .bind(id)
        .bind(&yc_ma)
        .bind(nd.id)
        .bind(&nd.ho_ten)
        .execute(&mut *tx)
        .await?;
        da_nhan.push(yc_ma);
    }
    if !da_nhan.is_empty() {
        let ghi = format!(
            "Nhận nhanh {} dòng (bỏ qua {} dòng chưa khớp câu gốc)",
            da_nhan.len(),
            bo_qua_chua_khop
        );
        ghi_nhat_ky(
            &mut *tx,
            &nd,
            GhiNhatKy {
                goi_id: Some(goi_id),
                viec: "Nhận nhanh kết quả AI",
                tu: None,
                den: None,
                ghi_chu: &ghi,
            },
        )
        .await?;
    }
    tx.commit().await?;
    if !da_nhan.is_empty() {
        st.kho.xoa_dem();
    }
    Ok(Json(json!({
        "da_nhan": da_nhan.len(),
        "yeu_cau_ma": da_nhan,
        "bo_qua_chua_khop": bo_qua_chua_khop,
    })))
}

#[cfg(test)]
mod kiem_thu {
    use super::*;

    #[test]
    fn kiem_cau_goc_dung_va_sai_trang() {
        let trang = vec![
            "Nhà thầu phải nộp bảo lãnh dự thầu trị giá 150.000.000 đồng.".into(),
            "Thời gian thực hiện gói thầu là 90 ngày kể từ ngày ký hợp đồng.".into(),
        ];
        assert!(kiem_cau_goc(
            &trang,
            1,
            "bảo lãnh dự thầu trị giá 150.000.000 đồng"
        ));
        assert!(!kiem_cau_goc(
            &trang,
            2,
            "bảo lãnh dự thầu trị giá 150.000.000 đồng"
        ));
        assert!(!kiem_cau_goc(&trang, 1, "ngắn"));
        assert!(!kiem_cau_goc(&trang, 0, "bảo lãnh dự thầu"));
    }

    #[test]
    fn kiem_cau_goc_chiu_duoc_khoang_trang_va_nfc() {
        let nfd: String = "Bảo lãnh   dự thầu\n150 triệu đồng".nfd().collect();
        let trang = vec![nfd];
        assert!(kiem_cau_goc(&trang, 1, "bảo lãnh dự thầu 150 triệu đồng"));
    }

    #[test]
    fn tach_json_markdown_fence() {
        let raw = "```json\n[{\"loai\":\"han\"}]\n```";
        assert_eq!(tach_json_sach(raw), "[{\"loai\":\"han\"}]");
        assert_eq!(tach_json_sach("[1,2]"), "[1,2]");
    }

    #[test]
    fn khoa_gop_on_dinh() {
        assert_eq!(
            khoa_gop(3, "  Bảo lãnh   dự thầu  ", "Tóm tắt khác"),
            khoa_gop(3, "bảo lãnh dự thầu", "Tóm tắt khác nữa")
        );
    }
}
