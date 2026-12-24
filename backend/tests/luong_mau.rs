//! Dữ liệu mẫu đủ mọi trạng thái, và mỗi vai trò chỉ thấy phần của mình.
//! Cần `TEST_DATABASE_URL`. XÓA SẠCH bảng trong database đó.
mod chung;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use bidproof::kho::Kho;
use bidproof::luong_mau;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::AppState;
use serde_json::Value;

use chung::dung;

const GOI: &str = "MAU-2027-014";

#[tokio::test]
async fn moi_vai_tro_thay_dung_phan_minh() {
    let Some((m, pool, phien)) = dung().await else {
        return;
    };
    let st = Arc::new(AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    ));
    assert!(luong_mau::nap(st.clone(), &pool).await.unwrap());
    assert!(
        !luong_mau::nap(st, &pool).await.unwrap(),
        "nạp lại thì bỏ qua"
    );

    let p = |t: &str| phien[t].0.as_str();
    let nop = format!("/api/goi/{GOI}/nop");
    let v = m
        .lam(p("nguyenhaiyen"), "GET", &nop, Value::Null, 200)
        .await;
    let tt: HashMap<&str, &str> = v["giay_to"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (g["ma"].as_str().unwrap(), g["trang_thai"].as_str().unwrap()))
        .collect();
    for (yc, mong) in [
        ("YC-01", "con_nghi_van"),
        ("YC-02", "da_duyet"),
        ("YC-03", "chua_nop"),
        ("YC-04", "cho_duyet"),
        ("YC-06", "con_nghi_van"),
        ("YC-07", "con_nghi_van"),
        ("YC-10", "con_nghi_van"),
        ("YC-11", "con_nghi_van"),
        ("YC-12", "con_nghi_van"),
    ] {
        assert_eq!(tt[yc], mong, "{yc}");
    }
    let giay = |yc: &str| {
        v["giay_to"]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["ma"] == yc)
            .unwrap()
    };
    for yc in ["YC-01", "YC-11"] {
        let g = giay(yc);
        assert!(
            g["nghi_van"]
                .as_array()
                .unwrap()
                .iter()
                .any(|n| n["muc"] == "do"),
            "{g:#}"
        );
        assert_eq!(g["du_phong"][0]["dung_duoc"], true, "{yc}");
    }
    assert!(
        giay("YC-10")["nghi_van"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["muc"] == "vang")
    );

    // (tài khoản, số đầu giấy tờ thấy, số bản thư viện thấy, giao được, duyệt được)
    for (ai, so, ban, giao, duyet) in [
        ("tranquocviet", 12, 4, false, true),
        ("nguyenhaiyen", 12, 4, true, true),
        ("phanminhtu", 12, 4, true, true),
        ("lethanhmai", 12, 4, false, false),
        ("dangthuha", 3, 2, false, false),
        ("caovanson", 4, 2, false, false),
        ("tangocanh", 1, 0, false, false),
        ("maiduclong", 2, 0, false, false),
        ("lyquocbao", 1, 0, false, false),
    ] {
        let v = m.lam(p(ai), "GET", &nop, Value::Null, 200).await;
        assert_eq!(v["giay_to"].as_array().unwrap().len(), so, "{ai}");
        assert_eq!(
            (&v["quyen"]["giao"], &v["quyen"]["duyet"]),
            (&giao.into(), &duyet.into()),
            "{ai}"
        );
        let t = m.lam(p(ai), "GET", "/api/thu-vien", Value::Null, 200).await;
        assert_eq!(t["ban"].as_array().unwrap().len(), ban, "{ai}");
    }
    // Quản trị tài khoản không xem hồ sơ thầu.
    m.lam(p("quantri"), "GET", &nop, Value::Null, 404).await;
    let t = m
        .lam(p("quantri"), "GET", "/api/thu-vien", Value::Null, 200)
        .await;
    assert_eq!(t["ban"], serde_json::json!([]));
    m.lam("", "GET", &nop, Value::Null, 401).await;
    m.lam("", "GET", "/api/thu-vien", Value::Null, 401).await;
}
