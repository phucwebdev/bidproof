//! Agent dùng mô hình: lớp chặn, vòng lặp với mô hình theo kịch bản, cách gọi Gemini và luồng lưu Postgres.
//! Kịch bản ở đây kiểm mã của BidProof, không đo mô hình thật. Đo mô hình thật: `scripts/cham_agent.py`.
mod chung;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use bidproof::agent;
use bidproof::agent_ai::{
    BanDuPhong, Gemini, HopCongCu, MoHinh, Phien, TuongLai, ly_do_anh, ngay_trong, so_trong,
};
use bidproof::kho::{Kho, nap_ho_so_mau};
use bidproof::nguoi_dung::NguoiDung;
use bidproof::vnpt::tao_dich_vu;
use bidproof::web::AppState;
use chrono::NaiveDate;
use serde_json::{Value, json};

const TB: &str = "1. Thời điểm đóng thầu: thay ngày 19/01/2027 bằng ngày 26/01/2027, 09 giờ 00.\n\
    2. Bảo đảm dự thầu: 180.000.000 đồng.\n3. Vị trí Kiểm tra tăng từ 4 người lên 6 người.";
const BL: &str = "YC-01/Hạn bảo lãnh";

fn d(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

/// Mẫu thư 1 đủ hạn, 2 ngắn hạn, 3 chưa duyệt.
fn hop(thong_bao: &str, tieng_anh: bool) -> HopCongCu {
    let hs = nap_ho_so_mau();
    let thu = hs
        .goi
        .yeu_cau
        .iter()
        .find(|y| y.ma == "YC-01")
        .unwrap()
        .giay_to
        .clone();
    let ban = |id, het: &str, san_sang| BanDuPhong {
        id,
        giay_to: thu.clone(),
        het_han: Some(d(het)),
        san_sang,
        nguoi: "Kế toán".into(),
    };
    let tv = vec![
        ban(1, "2027-06-30", true),
        ban(2, "2027-05-21", true),
        ban(3, "2027-12-31", false),
    ];
    HopCongCu::moi(hs, tv, thong_bao.into(), tieng_anh)
}

fn doi_ngay() -> Value {
    json!({"closing_date": "2027-01-26", "closing_date_quote": "thay ngày 19/01/2027 bằng ngày 26/01/2027"})
}

fn viec(khoa: &str, hanh_dong: &str) -> Value {
    json!({"item_id": khoa, "action": hanh_dong, "title": "Bổ sung giấy tờ", "instruction": "Làm trước ngày 26/01/2027.", "reason": "Không còn đủ hạn."})
}

#[test]
fn doc_ngay_va_so_nhieu_cach_viet() {
    for s in [
        "26/01/2027",
        "26-1-2027",
        "2027-01-26",
        "26 tháng 01 năm 2027",
        "26 January 2027",
        "Jan 26, 2027",
        "the 26th of January 2027",
    ] {
        assert_eq!(
            ngay_trong(s).into_iter().collect::<Vec<_>>(),
            [d("2027-01-26")],
            "{s}"
        );
    }
    assert!(ngay_trong("31/02/2027 và 26/01").is_empty());
    for s in [
        "180.000.000 đồng",
        "180 triệu",
        "VND 180,000,000",
        "0,18 tỷ",
    ] {
        assert!(so_trong(s).contains(&180_000_000), "{s}");
    }
}

#[test]
fn doi_ngay_ra_ba_cho_hong() {
    let mut h = hop(TB, false);
    let v = h.chay("test_change", &doi_ngay()).unwrap();
    let ma: Vec<&str> = v["worse"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["item_id"].as_str().unwrap())
        .collect();
    assert_eq!(ma, [BL, "YC-08", "YC-11"]);
    assert!(
        v["worse"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("thiếu 3 ngày")
    );
}

#[test]
fn chan_gia_tri_khong_co_trong_cau_trich() {
    let mut h = hop(TB, false);
    for (a, chu) in [
        (json!({"closing_date": "2027-01-26"}), "not in the notice"),
        (
            json!({"closing_date": "2027-01-26", "closing_date_quote": "đóng thầu ngày 26/01/2027 tại Hà Nội"}),
            "not in the notice",
        ),
        (
            json!({"closing_date": "2027-01-27", "closing_date_quote": "bằng ngày 26/01/2027"}),
            "not written",
        ),
        (
            json!({"closing_date": "2027-01-19", "closing_date_quote": "thay ngày 19/01/2027"}),
            "already the current",
        ),
        (
            json!({"guarantee_amount_vnd": 200000000, "guarantee_amount_vnd_quote": "180.000.000 đồng"}),
            "not written",
        ),
        (
            json!({"guarantee_days": -5, "guarantee_days_quote": "180.000.000 đồng"}),
            "whole number",
        ),
        (
            json!({"staff": [{"role": "Giám đốc", "count": 6}], "staff_quote": "lên 6 người"}),
            "not a role",
        ),
        (
            json!({"staff": [{"role": "Kiểm tra", "count": 9}], "staff_quote": "lên 6 người"}),
            "not written",
        ),
        (json!({}), "Nothing to test"),
    ] {
        let e = h.chay("test_change", &a).unwrap_err();
        assert!(e.contains(chu), "{a}: {e}");
    }
    assert!(h.thay_doi.is_none());
}

#[test]
fn ban_du_phong_phai_da_tra_va_du_han() {
    let mut h = hop(TB, false);
    h.chay("test_change", &doi_ngay()).unwrap();
    let dung = |id: i64| {
        let mut v = viec(BL, "use_replacement");
        v["replacement_id"] = json!(id);
        v
    };
    assert!(
        h.chay("propose_task", &dung(1)).is_err(),
        "chưa tra thư viện"
    );
    let v = h.chay("search_library", &json!({"item_id": BL})).unwrap();
    assert_eq!(v["needed_until"], "2027-05-25");
    let du: Vec<bool> = v["replacements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["usable"].as_bool().unwrap())
        .collect();
    assert_eq!(du, [true, false, false]);
    assert!(h.chay("propose_task", &dung(2)).is_err());
    assert!(h.chay("propose_task", &dung(3)).is_err());
    h.chay("propose_task", &dung(1)).unwrap();
    // Bản đủ cho thư bảo lãnh không dùng được cho chỗ khác.
    let mut khac = dung(1);
    khac["item_id"] = json!("YC-11");
    assert!(h.chay("propose_task", &khac).is_err());
    assert_eq!(h.de_xuat[BL].ban_thay_id, Some(1));
    assert!(h.de_xuat[BL].ly_do.contains("thiếu 3 ngày"));
    assert_eq!(
        h.de_xuat[BL].cau_trich,
        "1. Thời điểm đóng thầu: thay ngày 19/01/2027 bằng ngày 26/01/2027, 09 giờ 00."
    );
}

#[test]
fn loi_agent_viet_khong_duoc_co_so_la() {
    let mut h = hop(TB, true);
    let viec = |khoa: &str, hanh_dong: &str| json!({"item_id": khoa, "action": hanh_dong, "title": "New letter", "instruction": "Ask the bank.", "reason": "Too short."});
    h.chay("test_change", &doi_ngay()).unwrap();
    h.chay("search_library", &json!({"item_id": BL})).unwrap();
    for (truong, chu) in [
        ("instruction", "Extend it to 30 June 2028."),
        ("reason", "It is 45 days short."),
        ("title", "Pay 999.000.000 dong"),
    ] {
        let mut v = viec(BL, "request_new_paper");
        v[truong] = json!(chu);
        assert!(
            h.chay("propose_task", &v)
                .unwrap_err()
                .contains("no source states"),
            "{chu}"
        );
    }
    let mut v = viec(BL, "request_new_paper");
    v["reason"] = json!("The guarantee is 3 days short of 25 May 2027.");
    h.chay("propose_task", &v).unwrap();
    assert_eq!(
        h.de_xuat[BL].ly_do,
        "The guarantee must be valid until 25 May 2027 (120 days, counting the closing date 26 January 2027). The current letter ends 3 days too early."
    );
    // Hai câu còn lại của bộ quy tắc cũng phải dịch được: đổi câu ở quy_tac thì sửa cả ly_do_anh.
    let mut h = hop(TB, true);
    let a = json!({"closing_date": "2027-01-26", "closing_date_quote": "ngày 26/01/2027",
                   "guarantee_amount_vnd": 180000000, "guarantee_amount_vnd_quote": "180.000.000 đồng"});
    let v = h.chay("test_change", &a).unwrap();
    let dich: Vec<_> = v["worse"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["item_id"].as_str().unwrap().to_string(),
                ly_do_anh(w["reason"].as_str().unwrap()).is_some(),
            )
        })
        .collect();
    assert!(
        dich.iter().all(|(ma, co)| *co == (ma != "YC-08")),
        "{dich:?}"
    );
}

#[test]
fn khong_co_cong_cu_duyet_va_khong_bo_sot_viec() {
    let mut h = hop(TB, false);
    for ten in ["approve", "submit_bid", "assign_task", ""] {
        assert!(h.chay(ten, &json!({})).is_err());
    }
    h.chay("test_change", &doi_ngay()).unwrap();
    assert!(h.chay("propose_task", &viec(BL, "approve")).is_err());
    let e = h.chay("finish", &json!({"summary": "Xong"})).unwrap_err();
    assert!(e.contains("YC-08") && e.contains("YC-11"));
}

/// Mô hình theo kịch bản: mỗi lượt một danh sách (công cụ, tham số). Giữ lại mọi thân yêu cầu.
struct KichBan {
    luot: Mutex<Vec<Vec<(&'static str, Value)>>>,
    than: Mutex<Vec<Value>>,
}

impl KichBan {
    fn moi(mut luot: Vec<Vec<(&'static str, Value)>>) -> Self {
        luot.reverse();
        Self {
            luot: Mutex::new(luot),
            than: Mutex::default(),
        }
    }
}

impl MoHinh for KichBan {
    fn ten(&self) -> &str {
        "kich-ban"
    }
    fn hoi<'a>(&'a self, than: &'a Value) -> TuongLai<'a, Result<Value, String>> {
        self.than.lock().unwrap().push(than.clone());
        let luot = self.luot.lock().unwrap().pop();
        Box::pin(async move {
            let luot = luot.ok_or("hết kịch bản")?;
            let mut steps = vec![json!({"type": "thought", "signature": "abc"})];
            steps.extend(luot.into_iter().enumerate().map(|(i, (ten, a))| {
                json!({"type": "function_call", "id": format!("c{i}"), "name": ten, "arguments": a})
            }));
            Ok(
                json!({"steps": steps, "usage": {"total_input_tokens": 100, "total_output_tokens": 10}}),
            )
        })
    }
}

fn kich_ban_du() -> KichBan {
    KichBan::moi(vec![
        vec![("get_tender", json!({}))],
        vec![(
            "test_change",
            json!({"closing_date": "2027-01-26", "closing_date_quote": "ngày 26/1/2027"}),
        )],
        vec![
            ("test_change", doi_ngay()),
            ("search_library", json!({"item_id": BL})),
            ("search_library", json!({"item_id": "YC-11"})),
        ],
        vec![
            ("propose_task", viec(BL, "request_new_paper")),
            ("propose_task", viec("YC-08", "add_staff")),
            ("propose_task", viec("YC-11", "request_new_paper")),
            (
                "finish",
                json!({"summary": "Ngày đóng thầu lùi đến 26/01/2027, có việc cần làm."}),
            ),
        ],
    ])
}

#[tokio::test]
async fn vong_lap_sua_sau_khi_bi_chan_va_giu_du_lich_su() {
    let m = kich_ban_du();
    let mut p = Phien::moi(hop(TB, false));
    while !p.luot(&m).await.unwrap() {}
    assert_eq!(p.hop.de_xuat.len(), 3);
    assert_eq!(p.buoc.iter().filter(|b| !b.duoc).count(), 1);
    assert_eq!((p.token_vao, p.token_ra), (400, 40));
    let than = m.than.lock().unwrap();
    assert_eq!(than[0]["store"], false);
    let cuoi = than[3]["input"].as_array().unwrap();
    assert_eq!(cuoi.iter().filter(|s| s["signature"] == "abc").count(), 3);
    let chan = cuoi.iter().find(|s| s["is_error"] == true).unwrap();
    assert_eq!(chan["call_id"], "c0");
}

#[tokio::test]
async fn vong_lap_dung_khi_mo_hinh_khong_bao_gio_xong() {
    let m = KichBan::moi(vec![vec![]; 30]);
    let mut p = Phien::moi(hop(TB, false));
    let e = loop {
        match p.luot(&m).await {
            Ok(xong) => assert!(!xong),
            Err(e) => break e,
        }
    };
    assert!(e.contains("chưa xong"), "{e}");
}

/// Máy chủ giả trả lần lượt các mã lỗi, rồi trả đúng.
async fn may_gia(ma: Vec<u16>) -> (String, Arc<Mutex<Vec<String>>>) {
    use axum::http::{HeaderMap, StatusCode};
    let (ma, thay) = (
        Arc::new(Mutex::new(ma.into_iter())),
        Arc::new(Mutex::new(Vec::new())),
    );
    let t = thay.clone();
    let r = axum::Router::new().route(
        "/v1/interactions",
        axum::routing::post(move |h: HeaderMap| async move {
            t.lock()
                .unwrap()
                .push(h["x-goog-api-key"].to_str().unwrap().to_string());
            match ma.lock().unwrap().next() {
                Some(m) => (
                    StatusCode::from_u16(m).unwrap(),
                    r#"{"error":{"message":"API key not valid"}}"#,
                ),
                None => (StatusCode::OK, r#"{"steps":[]}"#),
            }
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1/interactions", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, r).await.unwrap() });
    (url, thay)
}

#[tokio::test]
async fn gemini_thu_lai_khi_qua_tai_va_dung_khi_sai_khoa() {
    let cho = vec![Duration::from_millis(1); 2];
    let (url, thay) = may_gia(vec![429, 503]).await;
    let g = Gemini::moi("m".into(), "khoa-thu".into(), url, cho.clone()).unwrap();
    assert_eq!(g.hoi(&json!({})).await.unwrap(), json!({"steps": []}));
    assert_eq!(*thay.lock().unwrap(), ["khoa-thu"; 3]);

    let (url, thay) = may_gia(vec![400; 5]).await;
    let g = Gemini::moi("m".into(), "khoa-thu".into(), url, cho).unwrap();
    let e = g.hoi(&json!({})).await.unwrap_err();
    assert!(
        e.contains("400") && !e.contains("API key not valid") && !e.contains("khoa-thu"),
        "{e}"
    );
    assert_eq!(thay.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn luu_buoc_de_xuat_va_chan_quyen() {
    let Some((m, pool, phien)) = chung::dung().await else {
        return;
    };
    const GOI: &str = "MAU-2027-014";
    let url = format!("/api/goi/{GOI}/agent");
    let truong = &phien["tranquocviet"];
    let nd = NguoiDung {
        id: truong.1,
        ho_ten: "Trần Quốc Việt".into(),
        ..NguoiDung::bo_nho()
    };
    let st = Arc::new(AppState::moi(
        Kho::postgres(pool.clone(), Duration::from_secs(30)),
        tao_dich_vu(None).unwrap(),
    ));
    let cho_xong = async || {
        for _ in 0..200 {
            let v = m.lam(&truong.0, "GET", &url, Value::Null, 200).await;
            if v["lan_chay"][0]["trang_thai"] != "dang_chay" {
                return v;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("agent chạy mãi không xong");
    };

    agent::chay_mo_hinh(
        &st,
        nd.clone(),
        GOI,
        TB.into(),
        "vi",
        Arc::new(kich_ban_du()),
    )
    .await
    .ok()
    .unwrap();
    let v = cho_xong().await;
    let lan = &v["lan_chay"][0];
    assert_eq!(
        (&lan["trang_thai"], &lan["mo_hinh"]),
        (&json!("hoan_tat"), &json!("kich-ban"))
    );
    assert_eq!(lan["cac_buoc"].as_array().unwrap().len(), 9);
    assert_eq!(lan["thay_doi"]["ngay_dong_thau"], "2027-01-26");
    let dx = v["de_xuat"].as_array().unwrap();
    assert_eq!(dx.len(), 3);
    assert!(
        dx.iter()
            .all(|x| x["trang_thai"] == "cho_nhan" && !x["cau_trich"].as_str().unwrap().is_empty())
    );
    let viec: i64 = sqlx::query_scalar(
        "select count(*) from ai_lan_goi where muc_dich='agent' and token_vao=400",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(viec, 1);

    // Lỗi giữa chừng: báo lỗi, không lưu đề xuất dở.
    let hong = KichBan::moi(vec![vec![
        ("test_change", doi_ngay()),
        ("propose_task", viec_mau()),
    ]]);
    agent::chay_mo_hinh(&st, nd.clone(), GOI, TB.into(), "vi", Arc::new(hong))
        .await
        .ok()
        .unwrap();
    let v = cho_xong().await;
    assert_eq!(
        (&v["lan_chay"][0]["trang_thai"], &v["lan_chay"][0]["loi"]),
        (&json!("loi"), &json!("hết kịch bản"))
    );
    assert_eq!(v["de_xuat"].as_array().unwrap().len(), 3);

    // Đang có lượt chạy thì lượt sau bị từ chối.
    sqlx::query("update agent_lan_chay set trang_thai='dang_chay', tao_luc=now() where id=(select max(id) from agent_lan_chay)")
        .execute(&pool).await.unwrap();
    assert!(
        agent::chay_mo_hinh(&st, nd, GOI, TB.into(), "vi", Arc::new(kich_ban_du()))
            .await
            .is_err()
    );

    // Trình duyệt không tự đặt được tên mô hình; người không có quyền không chạy được.
    let than = json!({"thong_bao": "Gia hạn bảo lãnh dự thầu.", "nha_cung_cap": "gemini", "mo_hinh": "gia"});
    m.lam(&truong.0, "POST", &url, than.clone(), 200).await;
    let ten: String =
        sqlx::query_scalar("select mo_hinh from agent_lan_chay order by id desc limit 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(ten, "bidproof-rule-agent");
    m.lam("", "POST", &url, than, 401).await;
}

fn viec_mau() -> Value {
    viec(BL, "request_new_paper")
}

/// Lỗi do vòng soát 30/12 tìm ra: câu trích cắt cụt, câu phủ định, số lấy nhầm từ ngày.
#[test]
fn chan_cau_trich_cat_cut_va_cau_phu_dinh() {
    let mut h = hop(TB, true);
    for (a, chu) in [
        (
            json!({"guarantee_amount_vnd": 80000000, "guarantee_amount_vnd_quote": "80.000.000 đồng"}),
            "in half",
        ),
        (
            json!({"closing_date": "2027-01-06", "closing_date_quote": "6/01/2027, 09 giờ"}),
            "in half",
        ),
        (
            json!({"guarantee_days": 26, "guarantee_days_quote": "bằng ngày 26/01/2027"}),
            "not written",
        ),
        (
            json!({"staff": {"Kiểm tra": 6}, "staff_quote": "tăng từ 4 người lên 6 người"}),
            "must be a list",
        ),
    ] {
        let loi = h.chay("test_change", &a).unwrap_err();
        assert!(loi.contains(chu), "{loi}");
    }
    let mut h = hop(
        "Thời điểm đóng thầu không dời sang ngày 26/01/2027. Phòng họp giữ nguyên.",
        false,
    );
    let a = json!({"closing_date": "2027-01-26", "closing_date_quote": "ngày 26/01/2027"});
    let loi = h.chay("test_change", &a).unwrap_err();
    assert!(loi.contains("does not change"), "{loi}");
    // Bị chặn rồi thì không được kết thúc như thể mọi thứ ổn.
    let ket = json!({"summary": "Không có gì đổi."});
    assert!(h.chay("finish", &ket).unwrap_err().contains("refused"));
    h.chay(
        "ask_person",
        &json!({"question": "Hạn nộp có dời không?", "quote": "ngày 26/01/2027"}),
    )
    .unwrap();
    assert!(h.cau_hoi[0].cau_trich.contains("không dời"));
    h.chay("finish", &ket).unwrap();
}

#[test]
fn ket_thuc_tay_khong_phai_doc_lai_mot_lan() {
    let mut h = hop("Đổi phòng nhận hồ sơ.", false);
    let ket = json!({"summary": "Chỉ đổi phòng nhận hồ sơ."});
    assert!(
        h.chay("finish", &ket)
            .unwrap_err()
            .contains("Read the notice again")
    );
    h.chay("finish", &ket).unwrap();
    // Thử một giá trị vẫn như cũ thì không bị buộc phải hỏi người.
    let mut h = hop("Đóng thầu vẫn là ngày 19/01/2027.", false);
    let a = json!({"closing_date": "2027-01-19", "closing_date_quote": "ngày 19/01/2027"});
    assert!(h.chay("test_change", &a).is_err());
    h.chay("finish", &ket).unwrap_err();
    h.chay("finish", &ket).unwrap();
}

#[test]
fn viec_phai_hop_loai_yeu_cau_va_khong_lo_ma_noi_bo() {
    let mut h = hop(TB, false);
    h.chay("test_change", &doi_ngay()).unwrap();
    assert!(h.chay("propose_task", &viec(BL, "add_staff")).is_err());
    let loi = h
        .chay("propose_task", &viec(BL, "request_new_paper"))
        .unwrap_err();
    assert!(loi.contains("Search the library"), "{loi}");
    h.chay("search_library", &json!({"item_id": BL})).unwrap();
    h.chay("propose_task", &viec(BL, "request_new_paper"))
        .unwrap();
    let mut a = viec("YC-08", "add_staff");
    a["instruction"] = json!("Bổ sung người cho YC-08.");
    assert!(
        h.chay("propose_task", &a)
            .unwrap_err()
            .contains("internal codes")
    );
}

/// Gói đã lưu sửa đổi dời ngày: đổi số ngày bảo lãnh phải tính từ ngày đã dời.
#[test]
fn sua_doi_da_luu_van_duoc_tinh() {
    let mut hs = nap_ho_so_mau();
    hs.sua_doi.ngay_dong_thau = Some(d("2027-01-26"));
    let tb = "Hiệu lực bảo đảm dự thầu: 150 ngày.\nĐóng thầu ngày 26/01/2027.";
    let mut h = HopCongCu::moi(hs, vec![], tb.into(), false);
    let ngay = json!({"guarantee_days": 150, "guarantee_days_quote": "150 ngày"});
    let v = h.chay("test_change", &ngay).unwrap();
    assert_eq!(v["worse"].as_array().unwrap().len(), 1);
    let v = h.chay("search_library", &json!({"item_id": BL})).unwrap();
    assert_eq!(v["needed_until"], "2027-06-24");
    // Rà lại đúng thông báo đã lưu thì vẫn thấy ba chỗ hỏng so với hồ sơ gốc.
    let a = json!({"closing_date": "2027-01-26", "closing_date_quote": "ngày 26/01/2027"});
    let v = h.chay("test_change", &a).unwrap();
    assert_eq!(v["worse"].as_array().unwrap().len(), 3);
    assert!(v["note"].as_str().unwrap().contains("guarantee_days"));
}

#[test]
fn so_co_dau_nghin_truoc_don_vi() {
    assert!(so_trong("1.500 triệu").contains(&1_500_000_000));
    assert!(so_trong("1,5 tỷ").contains(&1_500_000_000));
    assert!(so_trong("0,125 tỷ").contains(&125_000_000));
}

#[test]
fn ban_tieng_anh_khong_lan_tieng_viet() {
    let mut h = hop(TB, true);
    h.chay("test_change", &doi_ngay()).unwrap();
    h.chay("search_library", &json!({"item_id": BL})).unwrap();
    let mut a = json!({"item_id": BL, "action": "request_new_paper", "title": "Get a new guarantee",
                       "instruction": "Đặng Thu Hà, ask the bank for a new letter.", "reason": "Thư thiếu 3 ngày"});
    let loi = h.chay("propose_task", &a).unwrap_err();
    assert!(loi.contains("in English"), "{loi}");
    a["reason"] = json!("The letter is 3 days short.");
    h.chay("propose_task", &a).unwrap();
}
