//! Dữ liệu mẫu cho luồng giao, nộp, soi, duyệt và thư viện đề phòng của gói mẫu.
//!
//! Gọi đúng các hàm mà API gọi, dưới tên từng nhân viên mẫu, nên quyền, nghi vấn và trạng thái
//! đều do quy tắc thật tính ra. Chỉ chạy bằng lệnh `nap-luong-mau`, máy chủ không tự nạp.
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::doc_tep::tao_docx;
use crate::nguoi_dung::{NguoiDung, theo_ten};
use crate::web::{AppState, Loi};
use crate::{kho, nop, quy_trinh, thu_vien};

const GHI: &str = "GIẤY TỜ MẪU, KHÔNG CÓ GIÁ TRỊ";

struct Nap<'a> {
    st: Arc<AppState>,
    pool: &'a PgPool,
    ma: String,
}

fn tu<T: serde::de::DeserializeOwned>(v: Value) -> anyhow::Result<T> {
    Ok(serde_json::from_value(v)?)
}

fn tep(doan: &[&str]) -> anyhow::Result<Body> {
    let mut ds = vec![GHI];
    ds.extend(doan);
    Ok(Body::from(tao_docx(&ds)?))
}

fn thu_bao_lanh(het_han: &str) -> Vec<String> {
    vec![
        "Hà Nội, ngày 12 tháng 01 năm 2027".into(),
        "THƯ BẢO LÃNH DỰ THẦU".into(),
        "Bên thụ hưởng: Trung tâm Lưu trữ Mẫu".into(),
        "Ngân hàng Mẫu bảo lãnh cho Công ty Mẫu một khoản tiền là 150.000.000 đồng (Bằng chữ: Một trăm năm mươi triệu đồng).".into(),
        format!("Bảo lãnh này có hiệu lực từ ngày 15 tháng 01 năm 2027 đến hết ngày {het_han}."),
    ]
}

impl Nap<'_> {
    async fn ai(&self, ten: &str) -> anyhow::Result<NguoiDung> {
        theo_ten(self.pool, ten).await
    }

    /// Nộp rồi chờ máy đọc xong. Trả về id của tệp.
    async fn nop(&self, ai: &str, yc: &str, ten: &str, doan: &[&str]) -> anyhow::Result<i64> {
        nop::nop(
            State(self.st.clone()),
            self.ai(ai).await?,
            Path((self.ma.clone(), yc.into())),
            Query(tu(json!({ "ten": ten }))?),
            tep(doan)?,
        )
        .await
        .map_err(Loi::thuong)
        .with_context(|| format!("nộp {yc}"))?;
        for _ in 0..600 {
            let t: (i64, String) = sqlx::query_as(
                "select t.id, t.trang_thai from tep t join goi_thau g on g.id = t.goi_id \
                 where g.ma = $1 and t.yeu_cau_ma = $2 order by t.lan_nop desc limit 1",
            )
            .bind(&self.ma)
            .bind(yc)
            .fetch_one(self.pool)
            .await?;
            match t.1.as_str() {
                "da_doc" => return Ok(t.0),
                "loi" => anyhow::bail!("không đọc được tệp mẫu của {yc}"),
                _ => tokio::time::sleep(Duration::from_millis(50)).await,
            }
        }
        anyhow::bail!("chờ đọc tệp mẫu của {yc} quá lâu")
    }

    /// Người nộp xác nhận số máy đọc, sửa thêm vài trường nếu cần.
    async fn kiem_so(&self, ai: &str, id: i64, them: Value) -> anyhow::Result<()> {
        let doc: String = sqlx::query_scalar("select so_lieu::text from tep where id = $1")
            .bind(id)
            .fetch_one(self.pool)
            .await?;
        let mut so: Value = serde_json::from_str(&doc)?;
        if let (Some(thu), Some(them)) = (so["bao_lanh"].as_object_mut(), them.as_object()) {
            thu.extend(them.clone());
        }
        nop::sua_so_lieu(
            State(self.st.clone()),
            self.ai(ai).await?,
            Path(id),
            Json(tu(so)?),
        )
        .await
        .map_err(Loi::thuong)
        .context("kiểm số")?;
        Ok(())
    }

    async fn duyet(&self, yc: &str, id: i64, ghi_chu: Option<&str>) -> anyhow::Result<()> {
        let d =
            json!({"tep_id": id, "dat": ghi_chu.is_none(), "ghi_chu": ghi_chu.unwrap_or_default()});
        nop::duyet(
            State(self.st.clone()),
            self.ai("nguyenhaiyen").await?,
            Path((self.ma.clone(), yc.into())),
            Json(tu(d)?),
        )
        .await
        .map_err(Loi::thuong)
        .with_context(|| format!("duyệt {yc}"))?;
        Ok(())
    }

    async fn cat(&self, ai: &str, ban: Value, co: Option<(&str, &[&str])>) -> anyhow::Result<()> {
        thu_vien::them(State(self.st.clone()), self.ai(ai).await?, Json(tu(ban)?))
            .await
            .map_err(Loi::thuong)
            .context("thêm bản dự phòng")?;
        let Some((ten, doan)) = co else {
            return Ok(());
        };
        let id: i64 = sqlx::query_scalar("select max(id) from thu_vien")
            .fetch_one(self.pool)
            .await?;
        thu_vien::tai_tep(
            State(self.st.clone()),
            self.ai(ai).await?,
            Path(id),
            Query(tu(json!({ "ten": ten }))?),
            tep(doan)?,
        )
        .await
        .map_err(Loi::thuong)
        .context("tải tệp dự phòng")?;
        Ok(())
    }
}

/// Trả về `false` nếu gói mẫu đã có tệp hoặc thư viện đã có bản nào.
pub async fn nap(st: Arc<AppState>, pool: &PgPool) -> anyhow::Result<bool> {
    let ma = kho::nap_ho_so_mau().goi.ma;
    let co: bool = sqlx::query_scalar(
        "select exists(select 1 from tep t join goi_thau g on g.id = t.goi_id where g.ma = $1) \
         or exists(select 1 from thu_vien)",
    )
    .bind(&ma)
    .fetch_one(pool)
    .await?;
    if co {
        return Ok(false);
    }
    let n = Nap {
        st: st.clone(),
        pool,
        ma: ma.clone(),
    };

    // Chủ dự án của gói mẫu.
    let chu = n.ai("phanminhtu").await?;
    quy_trinh::dat_chu_du_an(
        State(st.clone()),
        n.ai("nguyenhaiyen").await?,
        Path((ma.clone(), chu.id)),
        Json(tu(json!({"co": true}))?),
    )
    .await
    .map_err(Loi::thuong)
    .context("chọn chủ dự án")?;

    nop::tai_ho_so_moi_thau(
        State(st),
        n.ai("nguyenhaiyen").await?,
        Path(ma.clone()),
        Query(tu(json!({"ten": "Ho so moi thau (mau).docx"}))?),
        tep(&["HỒ SƠ MỜI THẦU", "Số hóa tài liệu lưu trữ giai đoạn 2"])?,
    )
    .await
    .map_err(Loi::thuong)
    .context("tải hồ sơ mời thầu")?;

    // Đỏ: thư hết hạn sớm sau khi gói dời ngày đóng thầu. Thư viện có bản thay được.
    let thu = |han| thu_bao_lanh(han);
    let ngan = thu("22 tháng 05 năm 2027");
    let doan: Vec<&str> = ngan.iter().map(String::as_str).collect();
    let id = n
        .nop("dangthuha", "YC-01", "Thu bao lanh (mau).docx", &doan)
        .await?;
    let ky = json!({"du_cam_ket": true, "nguoi_ky_co_uy_quyen": true});
    n.kiem_so("dangthuha", id, ky).await?;
    let dai = thu("30 tháng 06 năm 2027");
    let doan: Vec<&str> = dai.iter().map(String::as_str).collect();
    n.cat(
        "dangthuha",
        json!({"loai": "ban_that", "giay_to": "Thư bảo lãnh dự thầu", "goi": ma,
            "dung_khi": "Gói dời ngày đóng thầu", "het_han": "2027-06-30"}),
        Some(("Thu bao lanh gia han (mau).docx", &doan)),
    )
    .await?;

    // Đã duyệt.
    let id = n
        .nop(
            "lyquocbao",
            "YC-02",
            "Dang ky doanh nghiep (mau).docx",
            &[
                "GIẤY ĐĂNG KÝ DOANH NGHIỆP",
                "Ngành nghề: lưu trữ, xử lý dữ liệu",
            ],
        )
        .await?;
    n.duyet("YC-02", id, None).await?;

    // Chờ duyệt.
    n.nop(
        "dangthuha",
        "YC-04",
        "Bao cao tai chinh (mau).docx",
        &["BÁO CÁO TÀI CHÍNH 2023-2025"],
    )
    .await?;

    // Xám: nộp nhầm tệp.
    n.nop(
        "maiduclong",
        "YC-06",
        "Bien ban hop (mau).docx",
        &["Biên bản họp phòng Kinh doanh"],
    )
    .await?;

    // Bị trả lại.
    let id = n
        .nop(
            "maiduclong",
            "YC-07",
            "Hop dong chinh ly (mau).docx",
            &["HỢP ĐỒNG CHỈNH LÝ 2024"],
        )
        .await?;
    n.duyet("YC-07", id, Some("Thiếu biên bản nghiệm thu"))
        .await?;

    n.nop(
        "tangocanh",
        "YC-08",
        "Ho so nhan su (mau).docx",
        &["HỒ SƠ NHÂN SỰ", "Nguyễn Văn An, Quản lý dự án"],
    )
    .await?;

    // Vàng: còn hạn nhưng gói dời thêm là hỏng.
    let id = n
        .nop(
            "caovanson",
            "YC-10",
            "Chung nhan an toan thong tin (mau).docx",
            &[
                "CHỨNG NHẬN AN TOÀN THÔNG TIN",
                "Có giá trị đến ngày 05/02/2027",
            ],
        )
        .await?;
    n.kiem_so("caovanson", id, json!({})).await?;

    // Đỏ: hết hạn trước ngày đóng thầu. Thư viện có bản còn hạn.
    let id = n
        .nop(
            "caovanson",
            "YC-11",
            "Chung nhan chat luong (mau).docx",
            &[
                "CHỨNG NHẬN QUẢN LÝ CHẤT LƯỢNG",
                "Có giá trị đến ngày 22/01/2027",
            ],
        )
        .await?;
    n.kiem_so("caovanson", id, json!({})).await?;
    n.cat(
        "caovanson",
        json!({"loai": "ban_that", "giay_to": "Chứng nhận quản lý chất lượng",
            "dung_khi": "Bản đang dùng hết hạn", "het_han": "2028-01-22"}),
        Some((
            "Chung nhan chat luong moi (mau).docx",
            &[
                "CHỨNG NHẬN QUẢN LÝ CHẤT LƯỢNG",
                "Có giá trị đến ngày 22/01/2028",
            ],
        )),
    )
    .await?;

    // Nộp hai lần; bản dự phòng công ty tự soạn đang chờ duyệt.
    n.nop(
        "caovanson",
        "YC-12",
        "Thuyet minh ky thuat (mau).docx",
        &["THUYẾT MINH KỸ THUẬT", "Quy trình số hóa cho Sở Y tế Mẫu"],
    )
    .await?;
    n.nop(
        "caovanson",
        "YC-12",
        "Thuyet minh ky thuat lan 2 (mau).docx",
        &[
            "THUYẾT MINH KỸ THUẬT",
            "Bên mời thầu: Trung tâm Lưu trữ Mẫu",
            "Thuyết minh quy trình số hóa",
        ],
    )
    .await?;
    n.cat(
        "caovanson",
        json!({"loai": "ban_soan", "giay_to": "Thuyết minh kỹ thuật", "goi": ma,
            "dung_khi": "Bên mời thầu đòi thêm phương án bảo quản"}),
        Some((
            "Thuyet minh co phuong an bao quan (mau).docx",
            &[
                "THUYẾT MINH KỸ THUẬT",
                "Bên mời thầu: Trung tâm Lưu trữ Mẫu",
                "Thuyết minh quy trình số hóa và phương án bảo quản tài liệu",
            ],
        )),
    )
    .await?;

    // Giấy phải đi xin, trưởng phòng giao cho kế toán.
    let kt = n.ai("dangthuha").await?;
    n.cat(
        "nguyenhaiyen",
        json!({"loai": "can_xin", "giay_to": "Xác nhận nghĩa vụ thuế 2025", "goi": ma,
            "dung_khi": "Bản tra cứu trên mạng không được chấp nhận", "nguoi_dung_id": kt.id, "han": "2027-01-12"}),
        None,
    )
    .await?;
    Ok(true)
}
