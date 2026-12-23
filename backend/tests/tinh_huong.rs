//! Chạy các tình huống giả qua quy tắc. Tình huống có `chua_lam` là quy tắc chưa viết:
//! mã phải còn sai ở đó, khi nào đúng thì xóa dấu.
use bidproof::mo_hinh::{GoiThau, KetLuan, NhanSu, ThuBaoLanh};
use bidproof::quy_tac::bao_lanh::ra_bao_lanh;
use bidproof::quy_tac::nhan_su::xep_nhan_su;
use chrono::NaiveDate;
use indexmap::IndexMap;
use serde::Deserialize;

#[derive(Deserialize)]
struct Tep {
    tinh_huong: Vec<TinhHuong>,
}

#[derive(Deserialize)]
struct TinhHuong {
    ma: String,
    dap_an: String,
    giai_thich: String,
    chua_lam: Option<String>,
    du_kien: DuKien,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum DuKien {
    BaoLanh {
        goi: Goi,
        thu: Thu,
    },
    NhanSu {
        can: IndexMap<String, i64>,
        dong_thau: NaiveDate,
        nguoi: Vec<NhanSu>,
    },
}

#[derive(Deserialize)]
struct Goi {
    phat_hanh: Option<NaiveDate>,
    #[serde(default)]
    vi_pham_dieu_20: bool,
    dong_thau: NaiveDate,
    gia_han_den: Option<NaiveDate>,
    bao_lanh_ngay: i64,
    so_tien: i64,
    thu_huong: String,
}

#[derive(Deserialize)]
struct Thu {
    thu_huong: Option<String>,
    so_tien: Option<i64>,
    hieu_luc_tu: Option<NaiveDate>,
    het_han: Option<NaiveDate>,
    ngay_ky: Option<NaiveDate>,
    so_tien_chu: Option<i64>,
    thieu_cam_ket: Option<String>,
    nguoi_ky_co_uy_quyen: Option<bool>,
}

/// Tệp tình huống ghi giá trị của phần chữ, còn quy tắc đọc chữ như trên thư.
fn viet_chu(so: i64) -> String {
    match so {
        14_000_000 => "Mười bốn triệu đồng",
        139_000_000 => "Một trăm ba mươi chín triệu đồng",
        140_000_000 => "Một trăm bốn mươi triệu đồng",
        150_000_000 => "Một trăm năm mươi triệu đồng",
        420_000_000 => "Bốn trăm hai mươi triệu đồng",
        khac => panic!("chưa có chữ cho {khac}"),
    }
    .into()
}

fn ket_luan(dk: DuKien) -> KetLuan {
    match dk {
        DuKien::BaoLanh { goi, thu } => {
            let (phat_hanh, vi_pham) = (goi.phat_hanh, goi.vi_pham_dieu_20);
            let goi = GoiThau {
                ten: "Gói mẫu".into(),
                ma: String::new(),
                ben_moi_thau: goi.thu_huong,
                ngay_dong_thau: goi.gia_han_den.unwrap_or(goi.dong_thau),
                bao_lanh_so_ngay: goi.bao_lanh_ngay,
                bao_lanh_so_tien: goi.so_tien,
                nhan_su_can: IndexMap::new(),
                yeu_cau: vec![],
            };
            let thu = ThuBaoLanh {
                ben_thu_huong: thu.thu_huong,
                so_tien: thu.so_tien,
                ngay_hieu_luc: thu.hieu_luc_tu,
                ngay_het_han: thu.het_han,
                so_tien_chu: thu.so_tien_chu.map(viet_chu),
                ngay_ky: thu.ngay_ky,
                ngay_phat_hanh: phat_hanh,
                du_cam_ket: Some(thu.thieu_cam_ket.is_none()),
                nguoi_ky_co_uy_quyen: thu.nguoi_ky_co_uy_quyen,
                nop_gap_ba: Some(vi_pham),
            };
            let kq = ra_bao_lanh(&thu, &goi);
            [KetLuan::Thieu, KetLuan::ChuaKiemDuoc, KetLuan::CanNguoiXem]
                .into_iter()
                .find(|k| kq.iter().any(|r| r.ket_luan == *k))
                .unwrap_or(KetLuan::Dat)
        }
        DuKien::NhanSu {
            can,
            dong_thau,
            nguoi,
        } => xep_nhan_su(&nguoi, &can, dong_thau).ket_luan,
    }
}

fn khop(dap_an: &str, ra: KetLuan) -> bool {
    match dap_an {
        "Đạt" => ra == KetLuan::Dat,
        "Bị loại" | "Được bổ sung" => ra == KetLuan::Thieu,
        "Chưa kết luận được" => {
            matches!(ra, KetLuan::CanNguoiXem | KetLuan::ChuaKiemDuoc)
        }
        khac => panic!("đáp án lạ: {khac}"),
    }
}

#[test]
fn tinh_huong_gia_khop_dap_an() {
    let tep: Tep = serde_json::from_str(include_str!("du_lieu/tinh_huong.json")).unwrap();
    assert_eq!(tep.tinh_huong.len(), 27);
    let mut loi = vec![];
    for t in tep.tinh_huong {
        let ra = ket_luan(t.du_kien);
        match (khop(&t.dap_an, ra), t.chua_lam) {
            (false, None) => loi.push(format!(
                "{}: ra {}, đáp án {}. {}",
                t.ma,
                ra.chu(),
                t.dap_an,
                t.giai_thich
            )),
            (true, Some(ly_do)) => {
                loi.push(format!("{}: đã đúng, xóa dấu chua_lam ({ly_do})", t.ma))
            }
            _ => {}
        }
    }
    assert!(loi.is_empty(), "\n{}", loi.join("\n"));
}
