//! Nộp, soi, trả lời, duyệt trên Postgres thật khi có `TEST_DATABASE_URL`. XÓA SẠCH bảng trong database đó.
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use bidproof::kho::{self, Kho};
use bidproof::nguoi_dung;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::{AppState, app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const MA: &str = "NOP-1";
const THU: &[u8] = include_bytes!("du_lieu/thu-bao-lanh.pdf");
const BAN_QUET: &[u8] = include_bytes!("du_lieu/ban-quet.pdf");

struct May(Router);

impl May {
    async fn tho(
        &self,
        ai: &str,
        method: &str,
        url: &str,
        loai: &str,
        than: Vec<u8>,
    ) -> (u16, header::HeaderMap, Vec<u8>) {
        let req = Request::builder()
            .method(method)
            .uri(url)
            .header(header::AUTHORIZATION, format!("Bearer {ai}"))
            .header(header::CONTENT_TYPE, loai)
            .body(Body::from(than))
            .unwrap();
        let r = self.0.clone().oneshot(req).await.unwrap();
        let (ma, h) = (r.status().as_u16(), r.headers().clone());
        let b = r.into_body().collect().await.unwrap().to_bytes().to_vec();
        (ma, h, b)
    }

    async fn lam(&self, ai: &str, method: &str, url: &str, body: Value, mong: u16) -> Value {
        let (ma, _, b) = self
            .tho(
                ai,
                method,
                url,
                "application/json",
                body.to_string().into_bytes(),
            )
            .await;
        let v = serde_json::from_slice(&b).unwrap_or(Value::Null);
        assert_eq!(ma, mong, "{method} {url} {body}: {v}");
        v
    }

    async fn tai(&self, ai: &str, yc: &str, ten: &str, tep: &[u8], mong: u16) -> i64 {
        let url = format!("/api/goi/{MA}/yeu-cau/{yc}/tep?ten={ten}");
        let (ma, _, b) = self
            .tho(ai, "POST", &url, "application/octet-stream", tep.to_vec())
            .await;
        assert_eq!(ma, mong, "{url}: {}", String::from_utf8_lossy(&b));
        serde_json::from_slice::<Value>(&b).unwrap()["id"]
            .as_i64()
            .unwrap_or(0)
    }

    /// Đầu giấy tờ `yc`, chờ máy đọc xong tệp.
    async fn giay(&self, ai: &str, yc: &str) -> Value {
        for _ in 0..200 {
            let v = self
                .lam(ai, "GET", &format!("/api/goi/{MA}/nop"), Value::Null, 200)
                .await;
            let g = v["giay_to"]
                .as_array()
                .unwrap()
                .iter()
                .find(|g| g["ma"] == yc)
                .unwrap_or_else(|| panic!("không thấy {yc}"))
                .clone();
            if g["trang_thai"] != "dang_doc" {
                return g;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{yc}: đọc mãi không xong");
    }
}

fn nv<'a>(g: &'a Value, ma: &str) -> &'a Value {
    g["nghi_van"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["ma"] == ma)
        .unwrap_or_else(|| panic!("thiếu nghi vấn {ma}: {g:#}"))
}

fn docx(doan: &[&str]) -> Vec<u8> {
    use std::io::Write;
    let than: String = doan
        .iter()
        .map(|d| format!("<w:p><w:r><w:t>{d}</w:t></w:r></w:p>"))
        .collect();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file(
        "word/document.xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    write!(
        z,
        "<w:document xmlns:w=\"w\"><w:body>{than}</w:body></w:document>"
    )
    .unwrap();
    z.finish().unwrap().into_inner()
}

#[tokio::test]
async fn nop_soi_duyet() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = Kho::ket_noi(&url, 5).await.unwrap();
    kho::chay_migration(&pool).await.unwrap();
    sqlx::query("truncate goi_thau, giay_to, nhan_su, nguoi_dung restart identity cascade")
        .execute(&pool)
        .await
        .unwrap();
    kho::nap_mau(&pool).await.unwrap();
    nguoi_dung::nap_nguoi_mau(&pool).await.unwrap();
    let ds: Vec<(i64, String)> = sqlx::query_as("select id, ten_dang_nhap from nguoi_dung")
        .fetch_all(&pool)
        .await
        .unwrap();
    let cap: Vec<String> = ds
        .iter()
        .map(|d| format!("{0}:rieng-cua-{0}", d.1))
        .collect();
    nguoi_dung::dat_mat_khau(&pool, &cap.join(","))
        .await
        .unwrap();
    let st = AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    );
    let m = May(app(Arc::new(st)));
    let mut phien = std::collections::HashMap::new();
    for (id, ten) in &ds {
        let v = json!({"ten_dang_nhap": ten, "mat_khau": format!("rieng-cua-{ten}")});
        let v = m.lam("", "POST", "/api/dang-nhap", v, 200).await;
        phien.insert(
            ten.as_str(),
            (v["ma_phien"].as_str().unwrap().to_string(), *id),
        );
    }
    let p = |t: &str| phien[t].0.as_str();
    let id = |t: &str| phien[t].1;
    let (tp, hs, kt, kth, ns) = (
        p("nguyenhaiyen"),
        p("phanminhtu"),
        p("dangthuha"),
        p("caovanson"),
        p("tangocanh"),
    );
    let u = |d: &str| format!("/api/goi/{MA}/{d}");

    let goi = json!({"ma": MA, "ten": "Gói thử", "ben_moi_thau": "Trung tâm Lưu trữ Mẫu", "linh_vuc": "Y tế",
        "ngay_dong_thau": "2027-01-19", "bao_lanh_so_ngay": 120, "bao_lanh_so_tien": 150000000});
    m.lam(tp, "POST", "/api/goi", goi, 201).await;
    for (loai, nd, phong, giay) in [
        (
            "bao_lanh",
            "Bảo lãnh dự thầu",
            "Kế toán",
            "Thư bảo lãnh dự thầu",
        ),
        (
            "han",
            "Chứng nhận còn hạn",
            "Kỹ thuật",
            "Chứng nhận quản lý chất lượng",
        ),
        (
            "khac",
            "Thuyết minh quy trình số hóa và phương án bảo quản tài liệu",
            "Kỹ thuật",
            "Thuyết minh kỹ thuật",
        ),
    ] {
        let y = json!({"loai": loai, "noi_dung": nd, "trang": 5, "phong": phong, "giay_to": giay, "truoc_dong_thau": 7});
        m.lam(tp, "POST", &u("yeu-cau"), y, 201).await;
    }
    let giao = |ten: &str, han: Value| json!({"nguoi_dung_id": id(ten), "han_nop": han});
    let pt = |yc: &str| u(&format!("yeu-cau/{yc}/phu-trach"));
    m.lam(
        tp,
        "PUT",
        &pt("YC-01"),
        giao("dangthuha", json!("2027-01-20")),
        422,
    )
    .await;
    m.lam(
        tp,
        "PUT",
        &pt("YC-01"),
        giao("dangthuha", json!("2027-01-10")),
        204,
    )
    .await;
    m.lam(tp, "PUT", &pt("YC-01"), giao("dangthuha", Value::Null), 204)
        .await;
    m.lam(tp, "PUT", &pt("YC-02"), giao("caovanson", Value::Null), 204)
        .await;

    // Chủ dự án: chỉ trưởng phòng chọn được, và chỉ có quyền trong gói này.
    m.lam(
        tp,
        "POST",
        &u("thanh-vien"),
        json!({"nguoi_dung_id": id("phanminhtu")}),
        204,
    )
    .await;
    m.lam(hs, "PUT", &pt("YC-03"), giao("caovanson", Value::Null), 403)
        .await;
    let cda = |t: &str| u(&format!("thanh-vien/{}/chu-du-an", id(t)));
    m.lam(hs, "PUT", &cda("phanminhtu"), json!({"co": true}), 403)
        .await;
    m.lam(tp, "PUT", &cda("tangocanh"), json!({"co": true}), 404)
        .await;
    m.lam(tp, "PUT", &cda("phanminhtu"), json!({"co": true}), 204)
        .await;
    m.lam(hs, "PUT", &pt("YC-03"), giao("caovanson", Value::Null), 204)
        .await;
    m.lam(
        hs,
        "PUT",
        "/api/goi/MAU-2027-014/yeu-cau/YC-03/phu-trach",
        giao("caovanson", Value::Null),
        403,
    )
    .await;
    m.lam(hs, "PUT", &cda("caovanson"), json!({"co": true}), 403)
        .await;
    m.lam(hs, "GET", "/api/nguoi-dung", Value::Null, 200).await;
    m.lam(kth, "GET", "/api/nguoi-dung", Value::Null, 403).await;

    // Nộp: chỉ người được giao, chỉ PDF và DOCX.
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(
        (&g["trang_thai"], &g["han"]),
        (&json!("chua_nop"), &json!("2027-01-10"))
    );
    m.tai(kth, "YC-01", "a.pdf", THU, 403).await;
    m.tai(tp, "YC-01", "a.pdf", THU, 403).await;
    m.tai(ns, "YC-01", "a.pdf", THU, 404).await;
    m.tai(kt, "YC-09", "a.pdf", THU, 404).await;
    m.tai(kt, "YC-01", "a.pdf", b"MZ virus", 422).await;
    m.tai(kt, "YC-01", "", THU, 422).await;
    m.tai(kt, "YC-01", "a%2Fb.pdf", THU, 422).await;
    m.tai(
        kt,
        "YC-01",
        "to.pdf",
        &vec![b'a'; 20 * 1024 * 1024 + 1],
        422,
    )
    .await;
    let tep = m
        .tai(
            kt,
            "YC-01",
            "Th%C6%B0%20b%E1%BA%A3o%20l%C3%A3nh.pdf",
            THU,
            201,
        )
        .await;

    // Máy đọc đúng số trên thư PDF; còn việc của người.
    let g = m.giay(kt, "YC-01").await;
    let b = &g["so_lieu"]["bao_lanh"];
    assert_eq!(b["ben_thu_huong"], "Trung tâm Lưu trữ Mẫu");
    assert_eq!(b["so_tien"], 150_000_000);
    assert_eq!(b["so_tien_chu"], "Một trăm năm mươi triệu đồng");
    assert_eq!(b["ngay_ky"], "2027-01-10");
    assert_eq!(b["ngay_hieu_luc"], "2027-01-15");
    assert_eq!(b["ngay_het_han"], "2027-05-22");
    assert_eq!(g["trang_thai"], "con_nghi_van");
    assert_eq!(nv(&g, "het_han")["trang"], 1);
    assert_eq!(nv(&g, "doi_dong_thau")["muc"], "vang");
    assert_eq!(nv(&g, "nguoi_ky")["muc"], "xam");

    // Tệp gốc: người ngoài phần việc không mở được.
    let mo = format!("/api/tep/{tep}");
    let (ma, h, noi_dung) = m.tho(kt, "GET", &mo, "", vec![]).await;
    assert_eq!((ma, noi_dung.as_slice()), (200, THU));
    assert_eq!(h[header::CONTENT_TYPE], "application/pdf");
    assert_eq!(
        h[header::CONTENT_DISPOSITION],
        "inline; filename*=UTF-8''Th%C6%B0%20b%E1%BA%A3o%20l%C3%A3nh.pdf"
    );
    for ai in [kth, ns] {
        m.lam(ai, "GET", &mo, Value::Null, 404).await;
    }
    let ds = m.lam(kth, "GET", &u("nop"), Value::Null, 200).await;
    assert_eq!(
        ds["giay_to"].as_array().unwrap().len(),
        2,
        "kỹ thuật chỉ thấy phần mình"
    );

    // Sửa số sai thành đỏ, trả lời không cho qua được.
    let sl = format!("/api/tep/{tep}/so-lieu");
    let mut thu = json!({"ben_thu_huong": "Trung tâm Lưu trữ Mẫu", "so_tien": 150000000, "so_tien_chu": "Một trăm năm mươi triệu đồng",
        "ngay_ky": "2027-01-10", "ngay_hieu_luc": "2027-01-15", "ngay_het_han": "2027-05-01", "ngay_phat_hanh": "2026-12-20",
        "du_cam_ket": true, "nguoi_ky_co_uy_quyen": true, "nop_gap_ba": false});
    m.lam(kth, "PUT", &sl, json!({"bao_lanh": thu}), 403).await;
    m.lam(tp, "PUT", &sl, json!({"bao_lanh": thu}), 403).await;
    m.lam(kt, "PUT", &sl, json!({}), 422).await;
    m.lam(kt, "PUT", &sl, json!({"bao_lanh": thu}), 204).await;
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(g["trang_thai"], "con_nghi_van");
    let do_ = nv(&g, "het_han");
    assert_eq!(
        (&do_["muc"], &do_["trang"]),
        (&json!("do"), &Value::Null),
        "số đã sửa thì bỏ đoạn trích cũ"
    );
    let tl = |n: &Value| format!("/api/nghi-van/{}", n["id"]);
    m.lam(kt, "PUT", &tl(do_), json!({"tra_loi": "Không sao"}), 409)
        .await;
    let duyet = u("yeu-cau/YC-01/duyet");
    m.lam(tp, "PUT", &duyet, json!({"tep_id": tep, "dat": true}), 409)
        .await;

    // Số đúng, trả lời mức vàng thì chờ duyệt. Vàng thử cho chắc không bắt trả lời.
    thu["ngay_het_han"] = json!("2027-05-22");
    m.lam(kt, "PUT", &sl, json!({"bao_lanh": thu}), 204).await;
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(g["trang_thai"], "con_nghi_van");
    assert_eq!(nv(&g, "tang_so_tien")["can_tra_loi"], false);
    let v = nv(&g, "doi_dong_thau").clone();
    m.lam(kth, "PUT", &tl(&v), json!({"tra_loi": "x"}), 403)
        .await;
    m.lam(kt, "PUT", &tl(&v), json!({"tra_loi": " "}), 422)
        .await;
    m.lam(
        kt,
        "PUT",
        &tl(&v),
        json!({"tra_loi": "Ngân hàng gia hạn trong ngày"}),
        204,
    )
    .await;
    assert_eq!(m.giay(kt, "YC-01").await["trang_thai"], "cho_duyet");

    // Duyệt: không phải người nộp; trả lại phải có lý do và người nộp phải trả lời.
    m.lam(kt, "PUT", &duyet, json!({"tep_id": tep, "dat": true}), 403)
        .await;
    m.lam(hs, "PUT", &duyet, json!({"tep_id": tep, "dat": false}), 422)
        .await;
    m.lam(
        hs,
        "PUT",
        &duyet,
        json!({"tep_id": tep, "dat": false, "ghi_chu": "Hỏi lại ngân hàng"}),
        204,
    )
    .await;
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(g["trang_thai"], "con_nghi_van");
    m.lam(
        kt,
        "PUT",
        &tl(nv(&g, "tra_lai")),
        json!({"tra_loi": "Đã hỏi, đúng"}),
        204,
    )
    .await;
    assert_eq!(m.giay(hs, "YC-01").await["duyet_duoc"], true);
    m.lam(hs, "PUT", &duyet, json!({"tep_id": tep, "dat": true}), 204)
        .await;
    m.lam(hs, "PUT", &duyet, json!({"tep_id": tep, "dat": true}), 409)
        .await;
    m.lam(kt, "PUT", &sl, json!({"bao_lanh": thu}), 409).await;
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(g["trang_thai"], "da_duyet");
    assert_eq!(g["tep"]["ten_nguoi_duyet"], "Phan Minh Tú");
    // Duyệt xong thì bảng yêu cầu của gói đạt ngay.
    let d = m.lam(tp, "GET", "/api/goi/NOP-1", Value::Null, 200).await;
    assert_eq!(d["bang"][0]["kq"]["ket_luan"], "Đạt", "{}", d["bang"][0]);

    // Nộp lại: bản cũ còn đó, duyệt bản cũ bị từ chối.
    let moi = m.tai(kt, "YC-01", "quet.pdf", BAN_QUET, 201).await;
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(
        (&g["tep"]["lan_nop"], &g["trang_thai"]),
        (&json!(2), &json!("con_nghi_van"))
    );
    assert_eq!(g["lan_truoc"][0]["id"], tep);
    assert_eq!(nv(&g, "ban_quet")["muc"], "xam");
    assert!(g["so_lieu"]["bao_lanh"]["so_tien"].is_null());
    assert_eq!(
        g["so_lieu"]["bao_lanh"]["nop_gap_ba"], false,
        "giữ câu trả lời thuộc về công ty"
    );
    m.lam(tp, "PUT", &duyet, json!({"tep_id": tep, "dat": true}), 409)
        .await;
    m.lam(tp, "PUT", &duyet, json!({"tep_id": moi, "dat": true}), 409)
        .await;

    // PDF hỏng: báo cho người xem, không làm dừng việc đọc tệp sau.
    m.tai(kt, "YC-01", "hong.pdf", b"%PDF-1.7\nhong het", 201)
        .await;
    let g = m.giay(kt, "YC-01").await;
    assert_eq!(g["tep"]["trang_thai"], "loi");
    assert_eq!(nv(&g, "ban_quet")["muc"], "xam");

    // Chứng nhận DOCX: hạn đọc được, sửa thành không thời hạn thì hết nghi vấn.
    let cn = docx(&[
        "Chứng nhận quản lý chất lượng",
        "Có giá trị đến ngày 01/01/2027",
    ]);
    let t2 = m.tai(kth, "YC-02", "cn.docx", &cn, 201).await;
    let g = m.giay(kth, "YC-02").await;
    assert_eq!(nv(&g, "con_han")["muc"], "do");
    assert_eq!(g["tep"]["so_trang"], Value::Null);
    let sl2 = format!("/api/tep/{t2}/so-lieu");
    m.lam(
        kth,
        "PUT",
        &sl2,
        json!({"het_han": "2028-01-01", "khong_thoi_han": true}),
        422,
    )
    .await;
    m.lam(kth, "PUT", &sl2, json!({"het_han": "+12028-01-01"}), 422)
        .await;
    m.lam(kth, "PUT", &sl2, json!({"khong_thoi_han": true}), 204)
        .await;
    assert_eq!(m.giay(kth, "YC-02").await["trang_thai"], "cho_duyet");
    m.lam(
        tp,
        "PUT",
        &u("yeu-cau/YC-02/duyet"),
        json!({"tep_id": t2, "dat": true}),
        204,
    )
    .await;
    let kho: (bool, String) = sqlx::query_as("select da_xem, ten from giay_to where tep_id = $1")
        .bind(t2)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(kho, (true, "Chứng nhận quản lý chất lượng".into()));
    // Rút lại sau khi duyệt thì giấy trong kho cũng thôi được coi là đã xác nhận.
    m.lam(
        tp,
        "PUT",
        &u("yeu-cau/YC-02/duyet"),
        json!({"tep_id": t2, "dat": false, "ghi_chu": "Sai bản"}),
        204,
    )
    .await;
    let con: bool = sqlx::query_scalar("select da_xem from giay_to where tep_id = $1")
        .bind(t2)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!con);

    // Thuyết minh viết tay cho gói khác.
    m.tai(
        kth,
        "YC-03",
        "tm.docx",
        &docx(&["Thuyết minh quy trình số hóa cho Sở Y tế"]),
        201,
    )
    .await;
    let g = m.giay(kth, "YC-03").await;
    assert_eq!(nv(&g, "ben_moi_thau")["muc"], "xam");
    assert_eq!(nv(&g, "phan_1")["muc"], "dat");
    assert_eq!(g["so_lieu"], Value::Null);

    // Hồ sơ mời thầu và yêu cầu đã có tệp.
    let hsmt = format!("/api/goi/{MA}/tep?ten=hsmt.pdf");
    assert_eq!(m.tho(kth, "POST", &hsmt, "", THU.to_vec()).await.0, 403);
    assert_eq!(m.tho(hs, "POST", &hsmt, "", THU.to_vec()).await.0, 201);
    let ds = m.lam(kth, "GET", &u("nop"), Value::Null, 200).await;
    assert_eq!(ds["ho_so_moi_thau"][0]["ten"], "hsmt.pdf");
    m.lam(tp, "DELETE", &u("yeu-cau/YC-03"), Value::Null, 409)
        .await;

    // Đã gửi rà soát thì không nộp hay duyệt nữa.
    sqlx::query("update goi_thau set buoc = 'ra_soat' where ma = $1")
        .bind(MA)
        .execute(&pool)
        .await
        .unwrap();
    m.tai(kth, "YC-03", "tm.docx", &docx(&["x"]), 409).await;
    m.lam(
        tp,
        "PUT",
        &u("yeu-cau/YC-02/duyet"),
        json!({"tep_id": t2, "dat": true}),
        409,
    )
    .await;
}
