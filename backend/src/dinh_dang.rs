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
}
