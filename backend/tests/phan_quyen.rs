//! Đăng nhập, phân quyền và quy trình trên Postgres thật khi có `TEST_DATABASE_URL`.
//! Dùng gói và tài khoản riêng của kiểm thử này, không xóa bảng, nên chạy cạnh `postgres.rs` được
//! chỉ khi hai kiểm thử không chạy cùng lúc; cargo chạy từng tệp kiểm thử một.
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use bidproof::kho::{self, Kho};
use bidproof::nguoi_dung;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::{AppState, app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const MA: &str = "MAU-2027-014";

struct May(Router);

impl May {
    async fn goi(&self, ai: &str, method: &str, url: &str, body: Value) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(url);
        if !ai.is_empty() {
            req = req.header(header::AUTHORIZATION, format!("Bearer {ai}"));
        }
        let than = if body.is_null() {
            Body::empty()
        } else {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        };
        let r = self
            .0
            .clone()
            .oneshot(req.body(than).unwrap())
            .await
            .unwrap();
        let ma = r.status();
        let b = r.into_body().collect().await.unwrap().to_bytes();
        (ma, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }
    async fn xem(&self, ai: &str, url: &str) -> Value {
        let (c, v) = self.goi(ai, "GET", url, Value::Null).await;
        assert_eq!(c, StatusCode::OK, "{url}: {v}");
        v
    }
    async fn lam(&self, ai: &str, method: &str, url: &str, body: Value, mong: u16) -> Value {
        let (c, v) = self.goi(ai, method, url, body.clone()).await;
        assert_eq!(c.as_u16(), mong, "{method} {url} {body}: {v}");
        v
    }
    async fn chuyen(&self, ai: &str, ma: &str, tu: &str, den: &str, ghi: &str, mong: u16) -> Value {
        let b = json!({"tu": tu, "den": den, "ghi_chu": ghi});
        self.lam(ai, "POST", &format!("/api/goi/{ma}/chuyen-buoc"), b, mong)
            .await
    }
}

async fn dung() -> Option<(May, sqlx::PgPool)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = Kho::ket_noi(&url, 4).await.unwrap();
    kho::chay_migration(&pool).await.unwrap();
    sqlx::query("truncate goi_thau, giay_to, nhan_su, nguoi_dung restart identity cascade")
        .execute(&pool)
        .await
        .unwrap();
    kho::nap_mau(&pool).await.unwrap();
    nguoi_dung::nap_nguoi_mau(&pool).await.unwrap();
    nguoi_dung::nap_nguoi_mau(&pool).await.unwrap();
    assert!(
        nguoi_dung::tao_quan_tri(&pool, "Chu.Cong", "mat-khau-quan-tri")
            .await
            .unwrap()
    );
    let st = AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    );
    Some((May(app(Arc::new(st))), pool))
}

/// Một kiểm thử duy nhất vì các phần dùng chung database.
#[tokio::test]
async fn phan_quyen_va_quy_trinh() {
    let Some((m, pool)) = dung().await else {
        return;
    };
    chua_dang_nhap(&m).await;

    // Nhân sự mẫu chưa được cấp mật khẩu thì không vào được.
    let vao = |ten: &str, mk: &str| json!({"ten_dang_nhap": ten, "mat_khau": mk});
    let mk = "khong-ai-dung-mat-khau-nay";
    m.lam("", "POST", "/api/dang-nhap", vao("tranquocviet", mk), 422)
        .await;

    // Khách công khai có sẵn mật khẩu, nhưng có mỗi khách thì vẫn tính là chưa ai làm việc được.
    let (ten, mat_khau) = nguoi_dung::KHACH_CONG_KHAI.split_once(':').unwrap();
    let so = nguoi_dung::dat_mat_khau(&pool, nguoi_dung::KHACH_CONG_KHAI).await;
    assert_eq!(so.unwrap(), 1);
    m.lam("", "POST", "/api/dang-nhap", vao(ten, mat_khau), 200)
        .await;
    let vai: String = sqlx::query_scalar("select vai_tro from nguoi_dung where ten_dang_nhap = $1")
        .bind(ten)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(vai, "khach_xem");
    sqlx::query("update nguoi_dung set khoa = true where ten_dang_nhap = 'chu.cong'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(nguoi_dung::co_ai_vao_duoc(&pool).await.is_ok_and(|c| !c));
    sqlx::query("update nguoi_dung set khoa = false where ten_dang_nhap = 'chu.cong'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(nguoi_dung::co_ai_vao_duoc(&pool).await.unwrap());
    sqlx::query("update nguoi_dung set mat_khau_bam = null where ten_dang_nhap = $1")
        .bind(ten)
        .execute(&pool)
        .await
        .unwrap();

    // Cấp mỗi người một mật khẩu. Dòng sai bị bỏ qua, chạy lại không ghi đè.
    let ds: Vec<(i64, String, String)> = sqlx::query_as(
        "select id, ten_dang_nhap, ho_ten from nguoi_dung where mat_khau_bam is null",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(ds.len(), 11);
    let mut cap: Vec<String> = ds
        .iter()
        .map(|d| format!("{0}:rieng-cua-{0}", d.1))
        .collect();
    cap.extend(["la-lam:mat-khau-du-dai", "thieu-dau", "phanminhtu:ngan"].map(String::from));
    let cap = cap.join(",\n");
    assert_eq!(nguoi_dung::dat_mat_khau(&pool, &cap).await.unwrap(), 11);
    assert_eq!(
        nguoi_dung::dat_mat_khau(&pool, "phanminhtu:mat-khau-khac-han")
            .await
            .unwrap(),
        0
    );
    let mut phien = std::collections::HashMap::new();
    for (id, ten, ho_ten) in ds {
        let v = m
            .lam(
                "",
                "POST",
                "/api/dang-nhap",
                vao(&ten, &format!("rieng-cua-{ten}")),
                200,
            )
            .await;
        phien.insert(ho_ten, (v["ma_phien"].as_str().unwrap().to_string(), id));
    }
    m.lam(
        "",
        "POST",
        "/api/dang-nhap",
        vao("phanminhtu", "rieng-cua-lethanhmai"),
        422,
    )
    .await;
    let p = |ten: &str| phien[ten].0.as_str();
    let id = |ten: &str| phien[ten].1;
    let (gd, tp, hs1, hs2) = (
        p("Trần Quốc Việt"),
        p("Nguyễn Hải Yến"),
        p("Phan Minh Tú"),
        p("Lê Thanh Mai"),
    );
    let (kt, kth, ns, qt) = (
        p("Đặng Thu Hà"),
        p("Cao Văn Sơn"),
        p("Tạ Ngọc Ánh"),
        p("Quản trị"),
    );

    loc_du_lieu(&m, gd, hs1, kt, kth, ns, qt).await;
    khach_chi_xem(&m, &pool, p("Ban tổ chức"), id("Ban tổ chức"), tp, qt).await;

    // Trạng thái việc: phòng khác chỉ sửa việc của mình.
    let tt = format!("/api/goi/{MA}/trang-thai");
    let dat = |k: &str| json!({"khoa": k, "gia_tri": "Đã gửi"});
    m.lam(kth, "PUT", &tt, dat("YC-09"), 204).await;
    m.lam(hs1, "PUT", &tt, dat("YC-99"), 404).await;
    let nv = &m.xem(tp, "/api/du-lieu").await["nghi_van"][0];
    let nv = format!(
        "{} {}",
        nv["van_de"].as_str().unwrap(),
        nv["hoi_ai"].as_str().unwrap()
    );
    m.lam(tp, "PUT", &tt, dat(&nv), 204).await;
    // Ký tự rỗng là lỗi của dữ liệu gửi lên.
    m.lam(tp, "GET", "/api/tin-thau?q=%00", Value::Null, 422)
        .await;
    m.lam(tp, "GET", "/api/goi/%00", Value::Null, 422).await;
    m.lam(
        tp,
        "POST",
        "/api/giay-to",
        json!({"ten": "a\u{0}b", "cua_ai": "B"}),
        422,
    )
    .await;
    m.lam(kth, "PUT", &tt, dat("YC-01"), 403).await;
    m.lam(gd, "PUT", &tt, dat("YC-01"), 403).await;
    m.lam(qt, "PUT", &tt, dat("YC-01"), 404).await;

    // Giấy tờ: phòng thêm, nhân viên hồ sơ xác nhận.
    let g = json!({"ten": "Bản cam kết tư cách", "loai": "Pháp lý", "cua_ai": "Công ty"});
    m.lam(kth, "POST", "/api/giay-to", g.clone(), 201).await;
    m.lam(gd, "POST", "/api/giay-to", g, 403).await;
    let nam = json!({"ten": "A", "cua_ai": "B", "het_han": "+12026-01-01"});
    m.lam(hs1, "POST", "/api/giay-to", nam, 422).await;
    let d = m.xem(kth, "/api/du-lieu").await;
    let moi = d["giay_to"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["ten"] == "Bản cam kết tư cách")
        .expect("người thêm phải thấy giấy tờ mình thêm")
        .clone();
    let xn = format!("/api/giay-to/{}/xac-nhan", moi["id"]);
    m.lam(kth, "PUT", &xn, Value::Null, 403).await;
    m.lam(hs1, "PUT", &xn, Value::Null, 204).await;
    let d = m.xem(hs1, "/api/du-lieu").await;
    let yc3 = d["bang"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["yc"]["ma"] == "YC-03")
        .unwrap()
        .clone();
    assert_eq!(yc3["kq"]["ket_luan"], "Đạt", "xác nhận xong thì đạt ngay");

    het_quy_trinh(&m, &pool, gd, tp, hs1, hs2, kt, (kth, id("Cao Văn Sơn"))).await;
    quan_ly_tai_khoan(&m, qt, tp).await;

    // Đăng xuất thì phiên hết ngay.
    m.lam(gd, "POST", "/api/dang-xuat", Value::Null, 204).await;
    m.lam(gd, "GET", "/api/toi", Value::Null, 401).await;
}

async fn chua_dang_nhap(m: &May) {
    for url in [
        "/api/du-lieu",
        "/api/goi",
        "/api/goi/MAU-2027-014",
        "/api/goi/MAU-2027-014/quy-trinh",
        "/api/giay-to",
        "/api/hoi-dap",
        "/api/toi",
        "/api/nguoi-dung",
        "/api/vai-tro",
        "/kho",
        "/du-tru",
    ] {
        m.lam("", "GET", url, Value::Null, 401).await;
        m.lam("bua", "GET", url, Value::Null, 401).await;
    }
    for (c, u, b) in [
        (
            "PUT",
            "/api/goi/MAU-2027-014/trang-thai",
            json!({"khoa": "YC-01", "gia_tri": "Đã gửi"}),
        ),
        ("POST", "/api/giay-to", json!({"ten": "A", "cua_ai": "B"})),
        (
            "POST",
            "/api/goi/MAU-2027-014/chuyen-buoc",
            json!({"tu": "chuan_bi", "den": "ra_soat"}),
        ),
    ] {
        m.lam("", c, u, b, 401).await;
    }
    // Trang giới thiệu vẫn có số liệu mẫu.
    assert_eq!(m.xem("", "/api/du-lieu-mau").await["goi"]["ma"], MA);
}

/// Tên và mật khẩu của khách công khai, nên máy chủ phải tự chặn mọi thao tác ghi.
async fn khach_chi_xem(m: &May, pool: &sqlx::PgPool, k: &str, k_id: i64, tp: &str, qt: &str) {
    let dem = "select (select count(*) from nhat_ky) + (select count(*) from giay_to) + (select count(*) from tep) \
               + (select count(*) from goi_thau) + (select count(*) from thu_vien) + (select count(*) from nguoi_dung)";
    // Gói thứ hai, giấy tờ ngoài gói mẫu và bản chung của thư viện: khách không được thấy.
    let g = json!({"ma": "RIENG-01", "ten": "Gói riêng của công ty", "ben_moi_thau": "Bên B", "linh_vuc": "Y tế",
                   "ngay_dong_thau": "2027-03-01", "bao_lanh_so_tien": 1, "bao_lanh_so_ngay": 120, "gia_goi": 1});
    m.lam(tp, "POST", "/api/goi", g, 201).await;
    let g = json!({"ten": "Giấy tờ kín", "loai": "Pháp lý", "cua_ai": "Công ty"});
    m.lam(tp, "POST", "/api/giay-to", g, 201).await;
    let b =
        json!({"loai": "can_xin", "giay_to": "Thư bảo lãnh dự thầu", "dung_khi": "bản chung kín"});
    m.lam(tp, "POST", "/api/thu-vien", b, 201).await;
    let truoc: i64 = sqlx::query_scalar(dem).fetch_one(pool).await.unwrap();

    let ds = m.xem(k, "/api/goi").await;
    assert_eq!(ds.as_array().unwrap().len(), 1);
    assert_eq!(ds[0]["ma"], MA);
    for url in [
        "/api/du-lieu".into(),
        format!("/api/goi/{MA}"),
        format!("/api/goi/{MA}/soi"),
        format!("/api/goi/{MA}/tham-muu"),
        format!("/api/goi/{MA}/nop"),
        format!("/api/goi/{MA}/quy-trinh"),
        format!("/api/thu-vien?goi={MA}"),
        "/api/thu-vien".into(),
        "/api/hoi-dap".into(),
        "/api/tin-thau".into(),
    ] {
        let chu = m.xem(k, &url).await.to_string();
        for kin in ["Giấy tờ kín", "bản chung kín", "RIENG-01"] {
            assert!(!chu.contains(kin), "{url} lộ {kin}");
        }
    }
    let d = m.xem(k, "/api/du-lieu").await;
    assert_eq!(d["bang"].as_array().unwrap().len(), 12);
    assert!(d["tong"].is_i64());
    assert!(!d["giay_to"].as_array().unwrap().is_empty());
    for url in [
        "/api/goi/RIENG-01",
        "/api/goi/RIENG-01/nop",
        "/api/thu-vien?goi=RIENG-01",
    ] {
        m.lam(k, "GET", url, Value::Null, 404).await;
    }
    m.lam(k, "GET", "/api/giay-to", Value::Null, 403).await;
    m.lam(k, "GET", "/api/nguoi-dung", Value::Null, 403).await;

    // Mọi đường dẫn ghi, kể cả tải tệp và đổi mật khẩu.
    for (c, url) in [
        ("PUT", "/api/toi/mat-khau"),
        ("POST", "/api/nguoi-dung"),
        ("PUT", "/api/nguoi-dung/1"),
        ("POST", "/api/goi"),
        ("POST", "/api/goi/MAU-2027-014/chuyen-buoc"),
        ("POST", "/api/goi/MAU-2027-014/yeu-cau"),
        ("DELETE", "/api/goi/MAU-2027-014/yeu-cau/YC-01"),
        ("PUT", "/api/goi/MAU-2027-014/yeu-cau/YC-01/phu-trach"),
        ("PUT", "/api/goi/MAU-2027-014/yeu-cau/YC-01/duyet"),
        ("POST", "/api/goi/MAU-2027-014/yeu-cau/YC-01/thay"),
        ("POST", "/api/goi/MAU-2027-014/yeu-cau/YC-01/tep?ten=a.pdf"),
        ("POST", "/api/goi/MAU-2027-014/tep?ten=a.pdf"),
        ("POST", "/api/goi/MAU-2027-014/thanh-vien"),
        ("DELETE", "/api/goi/MAU-2027-014/thanh-vien/1"),
        ("PUT", "/api/goi/MAU-2027-014/thanh-vien/1/chu-du-an"),
        ("PUT", "/api/goi/MAU-2027-014/bao-lanh"),
        ("PUT", "/api/goi/MAU-2027-014/trang-thai"),
        ("POST", "/api/giay-to"),
        ("PUT", "/api/giay-to/1/xac-nhan"),
        ("PUT", "/api/tep/1/so-lieu"),
        ("PUT", "/api/nghi-van/1"),
        ("POST", "/api/thu-vien"),
        ("DELETE", "/api/thu-vien/1"),
        ("PUT", "/api/thu-vien/1/duyet"),
        ("POST", "/api/thu-vien/1/tep?ten=a.pdf"),
        ("PUT", "/api/goi/MAU-2027-014/danh-dau"),
        ("POST", "/api/goi/MAU-2027-014/lien-he"),
        ("DELETE", "/api/goi/MAU-2027-014/lien-he/1"),
        ("PUT", "/api/goi/MAU-2027-014/phuong-an/1"),
        ("PUT", "/api/goi/MAU-2027-014/phuong-an/1/chon"),
    ] {
        m.lam(k, c, url, Value::Null, 403).await;
    }
    // Đổi mật khẩu với thân đúng cũng không được, mật khẩu cũ vẫn dùng.
    let doi = json!({"cu": "rieng-cua-bantochuc", "moi": "mat-khau-khac-han"});
    m.lam(k, "PUT", "/api/toi/mat-khau", doi, 403).await;
    // Thử thay đổi chỉ tính toán nên được dùng.
    let thu = format!("/api/goi/{MA}/thu-doi");
    m.lam(k, "POST", &thu, json!({"bao_lanh_so_ngay": 150}), 200)
        .await;
    let sau: i64 = sqlx::query_scalar(dem).fetch_one(pool).await.unwrap();
    assert_eq!(truoc, sau, "khách không ghi được gì");

    // Người khác gõ sai nhiều lần không làm khóa tài khoản dùng chung.
    let vao = |mk: &str| json!({"ten_dang_nhap": "bantochuc", "mat_khau": mk});
    for _ in 0..7 {
        m.lam("", "POST", "/api/dang-nhap", vao("sai-mat-khau"), 422)
            .await;
    }
    m.lam(
        "",
        "POST",
        "/api/dang-nhap",
        vao("rieng-cua-bantochuc"),
        200,
    )
    .await;

    // Không giao việc cho khách, không thêm khách vào gói khác.
    let ai = json!({"nguoi_dung_id": k_id});
    m.lam(
        tp,
        "PUT",
        &format!("/api/goi/{MA}/yeu-cau/YC-01/phu-trach"),
        ai.clone(),
        404,
    )
    .await;
    m.lam(tp, "POST", "/api/goi/RIENG-01/thanh-vien", ai, 404)
        .await;
    // Quản trị thấy tài khoản khách để khóa khi cần.
    assert!(
        m.xem(qt, "/api/nguoi-dung")
            .await
            .to_string()
            .contains("bantochuc")
    );
    sqlx::query("delete from goi_thau where ma = 'RIENG-01'")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("delete from giay_to where ten = 'Giấy tờ kín'")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("delete from thu_vien where dung_khi = 'bản chung kín'")
        .execute(pool)
        .await
        .unwrap();
}

async fn loc_du_lieu(m: &May, gd: &str, hs1: &str, kt: &str, kth: &str, ns: &str, qt: &str) {
    let d = m.xem(gd, "/api/du-lieu").await;
    assert!(d["tong"].is_i64() && !d["bao_gia"].as_object().unwrap().is_empty());
    assert_eq!(d["bang"].as_array().unwrap().len(), 12);

    // Nhân viên hồ sơ thấy cả hồ sơ nhưng không thấy giá, ở cả hai API.
    for url in ["/api/du-lieu".to_string(), format!("/api/goi/{MA}")] {
        let d = m.xem(hs1, &url).await;
        assert_eq!(d["bang"].as_array().unwrap().len(), 12);
        assert!(d["tong"].is_null());
        assert_eq!(d["du_tru"], json!([]));
        assert_eq!(d["bao_gia"], json!({}));
        assert!(
            d["nghi_van"]
                .as_array()
                .unwrap()
                .iter()
                .all(|n| n["trang"] == "ben-moi-thau")
        );
        let chu = d.to_string();
        assert!(
            !chu.contains("Báo giá ") && !chu.contains("doi_tac"),
            "{url} lộ báo giá"
        );
    }

    // Soi cả gói cần quyền xem cả hồ sơ; điểm về giá chỉ hiện cho người được xem giá.
    let soi = format!("/api/goi/{MA}/soi");
    assert!(m.xem(gd, &soi).await.to_string().contains("Đối tác Mẫu"));
    assert!(!m.xem(hs1, &soi).await.to_string().contains("Đối tác Mẫu"));
    m.lam(kth, "GET", &soi, json!(null), 403).await;
    let thu = format!("/api/goi/{MA}/thu-doi");
    m.lam(kth, "POST", &thu, json!({"bao_lanh_so_ngay": 150}), 403)
        .await;

    // Kỹ thuật chỉ thấy việc phòng mình, không thấy số định danh hay thư bảo lãnh.
    let d = m.xem(kth, "/api/du-lieu").await;
    let bang = d["bang"].as_array().unwrap();
    assert_eq!(bang.len(), 4);
    assert!(bang.iter().all(|b| b["yc"]["phong"] == "Kỹ thuật"));
    assert_eq!(d["goi"]["yeu_cau"].as_array().unwrap().len(), 4);
    let dem: u64 = d["dem"]
        .as_object()
        .unwrap()
        .values()
        .map(|v| v.as_u64().unwrap())
        .sum();
    assert_eq!(dem, 4);
    assert_eq!(d["ra_soat"], json!([]));
    assert!(d["bao_lanh"]["so_tien"].is_null() && d["tong"].is_null());
    assert!(!d.to_string().contains("MAU-001"), "lộ số định danh");
    let g = m.xem(kth, &format!("/api/goi/{MA}")).await;
    assert!(!g.to_string().contains("MAU-001"));
    assert_eq!(g["loi_ra_soat"], 0);
    m.lam(kth, "GET", "/api/giay-to", Value::Null, 403).await;
    m.lam(kth, "GET", "/api/hoi-dap", Value::Null, 403).await;
    m.lam(hs1, "GET", "/du-tru", Value::Null, 403).await;

    assert!(
        m.xem(ns, "/api/du-lieu")
            .await
            .to_string()
            .contains("MAU-001")
    );
    let d = m.xem(kt, "/api/du-lieu").await;
    assert!(d["tong"].is_i64());
    assert_eq!(d["ra_soat"].as_array().unwrap().len(), 8);

    // Quản trị tài khoản không xem gói nào.
    assert_eq!(m.xem(qt, "/api/goi").await, json!([]));
    m.lam(qt, "GET", &format!("/api/goi/{MA}"), Value::Null, 404)
        .await;
}

#[allow(clippy::too_many_arguments)]
async fn het_quy_trinh(
    m: &May,
    pool: &sqlx::PgPool,
    gd: &str,
    tp: &str,
    hs1: &str,
    hs2: &str,
    kt: &str,
    (kth, kth_id): (&str, i64),
) {
    let goi = |ma: &str| {
        json!({"ma": ma, "ten": "Gói thử", "ben_moi_thau": "Bên thử", "linh_vuc": "Y tế",
               "ngay_dong_thau": "2027-03-01", "bao_lanh_so_ngay": 120, "bao_lanh_so_tien": 1000000})
    };
    m.lam(kth, "POST", "/api/goi", goi("THU-1"), 403).await;
    m.lam(hs1, "POST", "/api/goi", goi("A/B"), 422).await;
    m.lam(hs1, "POST", "/api/goi", goi("THU-1"), 201).await;
    m.lam(tp, "POST", "/api/goi", goi("THU-1"), 409).await;
    let u = |d: &str| format!("/api/goi/THU-1/{d}");

    // Người ngoài gói không thấy; trưởng phòng và giám đốc thấy.
    m.lam(hs2, "GET", "/api/goi/THU-1", Value::Null, 404).await;
    m.lam(hs2, "GET", &u("quy-trinh"), Value::Null, 404).await;
    m.lam(hs2, "POST", &u("yeu-cau"), json!({"loai": "khac", "noi_dung": "x", "trang": 1, "phong": "Kỹ thuật", "giay_to": "G", "truoc_dong_thau": 7}), 404).await;
    m.xem(gd, "/api/goi/THU-1").await;

    // Gói trống: không có số nào bị coi là đạt.
    let d = m.xem(tp, "/api/du-lieu?goi=THU-1").await;
    assert!(d["tong"].is_null());
    assert!(
        d["ra_soat"]
            .as_array()
            .unwrap()
            .iter()
            .all(|k| k["ket_luan"] != "Đạt")
    );
    m.chuyen(tp, "THU-1", "doc_yeu_cau", "cho_quyet_dinh", "", 409)
        .await;

    let yc = |loai: &str, giay: &str| {
        json!({"loai": loai, "noi_dung": "Cần có", "trang": 3, "phong": "Kỹ thuật",
               "giay_to": giay, "truoc_dong_thau": 7})
    };
    let v = m
        .lam(hs1, "POST", &u("yeu-cau"), yc("khac", "Giấy A"), 201)
        .await;
    assert_eq!(v["ma"], "YC-01");
    let v = m
        .lam(
            hs1,
            "POST",
            &u("yeu-cau"),
            yc("nhan_su", "Hồ sơ nhân sự"),
            201,
        )
        .await;
    assert_eq!(v["ma"], "YC-02");
    let d = m.xem(tp, "/api/goi/THU-1").await;
    assert_eq!(d["bang"][1]["kq"]["ket_luan"], "Chưa kiểm được");
    m.lam(kth, "POST", &u("yeu-cau"), yc("khac", "B"), 403)
        .await;
    m.lam(hs1, "DELETE", &u("yeu-cau/YC-02"), Value::Null, 204)
        .await;
    m.lam(hs1, "DELETE", &u("yeu-cau/YC-02"), Value::Null, 404)
        .await;

    // Giao việc thì người nhận vào được gói.
    m.lam(kth, "GET", "/api/goi/THU-1", Value::Null, 404).await;
    let giao = json!({"nguoi_dung_id": kth_id});
    m.lam(hs1, "PUT", &u("yeu-cau/YC-01/phu-trach"), giao.clone(), 403)
        .await;
    m.lam(tp, "PUT", &u("yeu-cau/YC-01/phu-trach"), giao, 204)
        .await;
    let d = m.xem(kth, "/api/goi/THU-1").await;
    assert_eq!(d["bang"][0]["yc"]["nguoi"], "Cao Văn Sơn");

    // Chốt: chỉ trưởng phòng; chốt rồi thì không sửa bảng được.
    m.chuyen(hs1, "THU-1", "doc_yeu_cau", "cho_quyet_dinh", "", 403)
        .await;
    m.chuyen(tp, "THU-1", "doc_yeu_cau", "cho_quyet_dinh", "", 204)
        .await;
    m.chuyen(tp, "THU-1", "doc_yeu_cau", "cho_quyet_dinh", "", 409)
        .await;
    m.lam(hs1, "POST", &u("yeu-cau"), yc("khac", "C"), 409)
        .await;
    m.lam(hs1, "DELETE", &u("yeu-cau/YC-01"), Value::Null, 409)
        .await;

    m.chuyen(tp, "THU-1", "cho_quyet_dinh", "chuan_bi", "", 403)
        .await;
    m.chuyen(gd, "THU-1", "cho_quyet_dinh", "chuan_bi", "", 204)
        .await;
    // Không nhảy cóc.
    m.chuyen(gd, "THU-1", "chuan_bi", "cho_nop", "x", 422).await;

    // Còn thiếu giấy tờ thì phải ghi lý do.
    m.chuyen(hs1, "THU-1", "chuan_bi", "ra_soat", "", 422).await;
    m.chuyen(
        hs1,
        "THU-1",
        "chuan_bi",
        "ra_soat",
        "Giấy A nhận chiều nay",
        204,
    )
    .await;

    // Người gửi không tự rà soát, dù có quyền.
    let q = m.xem(hs1, &u("quy-trinh")).await;
    let trinh = q["chuyen"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["den"] == "cho_duyet")
        .unwrap();
    assert_eq!(trinh["duoc"], false);
    m.chuyen(hs1, "THU-1", "ra_soat", "cho_duyet", "x", 403)
        .await;
    let bl = json!({"ben_thu_huong": "Bên thử", "so_tien": 1000000, "ngay_hieu_luc": "2027-02-20", "ngay_het_han": "2027-07-30",
        "so_tien_chu": "Một triệu đồng", "ngay_ky": "2027-02-18", "ngay_phat_hanh": "2027-02-01", "du_cam_ket": true,
        "nguoi_ky_co_uy_quyen": true, "nop_gap_ba": false});
    m.lam(tp, "PUT", &u("bao-lanh"), bl.clone(), 409).await;
    m.chuyen(tp, "THU-1", "ra_soat", "chuan_bi", "", 422).await;
    m.chuyen(
        tp,
        "THU-1",
        "ra_soat",
        "chuan_bi",
        "Bổ sung thư bảo lãnh",
        204,
    )
    .await;
    m.lam(hs1, "PUT", &u("bao-lanh"), bl.clone(), 403).await;
    m.lam(kt, "PUT", &u("bao-lanh"), bl.clone(), 404).await;
    m.lam(tp, "PUT", &u("bao-lanh"), bl, 204).await;
    let d = m.xem(tp, "/api/goi/THU-1").await;
    assert!(
        d["ra_soat"]
            .as_array()
            .unwrap()
            .iter()
            .all(|k| k["ket_luan"] == "Đạt"),
        "{}",
        d["ra_soat"]
    );

    // Có đủ giấy tờ và đã xác nhận thì không cần lý do.
    let g = json!({"ten": "Giấy A", "cua_ai": "Công ty"});
    m.lam(hs1, "POST", "/api/giay-to", g, 201).await;
    let ds = m.xem(hs1, "/api/giay-to").await;
    let gid = ds
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["ten"] == "Giấy A")
        .unwrap()["id"]
        .clone();
    m.lam(
        hs1,
        "PUT",
        &format!("/api/giay-to/{gid}/xac-nhan"),
        Value::Null,
        204,
    )
    .await;
    m.chuyen(hs1, "THU-1", "chuan_bi", "ra_soat", "", 204).await;
    m.chuyen(tp, "THU-1", "ra_soat", "cho_duyet", "", 204).await;
    m.chuyen(tp, "THU-1", "cho_duyet", "cho_nop", "", 403).await;
    m.chuyen(gd, "THU-1", "cho_duyet", "cho_nop", "", 204).await;
    m.chuyen(tp, "THU-1", "cho_nop", "da_nop", "", 422).await;
    m.chuyen(
        tp,
        "THU-1",
        "cho_nop",
        "da_nop",
        "Nộp 9:15 ngày 27/02, mã IB01",
        204,
    )
    .await;
    m.lam(
        tp,
        "PUT",
        &u("trang-thai"),
        json!({"khoa": "YC-01", "gia_tri": "Đã gửi"}),
        409,
    )
    .await;
    m.chuyen(tp, "THU-1", "da_nop", "truot", "", 422).await;
    m.chuyen(tp, "THU-1", "da_nop", "truot", "Giá cao hơn", 204)
        .await;

    let q = m.xem(tp, &u("quy-trinh")).await;
    assert_eq!(q["buoc"], "truot");
    assert_eq!(q["chuyen"], json!([]));
    let nk = q["nhat_ky"].as_array().unwrap();
    assert_eq!(nk[0]["ghi_chu"], "Giá cao hơn");
    assert_eq!(nk[0]["ten_nguoi"], "Nguyễn Hải Yến");
    assert!(nk.iter().any(|n| {
        n["ghi_chu"]
            .as_str()
            .unwrap()
            .starts_with("Còn 1/1 yêu cầu chưa đạt")
    }));
    assert_eq!(m.xem(kth, &u("quy-trinh")).await["nhat_ky"], json!([]));

    // Bỏ người khỏi gói: mất quyền xem, việc trở về chưa giao.
    m.lam(
        tp,
        "DELETE",
        &u(&format!("thanh-vien/{kth_id}")),
        Value::Null,
        204,
    )
    .await;
    m.lam(kth, "GET", "/api/goi/THU-1", Value::Null, 404).await;
    let trong: bool = sqlx::query_scalar("select nguoi_dung_id is null from yeu_cau y join goi_thau g on g.id = y.goi_id where g.ma = 'THU-1'")
        .fetch_one(pool)
        .await
        .unwrap();
    assert!(trong);

    // Bước lạ bị chính Postgres chặn.
    assert!(
        sqlx::query("update goi_thau set buoc = 'bua'")
            .execute(pool)
            .await
            .is_err()
    );
}

async fn quan_ly_tai_khoan(m: &May, qt_mau: &str, tp: &str) {
    let moi = json!({"ten_dang_nhap": "An.Nguyen", "ho_ten": "An", "phong": "Đấu thầu", "vai_tro": "nhan_vien", "mat_khau": "mat-khau-cua-an"});
    m.lam(tp, "POST", "/api/nguoi-dung", moi.clone(), 403).await;
    m.xem(qt_mau, "/api/nguoi-dung").await;

    let vao = |e: &str, k: &str| json!({"ten_dang_nhap": e, "mat_khau": k});
    m.lam(
        "",
        "POST",
        "/api/dang-nhap",
        vao("chu.cong", "sai-mat-khau"),
        422,
    )
    .await;
    m.lam("", "POST", "/api/dang-nhap", vao("khong-co", "x"), 422)
        .await;
    let v = m
        .lam(
            "",
            "POST",
            "/api/dang-nhap",
            vao(" CHU.cong", "mat-khau-quan-tri"),
            200,
        )
        .await;
    let qt = v["ma_phien"].as_str().unwrap().to_string();

    let mut ngan = moi.clone();
    ngan["mat_khau"] = "ngan".into();
    m.lam(&qt, "POST", "/api/nguoi-dung", ngan, 422).await;
    let mut ten = moi.clone();
    ten["ten_dang_nhap"] = "yến".into();
    m.lam(&qt, "POST", "/api/nguoi-dung", ten, 422).await;
    let mut la = moi.clone();
    la["vai_tro"] = "vua".into();
    m.lam(&qt, "POST", "/api/nguoi-dung", la, 422).await;
    let an = m
        .lam(&qt, "POST", "/api/nguoi-dung", moi.clone(), 201)
        .await["id"]
        .clone();
    m.lam(&qt, "POST", "/api/nguoi-dung", moi, 409).await;

    let v = m
        .lam(
            "",
            "POST",
            "/api/dang-nhap",
            vao("an.nguyen", "mat-khau-cua-an"),
            200,
        )
        .await;
    let pan = v["ma_phien"].as_str().unwrap().to_string();
    assert_eq!(m.xem(&pan, "/api/toi").await["vai_tro"], "nhan_vien");

    // Tự đổi mật khẩu: máy khác bị thoát, máy đang dùng thì không.
    let v = m
        .lam(
            "",
            "POST",
            "/api/dang-nhap",
            vao("an.nguyen", "mat-khau-cua-an"),
            200,
        )
        .await;
    let may_khac = v["ma_phien"].as_str().unwrap().to_string();
    let doi = |cu: &str, moi: &str| json!({"cu": cu, "moi": moi});
    let u = "/api/toi/mat-khau";
    m.lam(
        "",
        "PUT",
        u,
        doi("mat-khau-cua-an", "mat-khau-moi-cua-an"),
        401,
    )
    .await;
    m.lam(&pan, "PUT", u, doi("sai", "mat-khau-moi-cua-an"), 422)
        .await;
    m.lam(&pan, "PUT", u, doi("mat-khau-cua-an", "ngan"), 422)
        .await;
    m.lam(
        &pan,
        "PUT",
        u,
        doi("mat-khau-cua-an", "mat-khau-moi-cua-an"),
        204,
    )
    .await;
    m.xem(&pan, "/api/toi").await;
    m.lam(&may_khac, "GET", "/api/toi", Value::Null, 401).await;
    m.lam(
        "",
        "POST",
        "/api/dang-nhap",
        vao("an.nguyen", "mat-khau-cua-an"),
        422,
    )
    .await;

    // Đổi vai trò có tác dụng ngay với phiên đang mở; khóa thì phiên hết ngay.
    let sua = |vt: &str, khoa: bool| json!({"phong": "Đấu thầu", "vai_tro": vt, "khoa": khoa});
    let u = format!("/api/nguoi-dung/{an}");
    m.lam(&qt, "PUT", &u, sua("truong_phong", false), 204).await;
    assert!(
        m.xem(&pan, "/api/toi").await["quyen"]
            .as_array()
            .unwrap()
            .contains(&json!("phan_cong"))
    );
    m.lam(&qt, "PUT", &u, sua("truong_phong", true), 204).await;
    m.lam(&pan, "GET", "/api/toi", Value::Null, 401).await;
    m.lam(
        "",
        "POST",
        "/api/dang-nhap",
        vao("an.nguyen", "mat-khau-moi-cua-an"),
        403,
    )
    .await;

    // Không tự khóa mình.
    let toi = m.xem(&qt, "/api/toi").await["id"].clone();
    m.lam(
        &qt,
        "PUT",
        &format!("/api/nguoi-dung/{toi}"),
        sua("quan_tri", true),
        409,
    )
    .await;
    m.lam(
        &qt,
        "PUT",
        "/api/nguoi-dung/999999",
        sua("quan_tri", false),
        404,
    )
    .await;

    // Năm lần sai thì tạm khóa, mật khẩu đúng cũng phải chờ.
    for _ in 0..5 {
        m.lam("", "POST", "/api/dang-nhap", vao("chu.cong", "sai"), 422)
            .await;
    }
    m.lam(
        "",
        "POST",
        "/api/dang-nhap",
        vao("chu.cong", "mat-khau-quan-tri"),
        403,
    )
    .await;
}
