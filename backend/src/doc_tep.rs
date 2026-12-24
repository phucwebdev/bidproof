//! Nhận biết loại tệp và lấy chữ từ PDF, DOCX. Không đọc bản quét: trang không có chữ thì trả về trang rỗng.
use std::io::{Cursor, Read, Write};

use anyhow::Context;
use quick_xml::Reader;
use quick_xml::events::Event;
use unicode_normalization::UnicodeNormalization;

/// Chặn tệp nén nhỏ nhưng bung ra rất lớn.
const XML_TOI_DA: u64 = 50 * 1024 * 1024;
const NOI_DUNG_DOCX: &str = "word/document.xml";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaiTep {
    Pdf,
    Docx,
}

impl LoaiTep {
    pub fn ma(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
        }
    }

    pub fn tu_ma(ma: &str) -> Option<Self> {
        [Self::Pdf, Self::Docx].into_iter().find(|l| l.ma() == ma)
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        }
    }

    /// Xem nội dung chứ không tin tên tệp.
    pub fn nhan_biet(tep: &[u8]) -> Option<Self> {
        if tep.starts_with(b"%PDF-") {
            return Some(Self::Pdf);
        }
        let zip = zip::ZipArchive::new(Cursor::new(tep)).ok()?;
        zip.index_for_name(NOI_DUNG_DOCX).map(|_| Self::Docx)
    }
}

/// Chữ của từng trang. DOCX không có số trang cố định nên cả tệp là một trang.
pub fn lay_chu(tep: &[u8], loai: LoaiTep) -> anyhow::Result<Vec<String>> {
    let trang = match loai {
        LoaiTep::Pdf => pdf_extract::extract_text_from_mem_by_pages(tep).context("đọc PDF")?,
        LoaiTep::Docx => vec![doc_docx(tep)?],
    };
    Ok(trang.iter().map(|t| lam_sach(t)).collect())
}

/// Đưa dấu về một cách mã hóa, bỏ ký tự điều khiển (Postgres không lưu được U+0000) và dòng trống.
fn lam_sach(s: &str) -> String {
    let s: String = s
        .nfc()
        .map(|c| if c == '\u{a0}' { ' ' } else { c })
        .filter(|&c| c == '\n' || c == '\t' || !c.is_control())
        .collect();
    s.lines()
        .map(|d| d.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn doc_docx(tep: &[u8]) -> anyhow::Result<String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(tep)).context("mở DOCX")?;
    let mut xml = Vec::new();
    zip.by_name(NOI_DUNG_DOCX)
        .context("DOCX thiếu nội dung")?
        .take(XML_TOI_DA + 1)
        .read_to_end(&mut xml)
        .context("giải nén DOCX")?;
    anyhow::ensure!(xml.len() as u64 <= XML_TOI_DA, "DOCX bung ra quá lớn");

    let mut doc = Reader::from_reader(xml.as_slice());
    let (mut chu, mut trong_chu) = (String::new(), false);
    loop {
        match doc.read_event().context("đọc nội dung DOCX")? {
            Event::Start(e) if e.name().as_ref() == "w:t" => trong_chu = true,
            Event::End(e) => match e.name().as_ref() {
                "w:t" => trong_chu = false,
                "w:p" => chu.push('\n'),
                "w:tc" => chu.push(' '),
                _ => {}
            },
            Event::Empty(e) => match e.name().as_ref() {
                "w:br" | "w:cr" => chu.push('\n'),
                "w:tab" => chu.push(' '),
                _ => {}
            },
            Event::Text(t) if trong_chu => chu.push_str(&t),
            Event::GeneralRef(r) if trong_chu => {
                if let Some(c) = r.resolve_char_ref()? {
                    chu.push(c);
                } else {
                    let ten: &str = &r;
                    chu.push_str(
                        quick_xml::escape::resolve_predefined_entity(ten).unwrap_or_default(),
                    );
                }
            }
            Event::Eof => return Ok(chu),
            _ => {}
        }
    }
}

/// Tạo DOCX đơn giản mở được bằng Word, mỗi phần tử là một đoạn.
pub fn tao_docx(doan: &[&str]) -> anyhow::Result<Vec<u8>> {
    const DAU: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    const GOI: &str = "http://schemas.openxmlformats.org/package/2006";
    const VAN_PHONG: &str = "http://schemas.openxmlformats.org";
    let than: String = doan
        .iter()
        .map(|d| {
            let d = quick_xml::escape::escape(*d);
            format!(r#"<w:p><w:r><w:t xml:space="preserve">{d}</w:t></w:r></w:p>"#)
        })
        .collect();
    let phan = [
        (
            "[Content_Types].xml",
            format!(
                r#"{DAU}<Types xmlns="{GOI}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/{NOI_DUNG_DOCX}" ContentType="{}.main+xml"/></Types>"#,
                LoaiTep::Docx.mime()
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"{DAU}<Relationships xmlns="{GOI}/relationships"><Relationship Id="rId1" Type="{VAN_PHONG}/officeDocument/2006/relationships/officeDocument" Target="{NOI_DUNG_DOCX}"/></Relationships>"#
            ),
        ),
        (
            NOI_DUNG_DOCX,
            format!(
                r#"{DAU}<w:document xmlns:w="{VAN_PHONG}/wordprocessingml/2006/main"><w:body>{than}</w:body></w:document>"#
            ),
        ),
    ];
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (ten, chu) in phan {
        zip.start_file(ten, zip::write::SimpleFileOptions::default())?;
        zip.write_all(chu.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}

#[cfg(test)]
mod kiem_thu {
    use super::*;

    #[test]
    fn docx_ra_chu_tung_doan() {
        let t = tao_docx(&["Kính gửi: Trung ta\u{302}m  A & B", "Dòng hai"]).unwrap();
        assert_eq!(LoaiTep::nhan_biet(&t), Some(LoaiTep::Docx));
        assert_eq!(
            lay_chu(&t, LoaiTep::Docx).unwrap(),
            ["Kính gửi: Trung tâm A & B\nDòng hai"]
        );
    }

    #[test]
    fn khong_tin_ten_tep() {
        assert_eq!(LoaiTep::nhan_biet(b"MZ..."), None);
        assert_eq!(LoaiTep::nhan_biet(b""), None);
        assert_eq!(LoaiTep::nhan_biet(b"PK\x03\x04bua"), None);
        assert_eq!(LoaiTep::nhan_biet(b"%PDF-1.7 hong"), Some(LoaiTep::Pdf));
        assert!(lay_chu(b"PK bua", LoaiTep::Docx).is_err());
    }
}
