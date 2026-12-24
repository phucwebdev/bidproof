//! Tham mưu: phép tính thuần, rồi API trên Postgres thật khi có `TEST_DATABASE_URL`. XÓA SẠCH bảng trong đó.
mod chung;

use std::collections::HashSet;

use bidproof::kho::Kho;
use bidproof::quy_tac::tham_muu::{self as qt, GoiCongKhai, GoiXet, KhoCongKhai, RONG_RAI};
use bidproof::tham_muu::{mau, nap_csv, nap_mau, tinh_tham_muu};
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::AppState;
use chrono::NaiveDate;
use serde_json::{Value, json};

use chung::dung;

const GOI: &str = "MAU-2027-014";
const TY: i64 = 1_000_000_000;

fn ngay(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn xet() -> GoiXet {
    GoiXet {
        ben_moi_thau: "Sở A".into(),
        tinh: "Huế".into(),
        loai_viec: "Số hóa".into(),
        hinh_thuc: RONG_RAI.into(),
        gia_goi: 10 * TY,
        ngay_dong_thau: ngay("2027-01-19"),
    }
}

fn goi(ma: usize, gia: i64, giam: f64, nha_thau: &str) -> GoiCongKhai {
    GoiCongKhai {
        ma: format!("G{ma:03}"),
        ten: "Số hóa".into(),
        ben_moi_thau: "Sở B".into(),
        tinh: "Hà Nội".into(),
        loai_viec: "Số hóa".into(),
        hinh_thuc: RONG_RAI.into(),
        gia_goi: gia,
        gia_trung: Some((gia as f64 * (1.0 - giam)).round() as i64),
        ngay_dang: ngay("2026-01-01"),
        so_nha_thau: Some(1),
        huy: false,
        nguon: "thử".into(),
        nha_thau: vec![nha_thau.into()],
    }
}

fn khong() -> HashSet<String> {
    HashSet::new()
}

#[test]
fn khong_tron_chi_dinh_thau_vao_dau_thau() {
    let mut ds: Vec<_> = (0..10).map(|i| goi(i, 10 * TY, 0.05, "X")).collect();
    for i in 10..60 {
        let mut g = goi(i, 10 * TY, 0.0, "X");
        g.hinh_thuc = "Chỉ định thầu rút gọn".into();
        ds.push(g);
    }
    let t = qt::tuong_tu(&xet(), &ds, &khong());
    assert_eq!((t.so_tinh, t.noi_rong.len()), (10, 0));
    assert!((t.giua.unwrap() - 0.05).abs() < 1e-9);
    // Kể cả khi thiếu gói và phải nới hết mức.
    let t = qt::tuong_tu(&xet(), &ds[8..], &khong());
    assert_eq!(t.so_tinh, 2);
    assert!(t.p10.is_none(), "hai gói thì chưa nói được khoảng");
}

#[test]
fn it_goi_thi_noi_va_noi_ro() {
    let mut ds: Vec<_> = (0..4).map(|i| goi(i, 10 * TY, 0.02, "X")).collect();
    ds.push(goi(4, 30 * TY, 0.1, "X"));
    let mut gan = goi(5, 10 * TY, 0.1, "X");
    gan.loai_viec = "Chỉnh lý và số hóa".into();
    ds.push(gan);
    let mut huy = goi(6, 10 * TY, 0.9, "X");
    huy.huy = true;
    ds.push(huy);
    ds.push(goi(7, 100 * TY, 0.9, "X"));
    let t = qt::tuong_tu(&xet(), &ds, &khong());
    assert_eq!(
        t.noi_rong,
        ["Giá từ một phần tư đến gấp bốn", "Thêm loại việc gần"]
    );
    assert_eq!(t.so_tinh, 6);
    // Bỏ một gói: vẫn hiện nhưng không tính.
    let t = qt::tuong_tu(&xet(), &ds, &HashSet::from(["G004".to_string()]));
    assert_eq!((t.ds.len(), t.so_tinh), (6, 5));
    // Tên gói không cho biết loại việc thì không đoán.
    let la = GoiXet {
        loai_viec: qt::loai_viec("Mua sắm bàn ghế").into(),
        ..xet()
    };
    let t = qt::tuong_tu(&la, &ds, &khong());
    assert!(t.ds.is_empty() && t.giua.is_none());
}

#[test]
fn loai_viec_theo_ten() {
    for (ten, mong) in [
        ("Số hoá hồ sơ", "Số hóa"),
        ("CHỈNH LÝ tài liệu", "Chỉnh lý"),
        ("Chỉnh lý, số hóa tài liệu", "Chỉnh lý và số hóa"),
        ("Phần mềm và số hóa", "Phần mềm và số hóa"),
        ("Xây trường học", ""),
    ] {
        assert_eq!(qt::loai_viec(ten), mong, "{ten}");
    }
}

#[test]
fn doi_thu_uu_tien_cung_ben_va_khong_lay_goi_sau_ngay_dong() {
    let mut quen = goi(1, 10 * TY, 0.01, "Quen Bên");
    quen.ben_moi_thau = "SỞ  A".into();
    let mut sau = goi(9, 10 * TY, 0.01, "Đến Sau");
    sau.ngay_dang = ngay("2027-02-01");
    let mut khac_nghe = goi(11, 10 * TY, 0.01, "Bán Kệ");
    khac_nghe.ben_moi_thau = "Sở A".into();
    khac_nghe.loai_viec = String::new();
    let ten_chung = goi(12, 10 * TY, 0.01, "Liên danh Số hóa");
    let mut ds = vec![quen, sau, khac_nghe, ten_chung];
    ds.extend((2..8).map(|i| goi(i, 10 * TY, 0.01, "Nhiều Gói")));
    let mut lien_danh = goi(10, 10 * TY, 0.01, "Mình");
    lien_danh.nha_thau.push("Bạn Cũ".into());
    ds.push(lien_danh);
    let mut k = KhoCongKhai {
        goi: ds,
        ..Default::default()
    };
    k.nha_thau = serde_json::from_value(
        json!([{"ten": "Mình", "tinh": "", "chung_nhan": [], "la_minh": true, "nguon": ""}]),
    )
    .unwrap();
    k.danh_dau.insert("Chưa Trúng".into(), "doi_thu".into());
    let hs = qt::HoSoXet {
        bang: &[],
        du_tru: &[],
        du_phong: 0,
    };
    let kq = qt::tham_muu(xet(), &k, &hs, &khong());
    let ten: Vec<&str> = kq.doi_thu.ds.iter().map(|n| n.ten.as_str()).collect();
    assert_eq!(ten, ["Quen Bên", "Nhiều Gói", "Bạn Cũ", "Chưa Trúng"]);
    assert_eq!(kq.doi_thu.ds[0].cung_ben, 1);
    assert!(kq.doi_thu.ds[2].tung_lien_danh);
    assert_eq!(kq.doi_thu.minh.unwrap().so_goi, 1);
    // Đối thủ không nằm trong danh sách đối tác.
    let dt: Vec<&str> = kq
        .doi_tac
        .ung_vien
        .iter()
        .map(|u| u.nha_thau.ten.as_str())
        .collect();
    assert_eq!(dt, ["Bạn Cũ"]);
}

fn gan(a: &Value, b: f64) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{a} không phải số"));
    assert!((a - b).abs() < 2.0, "{a} khác {b}");
}

#[test]
fn phuong_an_cua_goi_mau() {
    let st = AppState::moi(Kho::bo_nho(), tao_dich_vu(None).unwrap());
    let dl = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(st.kho.nap(GOI))
        .unwrap()
        .unwrap();
    let chay = |k: &KhoCongKhai| {
        serde_json::to_value(tinh_tham_muu(&st, &dl, k, false, RONG_RAI, &khong())).unwrap()
    };
    let mut k = mau();
    let v = chay(&k);
    // Xác nhận thuế (YC-05) đang thiếu nhưng liên danh không bù được.
    let thieu = v["doi_tac"]["thieu"].as_array().unwrap();
    assert!(!thieu.is_empty() && thieu.iter().all(|t| t["ma"] != "YC-05"));
    let pa = &v["doi_tac"]["phuong_an"];
    // Dự trù 8.375,4 triệu của gói 9,6 tỷ.
    gan(&pa[0]["chi_phi"], 8_375_400_000.0);
    gan(&pa[0]["con_lai"][0], 1_224_600_000.0);
    // Liên danh: mình nhận 58%, không chịu 2,4 triệu trang biên mục giá 1.450 đồng, dự phòng 8%.
    let minh = 8_375_400_000.0 - 2_400_000.0 * 1450.0 * 1.08;
    gan(&pa[1]["chi_phi"], minh);
    gan(&pa[1]["con_lai"][0], 9.6e9 * 0.58 - minh);
    // Thuê ngoài: 1.520 thay cho 1.450 đồng mỗi trang.
    gan(
        &pa[2]["chi_phi"],
        8_375_400_000.0 + 2_400_000.0 * 70.0 * 1.08,
    );

    // Báo giá hết hạn trước ngày đóng thầu, hoặc thiếu giá, thì không ra tổng.
    k.phuong_an[2].hieu_luc_den = Some(ngay("2027-01-10"));
    k.phuong_an[1].ty_le = None;
    let v = chay(&k);
    let pa = &v["doi_tac"]["phuong_an"];
    assert_eq!(pa[1]["chi_phi"], Value::Null);
    assert_eq!(pa[1]["vuong"], json!(["Chưa có tỷ lệ chia"]));
    assert_eq!(pa[2]["chi_phi"], Value::Null);
    assert_eq!(pa[2]["con_lai"][0], Value::Null);
}

#[test]
fn ben_moi_thau_chi_neu_diem_can_hoi() {
    let mut ds: Vec<_> = (0..3).map(|i| goi(i, TY, 0.01, "X")).collect();
    for g in &mut ds {
        g.ben_moi_thau = "Sở A".into();
    }
    let ma = |x: &GoiXet, ds: &[GoiCongKhai]| -> Vec<&'static str> {
        qt::ben_moi_thau(x, ds)
            .van_de
            .iter()
            .map(|v| v.ma)
            .collect()
    };
    assert_eq!(ma(&xet(), &ds), ["it_nha_thau", "tap_trung"]);
    assert!(ma(&xet(), &ds[..2]).is_empty(), "hai gói thì chưa nói gì");
    let tv = GoiXet {
        ben_moi_thau: "Công ty TNHH Tư vấn C".into(),
        ..xet()
    };
    assert_eq!(ma(&tv, &ds), ["tu_van", "chua_co"]);
}

#[tokio::test]
async fn api_tren_postgres() {
    let Some((m, pool, phien)) = dung().await else {
        return;
    };
    sqlx::query("truncate goi_cong_khai, nha_thau, lien_he restart identity cascade")
        .execute(&pool)
        .await
        .unwrap();
    assert!(nap_mau(&pool).await.unwrap());
    assert!(!nap_mau(&pool).await.unwrap(), "lần hai phải bỏ qua");
    let p = |t: &str| phien[t].0.as_str();
    let (tp, hs, kt, kth, qtri) = (
        p("nguyenhaiyen"),
        p("phanminhtu"),
        p("dangthuha"),
        p("caovanson"),
        p("quantri"),
    );
    let u = |d: &str| format!("/api/goi/{GOI}/{d}");
    let xem = u("tham-muu?sua_doi=true");

    // Postgres và bộ nhớ ra cùng kết quả.
    let v = m.lam(tp, "GET", &xem, Value::Null, 200).await;
    let st = AppState::moi(Kho::bo_nho(), tao_dich_vu(None).unwrap());
    let dl = st.kho.nap(GOI).await.unwrap().unwrap();
    let b = serde_json::to_value(tinh_tham_muu(
        &st,
        &dl,
        &mau().loc("Số hóa", &dl.ho_so.goi.ben_moi_thau),
        true,
        RONG_RAI,
        &khong(),
    ))
    .unwrap();
    // Đi qua chữ như câu trả lời thật, vì đọc JSON có thể lệch số lẻ cuối.
    let b: Value = serde_json::from_str(&b.to_string()).unwrap();
    for k in ["goi", "den_ngay", "doi_thu", "tuong_tu", "doi_tac", "ben"] {
        assert!(v[k] == b[k], "{k} khác nhau giữa Postgres và bộ nhớ");
    }
    assert_eq!(v["lien_he"].as_array().unwrap().len(), 2);

    // Mỗi vai trò chỉ thấy phần của mình.
    let a = m.lam(hs, "GET", &xem, Value::Null, 200).await;
    assert!(a["doi_tac"].is_null() && !a["doi_thu"].is_null());
    let a = m.lam(kth, "GET", &xem, Value::Null, 200).await;
    assert!(a["doi_tac"].is_null() && a["doi_thu"].is_null());
    assert_eq!((&a["lien_he"], &a["sua"]), (&json!([]), &json!(false)));
    m.lam(qtri, "GET", &xem, Value::Null, 404).await;
    m.lam(tp, "GET", &u("tham-muu?hinh_thuc=la"), Value::Null, 422)
        .await;

    // Đánh dấu.
    let dau = |ten: &str, vai: Value| json!({"ten": ten, "vai": vai});
    let url = u("danh-dau");
    m.lam(kth, "PUT", &url, dau("X", json!("doi_thu")), 403)
        .await;
    m.lam(hs, "PUT", &url, dau("Công ty mình", json!("doi_thu")), 422)
        .await;
    m.lam(hs, "PUT", &url, dau("Công ty Mẫu B", json!("la")), 422)
        .await;
    // B đang là bên liên danh trong một phương án.
    m.lam(hs, "PUT", &url, dau("Công ty Mẫu B", json!("doi_thu")), 409)
        .await;
    m.lam(hs, "PUT", &url, dau("Công ty Mẫu C", json!("doi_thu")), 204)
        .await;
    let v = m.lam(tp, "GET", &xem, Value::Null, 200).await;
    let dt = v["doi_tac"]["ung_vien"].as_array().unwrap();
    assert!(dt.iter().all(|n| n["ten"] != "Công ty Mẫu C"));

    // Phương án.
    let bm = "Nhân công biên mục, nhập liệu";
    let pa = |t: &str, tl: Value, viec: Value| json!({"doi_tac": t, "ty_le": tl, "viec": viec, "hieu_luc_den": "2027-03-01"});
    let ld = u("phuong-an/lien_danh");
    let viec = || json!({bm: null});
    m.lam(hs, "PUT", &ld, pa("Công ty Mẫu E", json!(40), viec()), 403)
        .await;
    m.lam(kt, "PUT", &ld, pa("Công ty Mẫu C", json!(40), viec()), 409)
        .await;
    m.lam(kt, "PUT", &ld, pa("Công ty Mẫu E", json!(100), viec()), 422)
        .await;
    m.lam(
        kt,
        "PUT",
        &ld,
        pa("Công ty Mẫu E", json!(40), json!({"La": null})),
        422,
    )
    .await;
    m.lam(kt, "PUT", &ld, pa("Công ty Mẫu E", json!(40), viec()), 204)
        .await;
    m.lam(kt, "PUT", &u("phuong-an/lien_danh/chon"), Value::Null, 204)
        .await;
    m.lam(
        kt,
        "PUT",
        &u("phuong-an/thue_ngoai"),
        pa("Công ty Mẫu D", Value::Null, viec()),
        204,
    )
    .await;
    let v = m.lam(tp, "GET", &xem, Value::Null, 200).await;
    let ds = &v["doi_tac"]["phuong_an"];
    assert_eq!(
        (&ds[0]["chon"], &ds[1]["chon"], &ds[1]["doi_tac"]),
        (&json!(false), &json!(true), &json!("Công ty Mẫu E"))
    );
    assert_eq!(
        ds[2]["vuong"],
        json!(["Thiếu đơn giá: Nhân công biên mục, nhập liệu"])
    );

    // Liên hệ: chỉ của cơ quan, phải có nguồn.
    let lh = |dt: &str, nguon: &str| json!({"viec": "Hỏi thanh toán", "dau_moi": "Phòng Kế toán", "dien_thoai": dt, "nguon": nguon});
    let url = u("lien-he");
    m.lam(kth, "POST", &url, lh("024 3825 1234", "Trang web"), 403)
        .await;
    for so in ["0912 345 678", "+84 912345678", "gọi sau", ""] {
        m.lam(hs, "POST", &url, lh(so, "Trang web"), 422).await;
    }
    m.lam(hs, "POST", &url, lh("024 3825 1234", ""), 422).await;
    let id = m
        .lam(hs, "POST", &url, lh("+84 24 3825 1234", "Trang web"), 201)
        .await["id"]
        .clone();
    m.lam(hs, "DELETE", &u(&format!("lien-he/{id}")), Value::Null, 204)
        .await;
    m.lam(hs, "DELETE", &u(&format!("lien-he/{id}")), Value::Null, 404)
        .await;

    // Nạp CSV hai lần ra cùng số dòng, và gói thật không lẫn vào gói mẫu.
    let d = std::env::temp_dir().join(format!("bidproof-tham-muu-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let ghi = |ten: &str, chu: &str| std::fs::write(d.join(ten), chu).unwrap();
    ghi(
        "goi_thau.csv",
        "\u{feff}ma_goi,ten,ben_moi_thau,tinh,loai_viec,hinh_thuc,gia_goi,ngay_dang,so_nha_thau,trang_thai,ma_nguon\n\
         T1,\"Số hóa, đợt 1\",Trung tâm Lưu trữ Mẫu,Huế,Số hóa,Đấu thầu rộng rãi,9600000000,2026-05-01,2,Có kết quả,N1\n\
         T2,Số hóa,Sở Z,Huế,Số hóa,Đấu thầu rộng rãi,,2026-05-01,,Có kết quả,N1\n\
         T3,Số hóa,Sở Z,Huế,Số hóa,Đấu thầu rộng rãi,5000000000,2026-06-01,,Hủy thầu,N1\n",
    );
    ghi(
        "du_thau.csv",
        "ma_dt,ma_goi,ma_dn,ten_nha_thau,gia_trung,ket_qua\n\
         D1,T1,,LIÊN DANH P - Q,9000000000,Trúng\nD2,T1,,Bên trượt,,Trượt\n",
    );
    ghi(
        "thanh_vien.csv",
        "ma_dt,ten_thanh_vien,ma_dn\nD1,Công ty P,\nD1,Công ty Q,\n",
    );
    for _ in 0..2 {
        let kq = nap_csv(&pool, &d).await.unwrap();
        assert_eq!((kq.goi, kq.bo_qua), (2, 1));
    }
    std::fs::remove_dir_all(&d).unwrap();
    let (goi, nt): (i64, i64) = sqlx::query_as(
        "select count(distinct g.id), count(n.ten) from goi_cong_khai g \
         left join goi_cong_khai_nha_thau n on n.goi_id = g.id where not g.mau",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((goi, nt), (2, 2));
    let sau = m.lam(tp, "GET", &xem, Value::Null, 200).await;
    assert_eq!(sau["ben"], v["ben"]);
}
