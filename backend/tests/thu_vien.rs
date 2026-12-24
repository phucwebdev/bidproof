//! Thư viện đề phòng trên Postgres thật khi có `TEST_DATABASE_URL`. XÓA SẠCH bảng trong database đó.
mod chung;

use serde_json::{Value, json};

use chung::{MA, THU, docx, dung};

#[tokio::test]
async fn cat_san_roi_lay_ra_thay() {
    let Some((m, pool, phien)) = dung().await else {
        return;
    };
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
    for (loai, nd, giay) in [
        ("han", "Chứng nhận còn hạn", "Chứng nhận quản lý chất lượng"),
        ("khac", "Kế hoạch số hóa tài liệu", "Kế hoạch triển khai"),
    ] {
        let y = json!({"loai": loai, "noi_dung": nd, "trang": 5, "phong": "Kỹ thuật", "giay_to": giay, "truoc_dong_thau": 7});
        m.lam(tp, "POST", &u("yeu-cau"), y, 201).await;
    }
    for yc in ["YC-01", "YC-02"] {
        let g = json!({"nguoi_dung_id": id("caovanson")});
        m.lam(tp, "PUT", &u(&format!("yeu-cau/{yc}/phu-trach")), g, 204)
            .await;
    }
    m.lam(
        tp,
        "POST",
        &u("thanh-vien"),
        json!({"nguoi_dung_id": id("phanminhtu")}),
        204,
    )
    .await;

    // Chứng nhận đang nộp hết hạn trước ngày đóng thầu.
    let cn = |han: &str| {
        docx(&[
            "Chứng nhận quản lý chất lượng",
            &format!("Có giá trị đến ngày {han}"),
        ])
    };
    m.tai(kth, "YC-01", "cu.docx", &cn("01/01/2027"), 201).await;
    let g = m.giay(kth, "YC-01").await;
    assert_eq!(g["trang_thai"], "con_nghi_van");
    assert_eq!(g["du_phong"], json!([]));

    // Cất bản dự phòng.
    let moi = |loai: &str, giay: &str, them: Value| {
        let mut v = json!({"loai": loai, "giay_to": giay});
        v.as_object_mut()
            .unwrap()
            .extend(them.as_object().unwrap().clone());
        v
    };
    let ten_cn = "chứng nhận quản lý  chất lượng";
    let ds = "/api/thu-vien";
    m.lam(kth, "POST", ds, moi("khac", ten_cn, json!({})), 422)
        .await;
    m.lam(kth, "POST", ds, moi("ban_that", " ", json!({})), 422)
        .await;
    m.lam(
        kth,
        "POST",
        ds,
        moi("ban_that", ten_cn, json!({"het_han": "+12028-01-01"})),
        422,
    )
    .await;
    m.lam(
        ns,
        "POST",
        ds,
        moi("ban_that", ten_cn, json!({"goi": MA})),
        404,
    )
    .await;
    m.lam(
        kth,
        "POST",
        ds,
        moi("can_xin", ten_cn, json!({"nguoi_dung_id": id("dangthuha")})),
        403,
    )
    .await;
    m.lam(
        tp,
        "POST",
        ds,
        moi(
            "can_xin",
            ten_cn,
            json!({"goi": MA, "nguoi_dung_id": id("tangocanh")}),
        ),
        422,
    )
    .await;
    let v = moi(
        "ban_that",
        ten_cn,
        json!({"het_han": "2028-06-01", "dung_khi": "Bản cũ hết hạn"}),
    );
    let that = m.lam(kth, "POST", ds, v, 201).await["id"].as_i64().unwrap();
    let thay = u("yeu-cau/YC-01/thay");
    m.lam(kth, "POST", &thay, json!({"thu_vien_id": that}), 409)
        .await;
    let tep = |i: i64| format!("/api/thu-vien/{i}/tep");
    let tai = |ai, i: i64, than: Vec<u8>| {
        let url = format!("{}?ten=moi.docx", tep(i));
        let m = &m;
        async move { m.tho(ai, "POST", &url, "", than).await.0 }
    };
    assert_eq!(tai(kth, that, b"MZ".to_vec()).await, 422);
    assert_eq!(tai(tp, that, cn("01/06/2028")).await, 403);
    assert_eq!(tai(ns, that, cn("01/06/2028")).await, 404);
    assert_eq!(tai(kth, that, cn("01/06/2028")).await, 204);
    assert_eq!(m.tho(kth, "GET", &tep(that), "", vec![]).await.0, 200);
    assert_eq!(m.tho(ns, "GET", &tep(that), "", vec![]).await.0, 404);

    // Gợi ý đúng giấy tờ; người khác việc không lấy được.
    let g = m.giay(kth, "YC-01").await;
    assert_eq!(
        (&g["du_phong"][0]["id"], &g["du_phong"][0]["dung_duoc"]),
        (&json!(that), &json!(true))
    );
    assert_eq!(m.giay(kth, "YC-02").await["du_phong"], json!([]));
    m.lam(tp, "POST", &thay, json!({"thu_vien_id": that}), 403)
        .await;
    m.lam(ns, "POST", &thay, json!({"thu_vien_id": that}), 404)
        .await;
    m.lam(
        kth,
        "POST",
        &u("yeu-cau/YC-02/thay"),
        json!({"thu_vien_id": that}),
        422,
    )
    .await;

    // Lấy ra thì thành lần nộp mới, máy soi lại, vẫn phải kiểm số và duyệt.
    let lan = m
        .lam(kth, "POST", &thay, json!({"thu_vien_id": that}), 201)
        .await;
    assert_eq!(lan["lan_nop"], 2);
    let g = m.giay(kth, "YC-01").await;
    assert_eq!(g["so_lieu"]["het_han"], "2028-06-01");
    assert_eq!(g["trang_thai"], "con_nghi_van", "số chưa kiểm");
    assert!(
        g["nghi_van"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["muc"] != "do"),
        "{g:#}"
    );
    let sl = format!("/api/tep/{}/so-lieu", lan["id"]);
    m.lam(kth, "PUT", &sl, json!({"het_han": "2028-06-01"}), 204)
        .await;
    assert_eq!(m.giay(kth, "YC-01").await["trang_thai"], "cho_duyet");
    m.lam(
        tp,
        "PUT",
        &u("yeu-cau/YC-01/duyet"),
        json!({"tep_id": lan["id"], "dat": true}),
        204,
    )
    .await;

    // Bản hết hạn trước ngày đóng thầu thì không cho lấy ra.
    let v = moi("ban_that", ten_cn, json!({"het_han": "2027-01-18"}));
    let ngan = m.lam(kth, "POST", ds, v, 201).await["id"].as_i64().unwrap();
    assert_eq!(tai(kth, ngan, cn("18/01/2027")).await, 204);
    m.lam(kth, "POST", &thay, json!({"thu_vien_id": ngan}), 409)
        .await;

    // Bản soạn: chưa duyệt thì chưa dùng được; trả lại, tải lại, duyệt.
    let v = moi("ban_soan", "Kế hoạch triển khai", json!({"goi": MA}));
    let soan = m.lam(kth, "POST", ds, v, 201).await["id"].as_i64().unwrap();
    assert_eq!(tai(kth, soan, docx(&["Kế hoạch"])).await, 204);
    let thay2 = u("yeu-cau/YC-02/thay");
    m.lam(kth, "POST", &thay2, json!({"thu_vien_id": soan}), 409)
        .await;
    let ban = |v: &Value, i: i64| {
        v["ban"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["id"] == i)
            .cloned()
    };
    let xem = format!("/api/thu-vien?goi={MA}");
    let b = ban(&m.lam(tp, "GET", &xem, Value::Null, 200).await, soan).unwrap();
    assert_eq!(
        (&b["trang_thai"], &b["duyet_duoc"]),
        (&json!("cho_duyet"), &json!(true))
    );
    let bam = b["ma_bam"].clone();
    let dy = format!("/api/thu-vien/{soan}/duyet");
    m.lam(kth, "PUT", &dy, json!({"ma_bam": bam, "dat": true}), 403)
        .await;
    m.lam(tp, "PUT", &dy, json!({"ma_bam": bam, "dat": false}), 422)
        .await;
    m.lam(
        tp,
        "PUT",
        &dy,
        json!({"ma_bam": bam, "dat": false, "ghi_chu": "Thiếu tiến độ"}),
        204,
    )
    .await;
    m.lam(kth, "POST", &thay2, json!({"thu_vien_id": soan}), 409)
        .await;
    assert_eq!(tai(kth, soan, docx(&["Kế hoạch có tiến độ"])).await, 204);
    m.lam(tp, "PUT", &dy, json!({"ma_bam": bam, "dat": true}), 409)
        .await;

    // Chủ dự án duyệt bản của gói mình, không duyệt bản chung.
    let b = ban(&m.lam(tp, "GET", &xem, Value::Null, 200).await, soan).unwrap();
    let dat = json!({"ma_bam": b["ma_bam"], "dat": true});
    m.lam(hs, "PUT", &dy, dat.clone(), 403).await;
    let cda = u(&format!("thanh-vien/{}/chu-du-an", id("phanminhtu")));
    m.lam(tp, "PUT", &cda, json!({"co": true}), 204).await;
    let chung = m.lam(hs, "GET", &xem, Value::Null, 200).await;
    let bam_that = ban(&chung, that).unwrap()["ma_bam"].clone();
    m.lam(
        hs,
        "PUT",
        &format!("/api/thu-vien/{that}/duyet"),
        json!({"ma_bam": bam_that, "dat": true}),
        403,
    )
    .await;
    m.lam(hs, "PUT", &dy, dat, 204).await;
    m.lam(kth, "POST", &thay2, json!({"thu_vien_id": soan}), 201)
        .await;
    assert_eq!(m.giay(kth, "YC-02").await["tep"]["lan_nop"], 1);

    // Giấy cần xin: giao cho người trong gói, có tệp rồi thì thành bản thật.
    m.lam(
        tp,
        "POST",
        &u("thanh-vien"),
        json!({"nguoi_dung_id": id("dangthuha")}),
        204,
    )
    .await;
    let v = moi(
        "can_xin",
        "Thư bảo lãnh dự thầu",
        json!({"goi": MA, "nguoi_dung_id": id("dangthuha"), "han": "2027-01-10"}),
    );
    let xin = m.lam(tp, "POST", ds, v, 201).await["id"].as_i64().unwrap();
    let b = ban(&m.lam(kt, "GET", ds, Value::Null, 200).await, xin).unwrap();
    assert_eq!(
        (&b["trang_thai"], &b["phong"], &b["cua_toi"]),
        (&json!("can_xin"), &json!("Kế toán"), &json!(true))
    );
    assert_eq!(tai(kt, xin, THU.to_vec()).await, 204);
    let b = ban(&m.lam(kt, "GET", ds, Value::Null, 200).await, xin).unwrap();
    assert_eq!(
        (&b["loai"], &b["trang_thai"]),
        (&json!("ban_that"), &json!("san_sang"))
    );
    let nguoi_ngoai = m.lam(ns, "GET", ds, Value::Null, 200).await;
    assert_eq!(nguoi_ngoai["ban"], json!([]));

    // Xóa khỏi thư viện thì lần đã nộp vẫn còn tệp.
    m.lam(
        kt,
        "DELETE",
        &format!("/api/thu-vien/{that}"),
        Value::Null,
        404,
    )
    .await;
    m.lam(
        kth,
        "DELETE",
        &format!("/api/thu-vien/{that}"),
        Value::Null,
        204,
    )
    .await;
    let (ma, _, tep_cu) = m
        .tho(kth, "GET", &format!("/api/tep/{}", lan["id"]), "", vec![])
        .await;
    assert_eq!((ma, tep_cu), (200, cn("01/06/2028")));

    // Đã gửi rà soát thì không thay nữa.
    sqlx::query("update goi_thau set buoc = 'ra_soat' where ma = $1")
        .bind(MA)
        .execute(&pool)
        .await
        .unwrap();
    m.lam(kth, "POST", &thay2, json!({"thu_vien_id": soan}), 409)
        .await;
}
