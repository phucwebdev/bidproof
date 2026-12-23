//! Cách viết số, tiền và ngày kiểu Việt Nam. Làm tròn nửa về số chẵn như Python để số liệu không đổi.
use chrono::NaiveDate;

fn nhom_nghin(so_nguyen: &str) -> String {
    let (dau, chu_so) = match so_nguyen.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", so_nguyen),
    };
    let mut kq = String::with_capacity(chu_so.len() + chu_so.len() / 3 + 1);
    for (i, c) in chu_so.chars().enumerate() {
        if i > 0 && (chu_so.len() - i) % 3 == 0 {
            kq.push('.');
        }
        kq.push(c);
    }
    format!("{dau}{kq}")
}

/// 1234567.5 -> "1.234.568"
pub fn so(n: f64) -> String {
    let r = n.round_ties_even();
    nhom_nghin(&format!("{}", if r == 0.0 { 0.0 } else { r }))
}

/// 1_234_500_000 -> "1,23 tỷ"
pub fn ty(n: f64) -> String {
    let s = format!("{:.2}", n / 1e9);
    let (nguyen, le) = s.split_once('.').unwrap_or((&s, "00"));
    format!("{},{} tỷ", nhom_nghin(nguyen), le)
}

/// 0.123 -> "12,3%"
pub fn pt(x: f64) -> String {
    format!("{:.1}%", x * 100.0).replace('.', ",")
}

/// 0.123 -> "12%"
pub fn pt0(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

pub fn dong(so_tien: i64) -> String {
    format!("{} đồng", nhom_nghin(&so_tien.to_string()))
}

pub fn ngay(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Gộp khoảng trắng và đưa về một cách mã hóa dấu (NFC), để hai chuỗi nhìn giống nhau thì bằng nhau.
pub fn gon(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Như `gon`, bỏ thêm khác biệt hoa thường. Dùng để tìm giấy tờ theo tên.
pub fn khoa_ten(s: &str) -> String {
    gon(s).to_lowercase()
}

/// Đổi số tiền viết bằng chữ ra số. Gặp chữ lạ hoặc cách nói tắt có thể hiểu hai nghĩa
/// (“hai trăm hai”, “một triệu hai”, “tỷ rưỡi”) thì trả về `None`, không đoán.
pub fn doc_so_chu(s: &str) -> Option<i64> {
    let s = khoa_ten(s);
    let s = s.strip_prefix("bằng chữ").unwrap_or(&s);
    let (mut tong, mut lop) = (0i64, 0i64); // phần từ tỷ trở lên; phần dưới tỷ
    let mut bac = i64::MAX; // bậc vừa đọc, bậc sau phải nhỏ hơn
    let mut nhom = Nhom::default();
    let mut het_so = false;
    for tu in s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
    {
        if matches!(tu, "đồng" | "chẵn" | "việt" | "nam" | "vnđ" | "vnd") {
            het_so = true;
            continue;
        }
        if het_so {
            return None;
        }
        match tu {
            "nghìn" | "ngàn" | "triệu" => {
                let b = if tu == "triệu" { 1_000_000 } else { 1_000 };
                if b >= bac {
                    return None;
                }
                lop += std::mem::take(&mut nhom).gia_tri()? * b;
                bac = b;
            }
            "tỷ" | "tỉ" => {
                if tong != 0 {
                    return None;
                }
                if !nhom.trong() {
                    lop += std::mem::take(&mut nhom).gia_tri()?;
                }
                tong = lop.checked_mul(1_000_000_000).filter(|&t| t > 0)?;
                (lop, bac) = (0, 1_000_000_000);
            }
            _ => nhom.them(tu)?,
        }
    }
    if !nhom.trong() {
        if bac != i64::MAX && nhom.chi_co_don_vi() {
            return None;
        }
        lop += nhom.gia_tri()?;
    } else if bac == i64::MAX {
        return None;
    }
    tong.checked_add(lop)
}

/// Một nhóm ba chữ số: trăm, chục, đơn vị.
#[derive(Default)]
struct Nhom {
    tram: Option<i64>,
    chuc: Option<i64>,
    linh: bool,
    le: Option<i64>,
}

impl Nhom {
    fn trong(&self) -> bool {
        self.tram.is_none() && self.chuc.is_none() && self.le.is_none() && !self.linh
    }

    fn chi_co_don_vi(&self) -> bool {
        self.tram.is_none() && self.chuc.is_none() && !self.linh
    }

    fn them(&mut self, tu: &str) -> Option<()> {
        let so = match tu {
            "không" => 0,
            "một" | "mốt" => 1,
            "hai" => 2,
            "ba" => 3,
            "bốn" | "tư" => 4,
            "năm" | "lăm" | "nhăm" => 5,
            "sáu" => 6,
            "bảy" | "bẩy" => 7,
            "tám" => 8,
            "chín" => 9,
            "trăm" if self.tram.is_none() && self.chuc.is_none() && !self.linh => {
                self.tram = Some(self.le.take()?);
                return Some(());
            }
            "mươi" if self.chuc.is_none() && !self.linh => {
                self.chuc = Some(self.le.take()?);
                return Some(());
            }
            "mười" if self.chuc.is_none() && self.le.is_none() && !self.linh => {
                self.chuc = Some(1);
                return Some(());
            }
            "linh" | "lẻ"
                if self.tram.is_some()
                    && self.chuc.is_none()
                    && self.le.is_none()
                    && !self.linh =>
            {
                self.linh = true;
                return Some(());
            }
            _ => return None,
        };
        self.le.replace(so).is_none().then_some(())
    }

    fn gia_tri(self) -> Option<i64> {
        let tat = self.tram.is_some() && self.chuc.is_none() && !self.linh && self.le.is_some();
        if self.trong() || tat || (self.linh && self.le.is_none()) {
            return None;
        }
        Some(self.tram.unwrap_or(0) * 100 + self.chuc.unwrap_or(0) * 10 + self.le.unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viet_so() {
        assert_eq!(so(4000.0), "4.000");
        assert_eq!(so(2.5), "2");
        assert_eq!(so(-1234567.0), "-1.234.567");
        assert_eq!(so(999.0), "999");
        assert_eq!(ty(9_600_000_000.0), "9,60 tỷ");
        assert_eq!(ty(1_234_560_000_000.0), "1.234,56 tỷ");
        assert_eq!(pt(0.05), "5,0%");
        assert_eq!(pt0(0.32), "32%");
        assert_eq!(dong(150_000_000), "150.000.000 đồng");
    }

    #[test]
    fn doc_so_tien_bang_chu() {
        for (chu, so) in [
            ("Một trăm năm mươi triệu đồng", 150_000_000),
            ("Bằng chữ: Mười bốn triệu đồng chẵn./.", 14_000_000),
            ("Hai tỷ, năm trăm triệu đồng", 2_500_000_000),
            ("Hai tỷ, năm triệu", 2_005_000_000),
            (
                "HAI MƯƠI MỐT TỈ BỐN TRĂM LINH LĂM TRIỆU ĐỒNG VIỆT NAM",
                21_405_000_000,
            ),
            ("một nghìn hai trăm tỷ", 1_200_000_000_000),
            (
                "ba trăm bốn mươi lăm triệu sáu trăm bảy mươi tám nghìn chín trăm mười",
                345_678_910,
            ),
        ] {
            assert_eq!(doc_so_chu(chu), Some(so), "{chu}");
        }
        for chu in [
            "",
            "đồng",
            "150 triệu",
            "hai trăm hai triệu",
            "một triệu hai",
            "hai tỷ rưỡi",
            "năm nghìn triệu",
            "một tỷ tỷ",
            "triệu",
            "hai ba triệu",
            "tỷ",
            "một đồng hai",
            "hai trăm linh triệu",
            "chín trăm triệu tỷ tỷ",
        ] {
            assert_eq!(doc_so_chu(chu), None, "{chu}");
        }
    }

    #[test]
    fn hai_cach_ma_hoa_dau_la_mot() {
        assert_eq!(gon("Trung ta\u{302}m  Lưu trữ "), "Trung tâm Lưu trữ");
    }
}
