//! Đọc RSS 2.0: lấy các mục `<item>` (tiêu đề, liên kết, tóm tắt, ảnh, thời điểm đăng) và `<ttl>`.
//! Hàm thuần, không gọi mạng; phần tải nằm ở `mod.rs`.
use std::sync::LazyLock;

use anyhow::Context;
use chrono::{DateTime, FixedOffset};
use quick_xml::Reader;
use quick_xml::events::Event;
use regex::Regex;

use super::tach::chuan_hoa;

/// Một mục trong feed, đã bỏ thẻ HTML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MucRss {
    pub tieu_de: String,
    pub link: String,
    pub tom_tat: String,
    pub anh: Option<String>,
    pub chuyen_muc: Option<String>,
    pub dang_luc: Option<DateTime<FixedOffset>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Feed {
    pub ten: String,
    /// Phút, theo thẻ `<ttl>`.
    pub ttl_phut: Option<u32>,
    pub muc: Vec<MucRss>,
}

#[derive(Default)]
struct MucTho {
    title: String,
    link: String,
    guid: String,
    description: String,
    pub_date: String,
    category: String,
    thumb: String,
    image: String,
}

pub fn doc_feed(xml: &str) -> anyhow::Result<Feed> {
    // Không cắt khoảng trắng ở đây: "A &amp; B" về thành ba sự kiện, cắt thì mất dấu cách.
    // Mọi chuỗi được `chuan_hoa` sau.
    let mut r = Reader::from_str(xml);
    let mut feed = Feed::default();
    // Đường thẻ từ gốc, ví dụ ["rss", "channel", "item", "title"].
    let mut duong: Vec<String> = Vec::new();
    let mut chu = String::new();
    let mut muc: Option<MucTho> = None;
    let mut co_rss = false;
    loop {
        let su_kien = r
            .read_event()
            .with_context(|| format!("XML lỗi ở byte {}", r.buffer_position()))?;
        match su_kien {
            Event::Start(e) => {
                let ten = e.local_name().as_ref().to_string();
                co_rss |= ten == "rss" || ten == "channel";
                if ten == "item" {
                    muc = Some(MucTho::default());
                }
                duong.push(ten);
                chu.clear();
            }
            Event::Empty(_) => {}
            Event::Text(t) => chu.push_str(&t.xml10_content()),
            Event::CData(c) => chu.push_str(&c.xml10_content()),
            Event::GeneralRef(g) => {
                if let Some(c) = g.resolve_char_ref()? {
                    chu.push(c);
                } else if let Some(s) = quick_xml::escape::resolve_predefined_entity(&g) {
                    chu.push_str(s);
                }
            }
            Event::End(_) => {
                let ten = duong.pop().unwrap_or_default();
                let cha = duong.last().map(String::as_str);
                let gia_tri = std::mem::take(&mut chu);
                match (cha, ten.as_str()) {
                    (Some("item"), _) => {
                        if let Some(m) = muc.as_mut() {
                            let o = match ten.as_str() {
                                "title" => &mut m.title,
                                "link" => &mut m.link,
                                "guid" => &mut m.guid,
                                "description" => &mut m.description,
                                "pubDate" => &mut m.pub_date,
                                "category" => &mut m.category,
                                "thumb" => &mut m.thumb,
                                "image" => &mut m.image,
                                _ => continue,
                            };
                            *o = gia_tri;
                        }
                    }
                    (_, "item") => {
                        if let Some(m) = muc.take().and_then(hoan_thien) {
                            feed.muc.push(m);
                        }
                    }
                    (Some("channel"), "title") => feed.ten = chuan_hoa(&gia_tri),
                    (Some("channel"), "ttl") => feed.ttl_phut = gia_tri.trim().parse().ok(),
                    _ => {}
                }
            }
            Event::Eof => {
                anyhow::ensure!(duong.is_empty(), "XML dừng giữa chừng, thiếu thẻ đóng");
                break;
            }
            _ => {}
        }
    }
    anyhow::ensure!(co_rss, "không phải RSS: thiếu thẻ <rss>/<channel>");
    Ok(feed)
}

fn la_http(s: &str) -> bool {
    s.starts_with("https://") || s.starts_with("http://")
}

fn hoan_thien(m: MucTho) -> Option<MucRss> {
    let link = [m.link.trim(), m.guid.trim()]
        .into_iter()
        .find(|s| la_http(s))?
        .to_string();
    let tieu_de = chuan_hoa(&m.title);
    if tieu_de.is_empty() {
        return None;
    }
    let anh = [m.thumb.trim(), m.image.trim()]
        .into_iter()
        .find(|s| la_http(s))
        .map(str::to_string)
        .or_else(|| anh_trong_html(&m.description));
    let chuyen_muc = Some(chuan_hoa(&m.category)).filter(|s| !s.is_empty());
    Some(MucRss {
        tieu_de,
        link,
        tom_tat: tom_tat(&m.description),
        anh,
        chuyen_muc,
        dang_luc: doc_ngay(&m.pub_date),
    })
}

/// RFC 2822; nhiều trang (kể cả Báo Đấu thầu) viết múi giờ có dấu hai chấm: `+07:00`.
pub fn doc_ngay(s: &str) -> Option<DateTime<FixedOffset>> {
    let s = s.trim();
    DateTime::parse_from_rfc2822(s)
        .or_else(|_| DateTime::parse_from_str(s, "%a, %d %b %Y %H:%M:%S %:z"))
        .or_else(|_| DateTime::parse_from_rfc3339(s))
        .ok()
}

static ANH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<img[^>]*\ssrc\s*=\s*["']([^"']+)["']"#).unwrap());
static THE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());
static BO_SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<(script|style)\b.*?</(script|style)\s*>").unwrap());
/// Dòng đầu "(BĐT) - " của mọi bài Báo Đấu thầu.
static DAU_BAI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\((?:BĐT|ĐT)\)\s*[-–—]\s*").unwrap());

fn anh_trong_html(html: &str) -> Option<String> {
    let src = giai_thuc_the(&ANH.captures(html)?[1]);
    la_http(&src).then_some(src)
}

/// Chữ thuần của phần mô tả: bỏ thẻ, giải thực thể HTML, bỏ "(BĐT) - " ở đầu.
pub fn tom_tat(html: &str) -> String {
    let html = BO_SCRIPT.replace_all(html, " ");
    let chu = THE.replace_all(&html, " ");
    let chu = chuan_hoa(&giai_thuc_the(&chu));
    DAU_BAI.replace(&chu, "").into_owned()
}

/// Thực thể HTML hay gặp trong tóm tắt và số `&#...;`. Thực thể lạ giữ nguyên.
pub fn giai_thuc_the(s: &str) -> String {
    let mut ra = String::with_capacity(s.len());
    let mut con = s;
    while let Some(i) = con.find('&') {
        ra.push_str(&con[..i]);
        con = &con[i..];
        let Some(j) = con
            .char_indices()
            .take(12)
            .find_map(|(j, c)| (c == ';').then_some(j))
        else {
            ra.push('&');
            con = &con[1..];
            continue;
        };
        let ten = &con[1..j];
        let ky_tu = match ten {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            "ndash" => Some('–'),
            "mdash" => Some('—'),
            "hellip" => Some('…'),
            "ldquo" => Some('“'),
            "rdquo" => Some('”'),
            "lsquo" => Some('‘'),
            "rsquo" => Some('’'),
            _ => ten
                .strip_prefix("#x")
                .or_else(|| ten.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| ten.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ky_tu {
            Some(c) => {
                ra.push(c);
                con = &con[j + 1..];
            }
            None => {
                ra.push('&');
                con = &con[1..];
            }
        }
    }
    ra.push_str(con);
    ra
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAU: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?><rss xmlns:atom="http://www.w3.org/2005/Atom" version="2.0"><channel><title>Đấu thầu</title><link>https://baodauthau.vn/dau-thau/</link><ttl>5</ttl><image><url>https://cnd.baodauthau.vn/a.jpg</url><title>Báo Đấu thầu</title><link>https://baodauthau.vn</link></image><item><title><![CDATA[Đầu tư Kinh doanh Điện lực TP.HCM trúng gói thầu cải tạo lưới điện trung thế 26,546 tỷ đồng]]></title><description><![CDATA[<a href="https://baodauthau.vn/x-post216415.html"><img src="https://cdn.baodauthau.vn/images/bai-2.jpg.avif"/></a><p>(BĐT) -&nbsp;Công ty CP Đầu tư Kinh doanh Điện lực Thành phố Hồ Chí Minh vừa được lựa chọn &amp; ký hợp đồng.</p>]]></description><pubDate>Wed, 23 Dec 2026 16:33:43 +07:00</pubDate><guid>https://baodauthau.vn/x-post216415.html</guid><atom:link href="https://baodauthau.vn/x-post216415.html" rel="self" type="application/rss+xml"/><link>https://baodauthau.vn/x-post216415.html</link><category><![CDATA[Đấu thầu]]></category></item><item><title>A &amp; B trúng thầu</title><guid>https://baodauthau.vn/y.html</guid><pubDate>khong ro</pubDate></item><item><title><![CDATA[Không có liên kết]]></title></item></channel></rss>"#;

    #[test]
    fn doc_feed_mau() {
        let f = doc_feed(MAU).unwrap();
        assert_eq!(f.ten, "Đấu thầu");
        assert_eq!(f.ttl_phut, Some(5));
        assert_eq!(f.muc.len(), 2, "mục không có liên kết bị bỏ");
        let m = &f.muc[0];
        assert!(
            m.tieu_de
                .starts_with("Đầu tư Kinh doanh Điện lực TP.HCM trúng")
        );
        assert_eq!(m.link, "https://baodauthau.vn/x-post216415.html");
        assert_eq!(
            m.anh.as_deref(),
            Some("https://cdn.baodauthau.vn/images/bai-2.jpg.avif")
        );
        assert_eq!(
            m.tom_tat,
            "Công ty CP Đầu tư Kinh doanh Điện lực Thành phố Hồ Chí Minh vừa được lựa chọn & ký hợp đồng."
        );
        assert_eq!(m.chuyen_muc.as_deref(), Some("Đấu thầu"));
        assert_eq!(
            m.dang_luc.unwrap().to_rfc3339(),
            "2026-12-23T16:33:43+07:00"
        );
        let m = &f.muc[1];
        assert_eq!(m.tieu_de, "A & B trúng thầu");
        assert_eq!(
            m.link, "https://baodauthau.vn/y.html",
            "thiếu <link> thì dùng <guid>"
        );
        assert_eq!(m.dang_luc, None);
    }

    #[test]
    fn khong_phai_rss() {
        assert!(doc_feed("<html><body>lỗi</body></html>").is_err());
        assert!(doc_feed("<rss><channel><item>").is_err());
    }

    #[test]
    fn ngay_nhieu_kieu() {
        for s in [
            "Wed, 23 Dec 2026 14:38:00 +07:00",
            "Wed, 23 Dec 2026 14:38:00 +0700",
            "2026-12-23T14:38:00+07:00",
        ] {
            assert_eq!(
                doc_ngay(s).unwrap().to_rfc3339(),
                "2026-12-23T14:38:00+07:00",
                "{s}"
            );
        }
    }

    #[test]
    fn thuc_the() {
        assert_eq!(
            giai_thuc_the("a&nbsp;b &#39;c&#x27; &foo; & d"),
            "a\u{a0}b 'c' &foo; & d"
        );
    }
}
