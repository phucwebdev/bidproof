//! Tính mọi thứ một trang hay API cần từ dữ liệu một gói thầu. Không đọc ghi gì ngoài.
use chrono::{Duration, NaiveDate};
use indexmap::IndexMap;
use serde::Serialize;

use crate::kho::DuLieuGoi;
use crate::mo_hinh::{GoiThau, KetLuan, KetQua, YeuCau, ap_dung_sua_doi};
use crate::quy_tac::bao_lanh::ra_bao_lanh;
use crate::quy_tac::doi_chieu::bang_yeu_cau;
use crate::quy_tac::nghien_cuu::{
    self as nc, CongKhai, DongBaoGia, DongDuTru, GoiTuongTu, NghiVan, TheoNhaThau,
};
use crate::quy_tac::nhan_su::{KetQuaXep, xep_nhan_su};

#[derive(Debug, Clone, Serialize)]
pub struct DongBang {
    pub yc: YeuCau,
    pub kq: KetQua,
    /// Hạn xong việc, tính lùi từ ngày đóng thầu.
    pub han: NaiveDate,
    /// Kết luận đổi so với trước văn bản sửa đổi.
    pub doi: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TinhToan {
    pub goi: GoiThau,
    pub sua_doi: bool,
    pub bang: Vec<DongBang>,
    /// Kết luận -> số dòng, đủ bốn kết luận.
    pub dem: IndexMap<&'static str, usize>,
    pub viec: Vec<DongBang>,
    pub ra_soat: Vec<KetQua>,
    pub loi_ra_soat: usize,
    pub xep: KetQuaXep,
    pub bao_gia: IndexMap<String, Vec<DongBaoGia>>,
    pub du_tru: Vec<DongDuTru>,
    pub tong: Option<i64>,
    pub cua_ben: Vec<GoiTuongTu>,
    pub giua: Option<f64>,
    pub nha_thau_ben: Vec<TheoNhaThau>,
    pub nghi_van: Vec<NghiVan>,
}

pub fn tinh(dl: &DuLieuGoi, ck: &CongKhai, sua_doi: bool) -> TinhToan {
    let hs = &dl.ho_so;
    let goi = if sua_doi {
        ap_dung_sua_doi(&hs.goi, &hs.sua_doi)
    } else {
        hs.goi.clone()
    };

    let goc: std::collections::HashMap<&str, KetQua> = bang_yeu_cau(&hs.goi, hs)
        .into_iter()
        .map(|(yc, k)| (yc.ma.as_str(), k))
        .collect();
    let bang: Vec<DongBang> = bang_yeu_cau(&goi, hs)
        .into_iter()
        .map(|(yc, kq)| {
            let doi = goc
                .get(yc.ma.as_str())
                .is_none_or(|g| g.ket_luan != kq.ket_luan || g.ly_do != kq.ly_do);
            DongBang {
                han: goi.ngay_dong_thau - Duration::days(yc.truoc_dong_thau),
                yc: yc.clone(),
                kq,
                doi,
            }
        })
        .collect();

    let mut dem: IndexMap<&'static str, usize> =
        KetLuan::TAT_CA.iter().map(|k| (k.chu(), 0)).collect();
    for d in &bang {
        *dem.entry(d.kq.ket_luan.chu()).or_default() += 1;
    }
    let viec = bang
        .iter()
        .filter(|d| d.kq.ket_luan != KetLuan::Dat)
        .cloned()
        .collect();
    let ra_soat = ra_bao_lanh(&hs.bao_lanh, &goi);
    let loi_ra_soat = ra_soat
        .iter()
        .filter(|k| k.ket_luan != KetLuan::Dat)
        .count();
    let xep = xep_nhan_su(&hs.nhan_su, &goi.nhan_su_can, goi.ngay_dong_thau);

    let n = &dl.nghien_cuu;
    let bao_gia = nc::so_bao_gia(n, goi.ngay_dong_thau);
    let du_tru = nc::lap_du_tru(n, &bao_gia);
    let tong = nc::tong_du_tru(n, &du_tru);
    let cua_ben: Vec<&GoiTuongTu> = n
        .goi_tuong_tu
        .iter()
        .filter(|g| g.ben_moi_thau == n.ben_moi_thau.ten)
        .collect();
    let nha_thau_ben = nc::theo_nha_thau(&cua_ben);
    let nghi_van = nc::tim_nghi_van(n, &bao_gia, tong, &ck.may_quet);

    TinhToan {
        sua_doi,
        bang,
        dem,
        viec,
        ra_soat,
        loi_ra_soat,
        xep,
        du_tru,
        tong,
        giua: nc::don_gia_giua(&n.goi_tuong_tu),
        cua_ben: cua_ben.into_iter().cloned().collect(),
        nha_thau_ben,
        nghi_van,
        bao_gia,
        goi,
    }
}
