//! Quy trình một gói thầu, từ đọc hồ sơ mời thầu đến ghi kết quả, và những gì được làm ở mỗi bước.
//!
//! Bước nào ai được chuyển thì xem quyền trong Postgres. Bảng yêu cầu chỉ sửa được trước khi chốt;
//! thư bảo lãnh chỉ sửa được trước khi gửi rà soát, để hồ sơ đã soát không đổi mà không soát lại.
use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::mo_hinh::{KetLuan, SuaDoi, ThuBaoLanh, ap_dung_sua_doi};
use crate::nguoi_dung::{NguoiDung, PHONG, can_pool};
use crate::tinh_toan::tinh;
use crate::web::{AppState, Loi, kiem_xem, nap_goi, o_chu};

#[derive(Serialize)]
pub struct Buoc {
    pub ma: &'static str,
    pub ten: &'static str,
    pub mo_ta: &'static str,
}

/// Các bước chính theo thứ tự. Trúng, trượt, không dự là kết thúc nên để riêng.
pub const BUOC: [Buoc; 7] = [
    Buoc {
        ma: "doc_yeu_cau",
        ten: "Đọc hồ sơ mời thầu",
        mo_ta: "Lập bảng yêu cầu kèm số trang, giao phòng phụ trách rồi chốt.",
    },
    Buoc {
        ma: "cho_quyet_dinh",
        ten: "Quyết định dự thầu",
        mo_ta: "Giám đốc xem còn thiếu gì rồi chọn dự hay không dự.",
    },
    Buoc {
        ma: "chuan_bi",
        ten: "Chuẩn bị hồ sơ",
        mo_ta: "Các phòng gửi giấy tờ, kế toán làm giá và xin bảo lãnh.",
    },
    Buoc {
        ma: "ra_soat",
        ten: "Rà soát chéo",
        mo_ta: "Người không gửi hồ sơ kiểm lại toàn bộ.",
    },
    Buoc {
        ma: "cho_duyet",
        ten: "Giám đốc duyệt",
        mo_ta: "Giám đốc duyệt hoặc trả lại kèm lý do.",
    },
    Buoc {
        ma: "cho_nop",
        ten: "Ký số và nộp",
        mo_ta: "Nộp trên Hệ thống mạng đấu thầu quốc gia, rồi ghi nhận ở đây.",
    },
    Buoc {
        ma: "da_nop",
        ten: "Chờ kết quả",
        mo_ta: "Theo dõi yêu cầu làm rõ, đối chiếu tài liệu và kết quả.",
    },
];

pub fn ten_buoc(ma: &str) -> &'static str {
    if let Some(b) = BUOC.iter().find(|b| b.ma == ma) {
        return b.ten;
    }
    match ma {
        "trung_thau" => "Trúng thầu",
        "truot" => "Không trúng",
        "bo" => "Không dự thầu",
        _ => "",
    }
}

struct Chuyen {
    tu: &'static str,
    den: &'static str,
    ten: &'static str,
    quyen: &'static str,
    /// Câu hỏi cho ô ghi chú khi bắt buộc phải ghi.
    ghi_chu: Option<&'static str>,
    /// Còn yêu cầu chưa đạt thì phải ghi lý do vẫn chuyển.
    can_dat: bool,
}

const fn c(
    tu: &'static str,
    den: &'static str,
    ten: &'static str,
    quyen: &'static str,
    ghi_chu: Option<&'static str>,
    can_dat: bool,
) -> Chuyen {
    Chuyen {
        tu,
        den,
        ten,
        quyen,
        ghi_chu,
        can_dat,
    }
}

const SUA_DOI: Option<&str> = Some("Số văn bản sửa đổi và mục đã đổi");
const LY_DO: Option<&str> = Some("Lý do");
const TRA_LAI: Option<&str> = Some("Cần sửa gì");

const CHUYEN: [Chuyen; 19] = [
    c(
        "doc_yeu_cau",
        "cho_quyet_dinh",
        "Chốt bảng yêu cầu",
        "chot_yeu_cau",
        None,
        false,
    ),
    c(
        "cho_quyet_dinh",
        "chuan_bi",
        "Dự thầu",
        "quyet_dinh_du_thau",
        None,
        false,
    ),
    c(
        "cho_quyet_dinh",
        "doc_yeu_cau",
        "Trả lại bảng yêu cầu",
        "quyet_dinh_du_thau",
        TRA_LAI,
        false,
    ),
    c(
        "cho_quyet_dinh",
        "bo",
        "Không dự thầu",
        "quyet_dinh_du_thau",
        LY_DO,
        false,
    ),
    c(
        "chuan_bi",
        "ra_soat",
        "Gửi rà soát chéo",
        "gui_ra_soat",
        None,
        true,
    ),
    c(
        "chuan_bi",
        "doc_yeu_cau",
        "Mở lại bảng yêu cầu",
        "chot_yeu_cau",
        SUA_DOI,
        false,
    ),
    c(
        "chuan_bi",
        "bo",
        "Dừng dự thầu",
        "quyet_dinh_du_thau",
        LY_DO,
        false,
    ),
    c(
        "ra_soat",
        "cho_duyet",
        "Trình giám đốc",
        "ra_soat",
        None,
        true,
    ),
    c(
        "ra_soat",
        "chuan_bi",
        "Trả lại để sửa",
        "ra_soat",
        TRA_LAI,
        false,
    ),
    c(
        "ra_soat",
        "doc_yeu_cau",
        "Mở lại bảng yêu cầu",
        "chot_yeu_cau",
        SUA_DOI,
        false,
    ),
    c(
        "ra_soat",
        "bo",
        "Dừng dự thầu",
        "quyet_dinh_du_thau",
        LY_DO,
        false,
    ),
    c(
        "cho_duyet",
        "cho_nop",
        "Duyệt hồ sơ",
        "duyet_ho_so",
        None,
        true,
    ),
    c(
        "cho_duyet",
        "chuan_bi",
        "Trả lại để sửa",
        "duyet_ho_so",
        TRA_LAI,
        false,
    ),
    c(
        "cho_duyet",
        "doc_yeu_cau",
        "Mở lại bảng yêu cầu",
        "chot_yeu_cau",
        SUA_DOI,
        false,
    ),
    c(
        "cho_nop",
        "da_nop",
        "Ghi nhận đã nộp",
        "ghi_nhan_nop",
        Some("Giờ nộp và mã xác nhận trên Hệ thống"),
        false,
    ),
    c(
        "cho_nop",
        "doc_yeu_cau",
        "Mở lại bảng yêu cầu",
        "chot_yeu_cau",
        SUA_DOI,
        false,
    ),
    c(
        "cho_nop",
        "bo",
        "Dừng dự thầu",
        "quyet_dinh_du_thau",
        LY_DO,
        false,
    ),
    c(
        "da_nop",
        "trung_thau",
        "Trúng thầu",
        "ghi_nhan_nop",
        None,
        false,
    ),
    c(
        "da_nop",
        "truot",
        "Không trúng",
        "ghi_nhan_nop",
        Some("Lý do không trúng"),
        false,
    ),
];

/// Người gửi rà soát không được tự rà soát hồ sơ đó.
const NGUOI_KHAC: &str = "Người gửi hồ sơ không tự rà soát được, cần một người khác";

#[derive(Serialize)]
struct ChuyenHien {
    den: &'static str,
    ten: &'static str,
    ghi_chu: Option<&'static str>,
    duoc: bool,
    /// Vì sao chưa bấm được, hoặc ai làm bước này.
    vi_sao: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
struct DongNhatKy {
    id: i64,
    ten_nguoi: String,
    viec: String,
    tu_buoc: Option<String>,
    den_buoc: Option<String>,
    ghi_chu: String,
    luc: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct ThanhVien {
    id: i64,
    ho_ten: String,
    phong: String,
    vai_tro: String,
    ten_vai_tro: String,
    chu_du_an: bool,
}

#[derive(sqlx::FromRow)]
struct GoiPg {
    id: i64,
    buoc: String,
}

async fn goi_pg(pool: &PgPool, nd: &NguoiDung, ma: &str) -> Result<GoiPg, Loi> {
    kiem_xem(pool, nd, ma).await?;
    sqlx::query_as("select id, buoc from goi_thau where ma = $1")
        .bind(ma)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| Loi::KhongCo(format!("Không có gói thầu {ma}")))
}

/// Số yêu cầu và số chưa đạt, tính theo văn bản sửa đổi nếu gói đã có.
async fn dem_chua_dat(st: &AppState, nd: &NguoiDung, ma: &str) -> Result<(usize, usize), Loi> {
    let dl = nap_goi(st, nd, Some(ma)).await?;
    let t = tinh(&dl, &st.ck, dl.ho_so.sua_doi != SuaDoi::default());
    let chua = t
        .bang
        .iter()
        .filter(|d| d.kq.ket_luan != KetLuan::Dat)
        .count();
    Ok((t.bang.len(), chua))
}

/// Người chuyển gói vào bước rà soát gần nhất.
const NGUOI_GUI: &str = "select nguoi_dung_id from nhat_ky where goi_id = $1 and den_buoc = 'ra_soat' order by id desc limit 1";

pub struct GhiNhatKy<'a> {
    pub goi_id: Option<i64>,
    pub viec: &'a str,
    pub tu: Option<&'a str>,
    pub den: Option<&'a str>,
    pub ghi_chu: &'a str,
}

pub async fn ghi_nhat_ky<'e>(
    db: impl sqlx::PgExecutor<'e>,
    nd: &NguoiDung,
    n: GhiNhatKy<'_>,
) -> Result<(), Loi> {
    sqlx::query(
        "insert into nhat_ky (goi_id, nguoi_dung_id, ten_nguoi, viec, tu_buoc, den_buoc, ghi_chu) \
         values ($1, $2, $3, $4, $5, $6, left($7, 1000))",
    )
    .bind(n.goi_id)
    .bind(nd.id)
    .bind(&nd.ho_ten)
    .bind(n.viec)
    .bind(n.tu)
    .bind(n.den)
    .bind(n.ghi_chu)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn xem(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
) -> Result<impl IntoResponse, Loi> {
    let (tong, chua_dat) = dem_chua_dat(&st, &nd, &ma).await?;
    let ket_thuc = ["trung_thau", "truot", "bo"].map(|m| (m, ten_buoc(m)));
    let mut kq = serde_json::json!({
        "ma": ma, "buoc": "chuan_bi", "ten_buoc": ten_buoc("chuan_bi"), "cac_buoc": BUOC,
        "ket_thuc": ket_thuc.iter().map(|(m, t)| serde_json::json!({"ma": m, "ten": t})).collect::<Vec<_>>(),
        "tong_yeu_cau": tong, "chua_dat": chua_dat, "chuyen": [], "nhat_ky": [], "thanh_vien": [],
    });
    let Some(pool) = st.kho.pool() else {
        return Ok(Json(kq));
    };
    let g = goi_pg(pool, &nd, &ma).await?;
    let nd = nd.trong_goi(pool, &ma).await?;
    let ai: Vec<(String, String)> = sqlx::query_as(
        "select q.quyen, string_agg(v.ten, ', ' order by v.thu_tu) from vai_tro_quyen q \
         join vai_tro v on v.ma = q.vai_tro group by q.quyen",
    )
    .fetch_all(pool)
    .await?;
    let ai: HashMap<String, String> = ai.into_iter().collect();
    let nguoi_gui: Option<Option<i64>> = sqlx::query_scalar(NGUOI_GUI)
        .bind(g.id)
        .fetch_optional(pool)
        .await?;
    let chuyen: Vec<ChuyenHien> = CHUYEN
        .iter()
        .filter(|x| x.tu == g.buoc)
        .map(|x| {
            let vi_sao = if !nd.co(x.quyen) {
                Some(format!(
                    "Người làm: {}",
                    ai.get(x.quyen)
                        .map_or("chưa vai trò nào có quyền", String::as_str)
                ))
            } else if x.quyen == "ra_soat" && nguoi_gui.flatten() == Some(nd.id) {
                Some(NGUOI_KHAC.into())
            } else if x.tu == "doc_yeu_cau" && tong == 0 {
                Some("Bảng yêu cầu còn trống".into())
            } else {
                None
            };
            ChuyenHien {
                den: x.den,
                ten: x.ten,
                ghi_chu: x.ghi_chu.or((x.can_dat && chua_dat > 0)
                    .then_some("Vì sao vẫn chuyển khi còn yêu cầu chưa đạt")),
                duoc: vi_sao.is_none(),
                vi_sao,
            }
        })
        .collect();
    // Ghi chú có thể nhắc đến giá hoặc lý do nội bộ, nên chỉ người xem cả hồ sơ đọc được.
    let nhat_ky: Vec<DongNhatKy> = if nd.co("xem_ca_ho_so") {
        sqlx::query_as(
            "select id, ten_nguoi, viec, tu_buoc, den_buoc, ghi_chu, luc from nhat_ky where goi_id = $1 \
             order by id desc limit 100",
        )
        .bind(g.id)
        .fetch_all(pool)
        .await?
    } else {
        Vec::new()
    };
    let thanh_vien: Vec<ThanhVien> = sqlx::query_as(
        "select n.id, n.ho_ten, n.phong, n.vai_tro, v.ten as ten_vai_tro, t.chu_du_an from goi_thanh_vien t \
         join nguoi_dung n on n.id = t.nguoi_dung_id join vai_tro v on v.ma = n.vai_tro \
         where t.goi_id = $1 and not n.khoa order by v.thu_tu, n.ho_ten",
    )
    .bind(g.id)
    .fetch_all(pool)
    .await?;
    kq["buoc"] = g.buoc.as_str().into();
    kq["ten_buoc"] = ten_buoc(&g.buoc).into();
    kq["chuyen"] = serde_json::to_value(chuyen).map_err(anyhow::Error::from)?;
    kq["nhat_ky"] = serde_json::to_value(nhat_ky).map_err(anyhow::Error::from)?;
    kq["thanh_vien"] = serde_json::to_value(thanh_vien).map_err(anyhow::Error::from)?;
    Ok(Json(kq))
}

#[derive(Deserialize)]
pub struct ChuyenBuoc {
    /// Bước người dùng đang thấy. Người khác vừa chuyển rồi thì từ chối.
    tu: String,
    den: String,
    #[serde(default)]
    ghi_chu: String,
}

pub async fn chuyen_buoc(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<ChuyenBuoc>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let x = CHUYEN
        .iter()
        .find(|x| x.tu == b.tu && x.den == b.den)
        .ok_or_else(|| Loi::SaiDuLieu("Không chuyển thẳng giữa hai bước này được".into()))?;
    nd.can(x.quyen)?;
    let ghi_chu = o_chu("Ghi chú", &b.ghi_chu, 1000, false)?;
    // Số liệu đếm lại từ database, không dùng bộ đệm: giấy tờ có thể vừa đổi ở máy chủ khác.
    st.kho.xoa_dem();
    let (tong, chua_dat) = dem_chua_dat(&st, &nd, &ma).await?;
    if x.tu == "doc_yeu_cau" && tong == 0 {
        return Err(Loi::XungDot(
            "Bảng yêu cầu còn trống, chưa chốt được".into(),
        ));
    }
    if ghi_chu.is_empty() {
        if let Some(hoi) = x.ghi_chu {
            return Err(Loi::SaiDuLieu(format!("Cần ghi: {hoi}")));
        }
        if x.can_dat && chua_dat > 0 {
            return Err(Loi::SaiDuLieu(format!(
                "Còn {chua_dat}/{tong} yêu cầu chưa đạt, cần ghi vì sao vẫn chuyển"
            )));
        }
    }
    let mut tx = pool.begin().await?;
    let g: GoiPg = sqlx::query_as("select id, buoc from goi_thau where ma = $1 for update")
        .bind(&ma)
        .fetch_one(&mut *tx)
        .await?;
    if g.buoc != x.tu {
        return Err(Loi::XungDot(format!(
            "Gói đã ở bước {}, tải lại trang để xem",
            ten_buoc(&g.buoc)
        )));
    }
    if x.quyen == "ra_soat" {
        let gui: Option<Option<i64>> = sqlx::query_scalar(NGUOI_GUI)
            .bind(g.id)
            .fetch_optional(&mut *tx)
            .await?;
        if gui.flatten() == Some(nd.id) {
            return Err(Loi::KhongCoQuyen(NGUOI_KHAC.into()));
        }
    }
    sqlx::query("update goi_thau set buoc = $2 where id = $1")
        .bind(g.id)
        .bind(x.den)
        .execute(&mut *tx)
        .await?;
    let ghi_chu = if x.can_dat && chua_dat > 0 {
        format!("Còn {chua_dat}/{tong} yêu cầu chưa đạt. {ghi_chu}")
    } else {
        ghi_chu
    };
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(g.id),
            viec: x.ten,
            tu: Some(x.tu),
            den: Some(x.den),
            ghi_chu: &ghi_chu,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Tạo gói ----------

/// Chặn năm vô lý: năm ngoài khoảng này đọc lại từ Postgres có thể lỗi cả trang.
pub fn doc_ngay(ten: &str, s: &str) -> Result<NaiveDate, Loi> {
    let d = NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
        .map_err(|_| Loi::SaiDuLieu(format!("{ten} phải dạng YYYY-MM-DD")))?;
    if (1990..=2100).contains(&d.year()) {
        Ok(d)
    } else {
        Err(Loi::SaiDuLieu(format!(
            "{ten} phải trong khoảng năm 1990 đến 2100"
        )))
    }
}

pub fn trong(ten: &str, v: i64, tu: i64, den: i64) -> Result<i64, Loi> {
    if (tu..=den).contains(&v) {
        Ok(v)
    } else {
        Err(Loi::SaiDuLieu(format!("{ten} phải từ {tu} đến {den}")))
    }
}

/// Lĩnh vực của gói thầu, cùng bộ tên với tin thầu toàn quốc để lọc như nhau.
pub const LINH_VUC: [&str; 11] = [
    "Số hóa và lưu trữ",
    "Công nghệ thông tin",
    "Giao thông",
    "Giáo dục",
    "Y tế",
    "Điện và năng lượng",
    "Thủy lợi và môi trường",
    "Hạ tầng đô thị",
    "Xây dựng khác",
    "Hàng hóa khác",
    "Tư vấn và dịch vụ",
];

pub const TIEN_TOI_DA: i64 = 1_000_000_000_000_000;

#[derive(Deserialize)]
pub struct GoiMoi {
    ma: String,
    ten: String,
    ben_moi_thau: String,
    linh_vuc: String,
    ngay_dong_thau: String,
    bao_lanh_so_ngay: i64,
    bao_lanh_so_tien: i64,
    #[serde(default)]
    gia_goi: i64,
    #[serde(default)]
    nhan_su_can: IndexMap<String, i64>,
}

pub async fn tao_goi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Json(b): Json<GoiMoi>,
) -> Result<impl IntoResponse, Loi> {
    nd.can("tao_goi")?;
    let pool = can_pool(&st)?;
    let ma = o_chu("Mã gói", &b.ma, 60, true)?;
    if ma.contains(['/', '\\', '?', '#', '%'])
        || ma.chars().any(char::is_control)
        || ma.starts_with('.')
    {
        return Err(Loi::SaiDuLieu(
            "Mã gói không được có các ký tự / \\ ? # %".into(),
        ));
    }
    let ten = o_chu("Tên gói", &b.ten, 300, true)?;
    let ben = o_chu("Bên mời thầu", &b.ben_moi_thau, 200, true)?;
    let linh_vuc = b.linh_vuc.trim();
    if !LINH_VUC.contains(&linh_vuc) {
        return Err(Loi::SaiDuLieu(format!(
            "Lĩnh vực phải là một trong: {}",
            LINH_VUC.join(", ")
        )));
    }
    let dong = doc_ngay("Ngày đóng thầu", &b.ngay_dong_thau)?;
    let so_ngay = trong("Số ngày bảo lãnh", b.bao_lanh_so_ngay, 1, 730)?;
    let so_tien = trong("Số tiền bảo lãnh", b.bao_lanh_so_tien, 0, TIEN_TOI_DA)?;
    let gia_goi = trong("Giá gói", b.gia_goi, 0, TIEN_TOI_DA)?;
    if b.nhan_su_can.len() > 30 {
        return Err(Loi::SaiDuLieu("Tối đa 30 vai trò nhân sự".into()));
    }
    for (vai, n) in &b.nhan_su_can {
        o_chu("Vai trò nhân sự", vai, 100, true)?;
        trong("Số người", *n, 1, 1000)?;
    }
    // Phần tìm hiểu để trống: chưa có số thì trang ghi là chưa có, không đoán.
    let nghien_cuu = serde_json::json!({
        "quy_mo": {"gia_goi": gia_goi, "so_trang": 0, "so_ngay": 0},
        "ben_moi_thau": {"ten": ben, "loai": "", "dia_ban": "", "nguoi_lien_he": "", "nguon_von": ""},
        "goi_tuong_tu": [], "bao_gia": [], "du_tru": [], "du_phong_phan_tram": 5,
    });
    let mut tx = pool.begin().await?;
    let id: Option<i64> = sqlx::query_scalar(
        "insert into goi_thau (ma, ten, ben_moi_thau, linh_vuc, ngay_dong_thau, bao_lanh_so_ngay, bao_lanh_so_tien, \
         nhan_su_can, nghien_cuu, nguoi_tao_id) values ($1, $2, $3, $4, $5, $6, $7, $8::json, $9::jsonb, $10) \
         on conflict (ma) do nothing returning id",
    )
    .bind(&ma)
    .bind(&ten)
    .bind(&ben)
    .bind(linh_vuc)
    .bind(dong)
    .bind(i32::try_from(so_ngay).map_err(anyhow::Error::from)?)
    .bind(so_tien)
    .bind(serde_json::to_string(&b.nhan_su_can).map_err(anyhow::Error::from)?)
    .bind(nghien_cuu.to_string())
    .bind(nd.id)
    .fetch_optional(&mut *tx)
    .await?;
    let id = id.ok_or_else(|| Loi::XungDot("Mã gói này đã có".into()))?;
    sqlx::query("insert into goi_thanh_vien (goi_id, nguoi_dung_id) values ($1, $2)")
        .bind(id)
        .bind(nd.id)
        .execute(&mut *tx)
        .await?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(id),
            viec: "Tạo gói thầu",
            tu: None,
            den: Some("doc_yeu_cau"),
            ghi_chu: "",
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "ma": ma }))))
}

// ---------- Yêu cầu, giao việc, thành viên ----------

pub async fn khoa_goi(
    tx: &mut sqlx::PgConnection,
    ma: &str,
    buoc_duoc: &[&str],
    loi: &str,
) -> Result<i64, Loi> {
    let g: GoiPg = sqlx::query_as("select id, buoc from goi_thau where ma = $1 for update")
        .bind(ma)
        .fetch_one(tx)
        .await?;
    if buoc_duoc.contains(&g.buoc.as_str()) {
        Ok(g.id)
    } else {
        Err(Loi::XungDot(loi.into()))
    }
}

const DA_CHOT: &str = "Bảng yêu cầu đã chốt. Trưởng phòng mở lại thì mới sửa được";
const DANG_LAM: [&str; 6] = [
    "doc_yeu_cau",
    "cho_quyet_dinh",
    "chuan_bi",
    "ra_soat",
    "cho_duyet",
    "cho_nop",
];
const DA_XONG: &str = "Gói đã nộp hoặc đã kết thúc nên không sửa được nữa";

/// Việc chỉ đổi trạng thái được khi gói chưa nộp.
pub async fn kiem_con_lam(pool: &PgPool, nd: &NguoiDung, ma: &str) -> Result<i64, Loi> {
    let g = goi_pg(pool, nd, ma).await?;
    if DANG_LAM.contains(&g.buoc.as_str()) {
        Ok(g.id)
    } else {
        Err(Loi::XungDot(DA_XONG.into()))
    }
}

#[derive(Deserialize)]
pub struct YeuCauMoi {
    loai: String,
    #[serde(default)]
    nhom: String,
    noi_dung: String,
    trang: i64,
    phong: String,
    #[serde(default)]
    giay_to: String,
    truoc_dong_thau: i64,
}

pub async fn them_yeu_cau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<YeuCauMoi>,
) -> Result<impl IntoResponse, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    if !["bao_lanh", "nhan_su", "han", "khac"].contains(&b.loai.as_str()) {
        return Err(Loi::SaiDuLieu("Không có loại yêu cầu này".into()));
    }
    if !PHONG.contains(&b.phong.as_str()) {
        return Err(Loi::SaiDuLieu("Không có phòng này".into()));
    }
    let nhom = o_chu("Nhóm", &b.nhom, 60, false)?;
    let noi_dung = o_chu("Nội dung", &b.noi_dung, 1000, true)?;
    let giay_to = o_chu("Giấy tờ cần có", &b.giay_to, 80, true)?;
    let trang = trong("Số trang", b.trang, 1, 100_000)?;
    let truoc = trong("Số ngày trước đóng thầu", b.truoc_dong_thau, 0, 180)?;
    let mut tx = pool.begin().await?;
    let id = khoa_goi(&mut tx, &ma, &["doc_yeu_cau"], DA_CHOT).await?;
    let yc: String = sqlx::query_scalar(
        "insert into yeu_cau (goi_id, ma, thu_tu, loai, nhom, noi_dung, trang, phong, giay_to, truoc_dong_thau) \
         select $1, 'YC-' || lpad(n::text, greatest(2, length(n::text)), '0'), n, $2, $3, $4, $5, $6, $7, $8 \
         from (select coalesce(max(thu_tu), 0) + 1 as n from yeu_cau where goi_id = $1) t returning ma",
    )
    .bind(id)
    .bind(&b.loai)
    .bind(&nhom)
    .bind(&noi_dung)
    .bind(trang as i32)
    .bind(&b.phong)
    .bind(&giay_to)
    .bind(truoc as i32)
    .fetch_one(&mut *tx)
    .await?;
    let ghi = format!("{yc}: {noi_dung}");
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(id),
            viec: "Thêm yêu cầu",
            tu: None,
            den: None,
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "ma": yc }))))
}

pub async fn xoa_yeu_cau(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, yc)): Path<(String, String)>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let mut tx = pool.begin().await?;
    let id = khoa_goi(&mut tx, &ma, &["doc_yeu_cau"], DA_CHOT).await?;
    let co_tep: bool = sqlx::query_scalar(
        "select exists(select 1 from tep where goi_id = $1 and yeu_cau_ma = $2)",
    )
    .bind(id)
    .bind(&yc)
    .fetch_one(&mut *tx)
    .await?;
    if co_tep {
        return Err(Loi::XungDot(
            "Yêu cầu này đã có giấy tờ nộp nên không xóa được".into(),
        ));
    }
    let noi_dung: Option<String> =
        sqlx::query_scalar("delete from yeu_cau where goi_id = $1 and ma = $2 returning noi_dung")
            .bind(id)
            .bind(&yc)
            .fetch_optional(&mut *tx)
            .await?;
    let noi_dung = noi_dung.ok_or_else(|| Loi::KhongCo(format!("Không có yêu cầu {yc}")))?;
    // Mã có thể được dùng lại nên trạng thái cũ phải đi theo.
    sqlx::query("delete from trang_thai where goi_id = $1 and khoa = $2")
        .bind(id)
        .bind(&yc)
        .execute(&mut *tx)
        .await?;
    let ghi = format!("{yc}: {noi_dung}");
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(id),
            viec: "Xóa yêu cầu",
            tu: None,
            den: None,
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ChonNguoi {
    nguoi_dung_id: i64,
}

/// Thêm một người vào gói. Trả về tên; quản trị tài khoản không xem hồ sơ và khách chỉ xem gói mẫu
/// nên không thêm được.
async fn them_vao_goi(tx: &mut sqlx::PgConnection, goi: i64, id: i64) -> Result<String, Loi> {
    let ten: Option<String> = sqlx::query_scalar(
        "select n.ho_ten from nguoi_dung n join vai_tro v on v.ma = n.vai_tro \
         where n.id = $1 and not n.khoa and n.vai_tro <> 'quan_tri' and not v.chi_xem",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let ten = ten.ok_or_else(|| Loi::KhongCo("Không thêm được người này vào gói".into()))?;
    sqlx::query(
        "insert into goi_thanh_vien (goi_id, nguoi_dung_id) values ($1, $2) on conflict do nothing",
    )
    .bind(goi)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    Ok(ten)
}

#[derive(Deserialize)]
pub struct GiaoViec {
    nguoi_dung_id: i64,
    /// Để trống thì giữ hạn đang có.
    #[serde(default)]
    han_nop: Option<String>,
}

pub async fn giao_viec(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, yc)): Path<(String, String)>,
    Json(b): Json<GiaoViec>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let nd = nd.trong_goi(pool, &ma).await?;
    nd.can("phan_cong")?;
    let han = b
        .han_nop
        .filter(|s| !s.trim().is_empty())
        .map(|s| doc_ngay("Hạn nộp", &s))
        .transpose()?;
    if let Some(h) = han {
        let g = nap_goi(&st, &nd, Some(&ma)).await?;
        let dong = ap_dung_sua_doi(&g.ho_so.goi, &g.ho_so.sua_doi).ngay_dong_thau;
        if h > dong {
            return Err(Loi::SaiDuLieu("Hạn nộp phải trước ngày đóng thầu".into()));
        }
    }
    let mut tx = pool.begin().await?;
    let id = khoa_goi(&mut tx, &ma, &DANG_LAM, DA_XONG).await?;
    let ten = them_vao_goi(&mut tx, id, b.nguoi_dung_id).await?;
    let n = sqlx::query(
        "update yeu_cau set nguoi_dung_id = $3, nguoi = $4, han_nop = coalesce($5, han_nop) where goi_id = $1 and ma = $2",
    )
    .bind(id)
    .bind(&yc)
    .bind(b.nguoi_dung_id)
    .bind(&ten)
    .bind(han)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(Loi::KhongCo(format!("Không có yêu cầu {yc}")));
    }
    let ghi = format!("{yc} cho {ten}");
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(id),
            viec: "Giao việc",
            tu: None,
            den: None,
            ghi_chu: &ghi,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

pub async fn them_thanh_vien(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<ChonNguoi>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let g = goi_pg(pool, &nd, &ma).await?;
    let nd = nd.trong_goi(pool, &ma).await?;
    nd.can("phan_cong")?;
    let mut tx = pool.begin().await?;
    let ten = them_vao_goi(&mut tx, g.id, b.nguoi_dung_id).await?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(g.id),
            viec: "Thêm người vào gói",
            tu: None,
            den: None,
            ghi_chu: &ten,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn bo_thanh_vien(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, id)): Path<(String, i64)>,
) -> Result<StatusCode, Loi> {
    let pool = can_pool(&st)?;
    let g = goi_pg(pool, &nd, &ma).await?;
    let nd = nd.trong_goi(pool, &ma).await?;
    nd.can("phan_cong")?;
    let mut tx = pool.begin().await?;
    let ten: Option<String> = sqlx::query_scalar(
        "delete from goi_thanh_vien t using nguoi_dung n where t.goi_id = $1 and t.nguoi_dung_id = $2 \
         and n.id = t.nguoi_dung_id returning n.ho_ten",
    )
    .bind(g.id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let ten = ten.ok_or_else(|| Loi::KhongCo("Người này không ở trong gói".into()))?;
    // Việc của người bị bỏ trở về chưa giao, không để treo ở người không còn xem được gói.
    sqlx::query("update yeu_cau set nguoi_dung_id = null, nguoi = '' where goi_id = $1 and nguoi_dung_id = $2")
        .bind(g.id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(g.id),
            viec: "Bỏ người khỏi gói",
            tu: None,
            den: None,
            ghi_chu: &ten,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct ChuDuAn {
    co: bool,
}

/// Chọn hoặc bỏ chủ dự án của gói. Chỉ trưởng phòng làm được; chủ dự án không tự thêm chủ dự án khác.
pub async fn dat_chu_du_an(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path((ma, id)): Path<(String, i64)>,
    Json(b): Json<ChuDuAn>,
) -> Result<StatusCode, Loi> {
    nd.can("phan_cong")?;
    let pool = can_pool(&st)?;
    let g = goi_pg(pool, &nd, &ma).await?;
    let mut tx = pool.begin().await?;
    let ten: Option<String> = sqlx::query_scalar(
        "update goi_thanh_vien t set chu_du_an = $3 from nguoi_dung n where t.goi_id = $1 and t.nguoi_dung_id = $2 \
         and n.id = t.nguoi_dung_id returning n.ho_ten",
    )
    .bind(g.id)
    .bind(id)
    .bind(b.co)
    .fetch_optional(&mut *tx)
    .await?;
    let ten = ten.ok_or_else(|| Loi::KhongCo("Người này không ở trong gói".into()))?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(g.id),
            viec: if b.co {
                "Chọn chủ dự án"
            } else {
                "Bỏ chủ dự án"
            },
            tu: None,
            den: None,
            ghi_chu: &ten,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Thư bảo lãnh và giấy tờ ----------

#[derive(Deserialize)]
pub struct BaoLanhMoi {
    #[serde(default)]
    ben_thu_huong: String,
    #[serde(default)]
    so_tien: Option<i64>,
    #[serde(default)]
    ngay_hieu_luc: Option<String>,
    #[serde(default)]
    ngay_het_han: Option<String>,
    #[serde(default)]
    so_tien_chu: String,
    #[serde(default)]
    ngay_ky: Option<String>,
    #[serde(default)]
    ngay_phat_hanh: Option<String>,
    #[serde(default)]
    du_cam_ket: Option<bool>,
    #[serde(default)]
    nguoi_ky_co_uy_quyen: Option<bool>,
    #[serde(default)]
    nop_gap_ba: Option<bool>,
}

impl BaoLanhMoi {
    pub fn doc(self) -> Result<ThuBaoLanh, Loi> {
        let ngay = |ten: &str, s: Option<String>| {
            s.filter(|s| !s.trim().is_empty())
                .map(|s| doc_ngay(ten, &s))
                .transpose()
        };
        Ok(ThuBaoLanh {
            ben_thu_huong: Some(o_chu("Bên thụ hưởng", &self.ben_thu_huong, 200, false)?)
                .filter(|s| !s.is_empty()),
            so_tien: self
                .so_tien
                .map(|t| trong("Số tiền", t, 0, TIEN_TOI_DA))
                .transpose()?,
            ngay_hieu_luc: ngay("Ngày hiệu lực", self.ngay_hieu_luc)?,
            ngay_het_han: ngay("Ngày hết hạn", self.ngay_het_han)?,
            so_tien_chu: Some(o_chu("Số tiền bằng chữ", &self.so_tien_chu, 300, false)?)
                .filter(|s| !s.is_empty()),
            ngay_ky: ngay("Ngày ký", self.ngay_ky)?,
            ngay_phat_hanh: ngay("Ngày phát hành hồ sơ mời thầu", self.ngay_phat_hanh)?,
            du_cam_ket: self.du_cam_ket,
            nguoi_ky_co_uy_quyen: self.nguoi_ky_co_uy_quyen,
            nop_gap_ba: self.nop_gap_ba,
        })
    }
}

pub async fn sua_bao_lanh(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<BaoLanhMoi>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_bao_lanh")?;
    let pool = can_pool(&st)?;
    kiem_xem(pool, &nd, &ma).await?;
    let thu = b.doc()?;
    let mut tx = pool.begin().await?;
    let id = khoa_goi(
        &mut tx,
        &ma,
        &["doc_yeu_cau", "cho_quyet_dinh", "chuan_bi"],
        "Hồ sơ đã gửi rà soát. Muốn sửa thư bảo lãnh thì trả lại bước chuẩn bị trước",
    )
    .await?;
    sqlx::query("update goi_thau set bao_lanh = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&thu).map_err(anyhow::Error::from)?)
        .execute(&mut *tx)
        .await?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(id),
            viec: "Nhập thư bảo lãnh",
            tu: None,
            den: None,
            ghi_chu: "",
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

pub async fn xac_nhan_giay_to(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<StatusCode, Loi> {
    nd.can("xac_nhan_giay_to")?;
    let pool = can_pool(&st)?;
    let mut tx = pool.begin().await?;
    let ten: Option<String> = sqlx::query_scalar(
        "update giay_to set da_xem = true, ghi_chu = case when ghi_chu = 'Nhập tay, chưa xác nhận' then '' else ghi_chu end \
         where id = $1 returning ten",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let ten = ten.ok_or_else(|| Loi::KhongCo("Không có giấy tờ này".into()))?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: None,
            viec: "Xác nhận giấy tờ",
            tu: None,
            den: None,
            ghi_chu: &ten,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Sửa thông tin & văn bản sửa đổi của gói ----------

#[derive(Deserialize)]
pub struct ThongTinGoiMoi {
    pub ten: String,
    pub ben_moi_thau: String,
    pub linh_vuc: String,
}

/// Sửa tên gói, bên mời thầu, lĩnh vực (chỉ người có quyền chốt yêu cầu, ghi nhật ký trước/sau).
pub async fn sua_thong_tin(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<ThongTinGoiMoi>,
) -> Result<StatusCode, Loi> {
    nd.can("chot_yeu_cau")?;
    let pool = can_pool(&st)?;
    let g = goi_pg(pool, &nd, &ma).await?;
    let ten = o_chu("Tên gói", &b.ten, 300, true)?;
    let ben = o_chu("Bên mời thầu", &b.ben_moi_thau, 200, true)?;
    let linh_vuc = b.linh_vuc.trim();
    if !LINH_VUC.contains(&linh_vuc) {
        return Err(Loi::SaiDuLieu(format!(
            "Lĩnh vực phải là một trong: {}",
            LINH_VUC.join(", ")
        )));
    }
    let cu: (String, String, String) =
        sqlx::query_as("select ten, ben_moi_thau, linh_vuc from goi_thau where id = $1")
            .bind(g.id)
            .fetch_one(pool)
            .await?;
    let mut tx = pool.begin().await?;
    sqlx::query("update goi_thau set ten = $2, ben_moi_thau = $3, linh_vuc = $4 where id = $1")
        .bind(g.id)
        .bind(&ten)
        .bind(&ben)
        .bind(linh_vuc)
        .execute(&mut *tx)
        .await?;
    let tu = serde_json::json!({ "ten": cu.0, "ben_moi_thau": cu.1, "linh_vuc": cu.2 }).to_string();
    let den =
        serde_json::json!({ "ten": ten, "ben_moi_thau": ben, "linh_vuc": linh_vuc }).to_string();
    let mut doi = Vec::new();
    if cu.0 != ten {
        doi.push(format!("tên gói: \"{}\" → \"{}\"", cu.0, ten));
    }
    if cu.1 != ben {
        doi.push(format!("bên mời thầu: \"{}\" → \"{}\"", cu.1, ben));
    }
    if cu.2 != linh_vuc {
        doi.push(format!("lĩnh vực: \"{}\" → \"{}\"", cu.2, linh_vuc));
    }
    let ghi_chu = if doi.is_empty() {
        "Không có trường thay đổi".to_string()
    } else {
        doi.join("; ")
    };
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(g.id),
            viec: "Sửa thông tin gói thầu",
            tu: Some(&tu),
            den: Some(&den),
            ghi_chu: &ghi_chu,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct SuaDoiMoi {
    #[serde(default)]
    pub ngay_dong_thau: Option<String>,
    #[serde(default)]
    pub bao_lanh_so_ngay: Option<i64>,
    #[serde(default)]
    pub bao_lanh_so_tien: Option<i64>,
    #[serde(default)]
    pub nhan_su_can: Option<IndexMap<String, i64>>,
    #[serde(default)]
    pub so_van_ban: Option<String>,
}

/// Ghi văn bản sửa đổi vào gói thầu (chỉ trưởng phòng có quyền `chot_yeu_cau`; nhân viên thường và khách bị chặn).
pub async fn luu_sua_doi(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(ma): Path<String>,
    Json(b): Json<SuaDoiMoi>,
) -> Result<StatusCode, Loi> {
    nd.can("chot_yeu_cau")?;
    let pool = can_pool(&st)?;
    let g = goi_pg(pool, &nd, &ma).await?;
    let ngay_moi = match b.ngay_dong_thau.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(s) => Some(doc_ngay("Ngày đóng thầu", s)?),
    };
    let so_ngay = match b.bao_lanh_so_ngay {
        None => None,
        Some(v) => Some(trong("Số ngày bảo lãnh", v, 1, 3650)?),
    };
    let so_tien = match b.bao_lanh_so_tien {
        None => None,
        Some(v) => Some(trong("Số tiền bảo lãnh", v, 1, TIEN_TOI_DA)?),
    };
    let nhan_su_can = match b.nhan_su_can {
        None => None,
        Some(m) if m.is_empty() => None,
        Some(m) => {
            if m.len() > 30 {
                return Err(Loi::SaiDuLieu("Tối đa 30 vai trò nhân sự".into()));
            }
            let mut out = IndexMap::new();
            for (vai, n) in m {
                let vai = o_chu("Tên vai trò", &vai, 60, true)?;
                let n = trong("Số người cần", n, 0, 500)?;
                out.insert(vai, n);
            }
            Some(out)
        }
    };
    let so_van_ban = b
        .so_van_ban
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| o_chu("Số văn bản sửa đổi", s, 120, true))
        .transpose()?;
    let moi = SuaDoi {
        ngay_dong_thau: ngay_moi,
        bao_lanh_so_ngay: so_ngay,
        bao_lanh_so_tien: so_tien,
        nhan_su_can,
    };
    let cu_json: String = sqlx::query_scalar("select sua_doi::text from goi_thau where id = $1")
        .bind(g.id)
        .fetch_one(pool)
        .await?;
    let cu: SuaDoi = serde_json::from_str(&cu_json).unwrap_or_default();
    let moi_json = serde_json::to_string(&moi).map_err(anyhow::Error::from)?;
    let tu_str = serde_json::to_string(&cu).map_err(anyhow::Error::from)?;
    let mut tx = pool.begin().await?;
    sqlx::query("update goi_thau set sua_doi = $2::json where id = $1")
        .bind(g.id)
        .bind(&moi_json)
        .execute(&mut *tx)
        .await?;
    let mut mo_ta = Vec::new();
    if let Some(vb) = &so_van_ban {
        mo_ta.push(format!("Số văn bản: {vb}"));
    }
    if cu.ngay_dong_thau != moi.ngay_dong_thau {
        mo_ta.push(format!(
            "ngày đóng thầu: {} → {}",
            cu.ngay_dong_thau
                .map(|d| d.to_string())
                .unwrap_or_else(|| "bản gốc".into()),
            moi.ngay_dong_thau
                .map(|d| d.to_string())
                .unwrap_or_else(|| "bản gốc".into())
        ));
    }
    if cu.bao_lanh_so_ngay != moi.bao_lanh_so_ngay {
        mo_ta.push(format!(
            "số ngày bảo lãnh: {} → {}",
            cu.bao_lanh_so_ngay
                .map(|n| n.to_string())
                .unwrap_or_else(|| "bản gốc".into()),
            moi.bao_lanh_so_ngay
                .map(|n| n.to_string())
                .unwrap_or_else(|| "bản gốc".into())
        ));
    }
    if cu.bao_lanh_so_tien != moi.bao_lanh_so_tien {
        mo_ta.push(format!(
            "số tiền bảo lãnh: {} → {}",
            cu.bao_lanh_so_tien
                .map(|n| n.to_string())
                .unwrap_or_else(|| "bản gốc".into()),
            moi.bao_lanh_so_tien
                .map(|n| n.to_string())
                .unwrap_or_else(|| "bản gốc".into())
        ));
    }
    if cu.nhan_su_can != moi.nhan_su_can {
        let cu_ns = cu.nhan_su_can.as_ref();
        let moi_ns = moi.nhan_su_can.as_ref();
        let mut keys = Vec::new();
        if let Some(m) = cu_ns {
            keys.extend(m.keys().cloned());
        }
        if let Some(m) = moi_ns {
            for k in m.keys() {
                if !keys.contains(k) {
                    keys.push(k.clone());
                }
            }
        }
        for k in keys {
            let v1 = cu_ns.and_then(|m| m.get(&k)).copied();
            let v2 = moi_ns.and_then(|m| m.get(&k)).copied();
            if v1 != v2 {
                mo_ta.push(format!(
                    "{k}: {} → {}",
                    v1.map(|n| n.to_string())
                        .unwrap_or_else(|| "bản gốc".into()),
                    v2.map(|n| n.to_string())
                        .unwrap_or_else(|| "bản gốc".into())
                ));
            }
        }
    }
    let ghi_chu = if mo_ta.is_empty() {
        "Không có trường thay đổi".to_string()
    } else {
        mo_ta.join("; ")
    };
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: Some(g.id),
            viec: "Ghi văn bản sửa đổi",
            tu: Some(&tu_str),
            den: Some(&moi_json),
            ghi_chu: &ghi_chu,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Quản lý nhân sự & nhập CSV ----------

#[derive(Serialize, sqlx::FromRow)]
pub struct DongNhanSu {
    pub id: i64,
    pub ho_ten: String,
    pub so_dinh_danh: Option<String>,
    pub vai_tro: Vec<String>,
    pub chung_chi_het_han: Option<NaiveDate>,
}

#[derive(Deserialize)]
pub struct NhanSuMoi {
    pub ho_ten: String,
    #[serde(default)]
    pub so_dinh_danh: Option<String>,
    #[serde(default)]
    pub vai_tro: Vec<String>,
    #[serde(default)]
    pub chung_chi_het_han: Option<String>,
}

#[allow(clippy::type_complexity)]
fn chuan_nhan_su(
    b: &NhanSuMoi,
) -> Result<(String, Option<String>, Vec<String>, Option<NaiveDate>), Loi> {
    let ho_ten = o_chu("Họ tên", &b.ho_ten, 120, true)?;
    let so_dd = b
        .so_dinh_danh
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| o_chu("Số định danh", s, 40, true))
        .transpose()?;
    if b.vai_tro.len() > 15 {
        return Err(Loi::SaiDuLieu("Tối đa 15 vai trò mỗi người".into()));
    }
    let mut vai_tro = Vec::new();
    for v in &b.vai_tro {
        let s = v.trim();
        if !s.is_empty() {
            let ten = o_chu("Vai trò", s, 60, true)?;
            if !vai_tro.contains(&ten) {
                vai_tro.push(ten);
            }
        }
    }
    let het_han = match b.chung_chi_het_han.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(s) => Some(doc_ngay("Hạn chứng chỉ", s)?),
    };
    Ok((ho_ten, so_dd, vai_tro, het_han))
}

pub async fn ds_nhan_su(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
) -> Result<Json<Vec<DongNhanSu>>, Loi> {
    if !nd.co("xem_ca_ho_so") && !nd.co("sua_yeu_cau") && !nd.co("viec_phong_minh") {
        return Err(Loi::KhongCoQuyen(
            "Bạn không có quyền xem danh sách nhân sự".into(),
        ));
    }
    let pool = can_pool(&st)?;
    let ds: Vec<DongNhanSu> = sqlx::query_as(
        "select id, ho_ten, so_dinh_danh, vai_tro, chung_chi_het_han from nhan_su order by ho_ten, id",
    )
    .fetch_all(pool)
    .await?;
    Ok(Json(ds))
}

pub async fn them_nhan_su(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Json(b): Json<NhanSuMoi>,
) -> Result<impl IntoResponse, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let (ho_ten, so_dd, vai_tro, het_han) = chuan_nhan_su(&b)?;
    let trung: bool = match &so_dd {
        Some(s) => {
            sqlx::query_scalar("select exists(select 1 from nhan_su where so_dinh_danh = $1)")
                .bind(s)
                .fetch_one(pool)
                .await?
        }
        None => false,
    };
    let mut tx = pool.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "insert into nhan_su (ho_ten, so_dinh_danh, vai_tro, chung_chi_het_han) values ($1, $2, $3, $4) returning id",
    )
    .bind(&ho_ten)
    .bind(&so_dd)
    .bind(&vai_tro)
    .bind(het_han)
    .fetch_one(&mut *tx)
    .await?;
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: None,
            viec: "Thêm nhân sự",
            tu: None,
            den: None,
            ghi_chu: &ho_ten,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": id, "canh_bao_trung": trung })),
    ))
}

pub async fn sua_nhan_su(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
    Json(b): Json<NhanSuMoi>,
) -> Result<Json<serde_json::Value>, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let (ho_ten, so_dd, vai_tro, het_han) = chuan_nhan_su(&b)?;
    let trung: bool = match &so_dd {
        Some(s) => {
            sqlx::query_scalar(
                "select exists(select 1 from nhan_su where so_dinh_danh = $1 and id <> $2)",
            )
            .bind(s)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => false,
    };
    let mut tx = pool.begin().await?;
    let n = sqlx::query(
        "update nhan_su set ho_ten = $2, so_dinh_danh = $3, vai_tro = $4, chung_chi_het_han = $5 where id = $1",
    )
    .bind(id)
    .bind(&ho_ten)
    .bind(&so_dd)
    .bind(&vai_tro)
    .bind(het_han)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(Loi::KhongCo("Không tìm thấy nhân sự".into()));
    }
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: None,
            viec: "Sửa nhân sự",
            tu: None,
            den: None,
            ghi_chu: &ho_ten,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(Json(serde_json::json!({ "canh_bao_trung": trung })))
}

pub async fn xoa_nhan_su(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Path(id): Path<i64>,
) -> Result<StatusCode, Loi> {
    nd.can("sua_yeu_cau")?;
    let pool = can_pool(&st)?;
    let mut tx = pool.begin().await?;
    let ten: Option<String> =
        sqlx::query_scalar("delete from nhan_su where id = $1 returning ho_ten")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some(ten) = ten else {
        return Err(Loi::KhongCo("Không tìm thấy nhân sự".into()));
    };
    ghi_nhat_ky(
        &mut *tx,
        &nd,
        GhiNhatKy {
            goi_id: None,
            viec: "Xóa nhân sự",
            tu: None,
            den: None,
            ghi_chu: &ten,
        },
    )
    .await?;
    tx.commit().await?;
    st.kho.xoa_dem();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct NhapNhanSu {
    pub danh_sach: Vec<NhanSuMoi>,
}

/// Nhập nhiều nhân sự từ xem trước CSV: giữ các dòng đúng, báo số dòng lỗi và cảnh báo trùng số định danh.
pub async fn nhap_nhan_su(
    State(st): State<Arc<AppState>>,
    nd: NguoiDung,
    Json(b): Json<NhapNhanSu>,
) -> Result<Json<serde_json::Value>, Loi> {
    nd.can("sua_yeu_cau")?;
    if b.danh_sach.is_empty() {
        return Err(Loi::SaiDuLieu("Danh sách nhân sự trống".into()));
    }
    if b.danh_sach.len() > 200 {
        return Err(Loi::SaiDuLieu("Mỗi lần nhập tối đa 200 người".into()));
    }
    let pool = can_pool(&st)?;
    let da_co: std::collections::HashSet<String> = sqlx::query_scalar::<_, String>(
        "select so_dinh_danh from nhan_su where so_dinh_danh is not null and so_dinh_danh <> ''",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    let mut da_thay = da_co;
    let mut da_them = 0usize;
    let mut loi_dong = Vec::<serde_json::Value>::new();
    let mut canh_bao_trung = Vec::<String>::new();
    let mut tx = pool.begin().await?;
    for (idx, item) in b.danh_sach.iter().enumerate() {
        let dong = idx + 1;
        match chuan_nhan_su(item) {
            Err(Loi::SaiDuLieu(msg)) => {
                loi_dong.push(serde_json::json!({ "dong": dong, "loi": msg }));
            }
            Err(e) => return Err(e),
            Ok((ho_ten, so_dd, vai_tro, het_han)) => {
                if let Some(s) = &so_dd
                    && !da_thay.insert(s.clone())
                {
                    canh_bao_trung.push(format!("Dòng {dong} ({ho_ten}): trùng số định danh {s}"));
                }
                sqlx::query(
                    "insert into nhan_su (ho_ten, so_dinh_danh, vai_tro, chung_chi_het_han) values ($1, $2, $3, $4)",
                )
                .bind(&ho_ten)
                .bind(&so_dd)
                .bind(&vai_tro)
                .bind(het_han)
                .execute(&mut *tx)
                .await?;
                da_them += 1;
            }
        }
    }
    if da_them > 0 {
        let ghi = format!(
            "Nhập {da_them} người (lỗi {} dòng, cảnh báo trùng {})",
            loi_dong.len(),
            canh_bao_trung.len()
        );
        ghi_nhat_ky(
            &mut *tx,
            &nd,
            GhiNhatKy {
                goi_id: None,
                viec: "Nhập danh sách nhân sự",
                tu: None,
                den: None,
                ghi_chu: &ghi,
            },
        )
        .await?;
    }
    tx.commit().await?;
    if da_them > 0 {
        st.kho.xoa_dem();
    }
    Ok(Json(serde_json::json!({
        "da_them": da_them,
        "loi_dong": loi_dong,
        "canh_bao_trung": canh_bao_trung,
    })))
}

#[cfg(test)]
mod kiem_thu {
    use super::*;

    #[test]
    fn moi_buoc_chinh_deu_toi_duoc_va_co_loi_ra() {
        for b in &BUOC {
            assert!(
                CHUYEN.iter().any(|x| x.tu == b.ma),
                "{} không có lối ra",
                b.ma
            );
            assert!(
                CHUYEN.iter().any(|x| x.den == b.ma),
                "{} không có lối vào",
                b.ma
            );
        }
        for x in &CHUYEN {
            assert!(!ten_buoc(x.tu).is_empty() && !ten_buoc(x.den).is_empty());
        }
    }

    #[test]
    fn nam_vo_ly_bi_chan() {
        assert!(doc_ngay("Ngày", "2027-01-19").is_ok());
        for s in ["+12026-01-01", "-0001-01-01", "0026-01-01", "19/01/2027"] {
            assert!(doc_ngay("Ngày", s).is_err(), "{s}");
        }
    }
}
