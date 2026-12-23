//! Xếp mỗi người vào đúng một vai trò (ghép cặp cực đại).
//!
//! Người trùng số định danh chỉ tính một lần. Chứng chỉ hết hạn trước ngày đóng thầu
//! không được tính. Thiếu số định danh hoặc ngày hết hạn thì ghi là chưa kiểm được.
use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use indexmap::IndexMap;

use crate::mo_hinh::{KetLuan, NhanSu, serialize_kem_thuoc_tinh};

#[derive(Debug, Clone)]
pub struct DongVaiTro {
    pub vai_tro: String,
    pub can: i64,
    pub co: i64,
}

impl DongVaiTro {
    pub fn thieu(&self) -> i64 {
        self.can - self.co
    }
}
serialize_kem_thuoc_tinh!(DongVaiTro { vai_tro, can, co } + { thieu });

#[derive(Debug, Clone, serde::Serialize)]
pub struct DongNguoi {
    pub nguoi: NhanSu,
    pub xep_vao: Option<String>,
    /// Vì sao không được xếp.
    pub tinh_trang: String,
}

#[derive(Debug, Clone)]
pub struct KetQuaXep {
    pub ket_luan: KetLuan,
    pub dong: Vec<DongVaiTro>,
    pub nguoi: Vec<DongNguoi>,
}

impl KetQuaXep {
    pub fn tong_thieu(&self) -> i64 {
        self.dong.iter().map(DongVaiTro::thieu).sum()
    }
}
serialize_kem_thuoc_tinh!(
    KetQuaXep {
        ket_luan,
        dong,
        nguoi
    } + { tong_thieu }
);

/// `nguoi`: dòng trong danh sách -> các vai trò làm được, theo thứ tự đưa vào.
/// Trả về dòng -> vai trò được xếp.
fn ghep(
    nguoi: &IndexMap<usize, HashSet<String>>,
    can: &IndexMap<String, i64>,
) -> HashMap<usize, String> {
    let vi_tri: Vec<&String> = can
        .iter()
        .flat_map(|(vt, &n)| std::iter::repeat_n(vt, n.max(0) as usize))
        .collect();
    let mut giu: HashMap<usize, usize> = HashMap::new(); // dòng -> vị trí

    fn tim(
        v: usize,
        da_xet: &mut HashSet<usize>,
        nguoi: &IndexMap<usize, HashSet<String>>,
        vi_tri: &[&String],
        giu: &mut HashMap<usize, usize>,
    ) -> bool {
        for (&i, vai_tro) in nguoi {
            if vai_tro.contains(vi_tri[v]) && !da_xet.contains(&i) {
                da_xet.insert(i);
                let rong = match giu.get(&i) {
                    None => true,
                    Some(&cu) => tim(cu, da_xet, nguoi, vi_tri, giu),
                };
                if rong {
                    giu.insert(i, v);
                    return true;
                }
            }
        }
        false
    }

    for v in 0..vi_tri.len() {
        tim(v, &mut HashSet::new(), nguoi, &vi_tri, &mut giu);
    }
    giu.into_iter()
        .map(|(i, v)| (i, vi_tri[v].clone()))
        .collect()
}

pub fn xep_nhan_su(
    ds: &[NhanSu],
    can: &IndexMap<String, i64>,
    ngay_dong_thau: NaiveDate,
) -> KetQuaXep {
    let mut bang: Vec<DongNguoi> = ds
        .iter()
        .map(|p| DongNguoi {
            nguoi: p.clone(),
            xep_vao: None,
            tinh_trang: String::new(),
        })
        .collect();
    let mut chac: IndexMap<usize, HashSet<String>> = IndexMap::new();
    let mut chua_ro: IndexMap<usize, HashSet<String>> = IndexMap::new();
    let mut dong_theo_so: HashMap<String, usize> = HashMap::new();

    for (i, p) in ds.iter().enumerate() {
        let vai_tro: HashSet<String> = p.vai_tro.iter().cloned().collect();
        // Bỏ mọi khoảng trắng: “MAU-001 ” và “MAU-001” là một người.
        let so_dinh_danh = p
            .so_dinh_danh
            .as_deref()
            .map(|s| s.split_whitespace().collect::<String>())
            .filter(|s| !s.is_empty());
        match (so_dinh_danh, p.chung_chi_het_han) {
            (_, Some(han)) if han < ngay_dong_thau => {
                bang[i].tinh_trang = "Chứng chỉ hết hạn trước ngày đóng thầu".into();
            }
            (so @ None, _) | (so, None) => {
                let thieu = if so.is_none() {
                    "số định danh"
                } else {
                    "ngày hết hạn chứng chỉ"
                };
                bang[i].tinh_trang = format!("Chưa có {thieu}");
                chua_ro.insert(i, vai_tro);
            }
            (Some(so), _) => {
                if let Some(&dau) = dong_theo_so.get(&so) {
                    chac.get_mut(&dau).expect("dòng đầu đã có").extend(vai_tro);
                    bang[i].tinh_trang = format!("Trùng số định danh với {}", ds[dau].ho_ten);
                } else {
                    dong_theo_so.insert(so, i);
                    chac.insert(i, vai_tro);
                }
            }
        }
    }

    let xep = ghep(&chac, can);
    for &i in chac.keys() {
        bang[i].xep_vao = xep.get(&i).cloned();
        if !xep.contains_key(&i) {
            bang[i].tinh_trang = "Dự phòng".into();
        }
    }
    let du = can.values().sum::<i64>() as usize;
    let ket_luan = if xep.len() == du {
        KetLuan::Dat
    } else {
        let mut tat_ca = chac.clone();
        tat_ca.extend(chua_ro);
        if ghep(&tat_ca, can).len() == du {
            KetLuan::ChuaKiemDuoc
        } else {
            KetLuan::Thieu
        }
    };
    let dong = can
        .iter()
        .map(|(vt, &n)| DongVaiTro {
            vai_tro: vt.clone(),
            can: n,
            co: xep.values().filter(|x| *x == vt).count() as i64,
        })
        .collect();
    KetQuaXep {
        ket_luan,
        dong,
        nguoi: bang,
    }
}
