# BidProof backend

Rust (axum, sqlx, minijinja). Đây là nơi duy nhất tính ngày, tiền, xếp nhân sự và kết luận; frontend Next.js chỉ hiển thị.

```bash
cargo run                          # máy chủ ở http://127.0.0.1:8000
cargo test                         # kiểm thử; Postgres chỉ chạy khi có TEST_DATABASE_URL
cargo run -- nap-mau               # tạo bảng và nạp gói mẫu vào DATABASE_URL
cargo run -- nap-goi <thư mục>    # nạp kho gói thầu đã qua từ CSV, chạy lại không bị trùng
cargo run -- migrate               # chỉ chạy migration
cargo run -- xuat-demo demo.html   # gộp giao diện Jinja thành một tệp, dùng dữ liệu mẫu
cargo run -- thu-thap              # thu tin đấu thầu một lượt rồi thoát (cron, CronJob)
cargo run -- tach-lai              # tách lại loại, tỉnh, giá trị, nhà thầu cho mọi tin đã lưu
```

Kiểm thử Postgres xóa sạch các bảng của database trong `TEST_DATABASE_URL`, nên chỉ trỏ vào database dùng riêng để thử, không trỏ vào Supabase.

## Biến môi trường

| Biến | Mặc định | Việc |
|---|---|---|
| `DATABASE_URL` | trống | Chuỗi Postgres. Trống thì chạy bằng dữ liệu mẫu trong bộ nhớ |
| `DB_MAX_CONN` | 10 | Số kết nối tối đa mỗi tiến trình |
| `BIDPROOF_AI` | `tat` | `gemini` bật agent rà thông báo và lập bảng yêu cầu bằng Gemini |
| `GEMINI_API_KEY` | trống | Khóa Gemini. Trống thì agent chạy bản tìm từ khóa. Không ghi vào repo |
| `GEMINI_MODEL` | `gemini-3.5-flash-lite` | Tên mô hình |
| `BIDPROOF_AI_GIOI_HAN_NGAY` | 20 | Số lượt AI mỗi người mỗi ngày. Một lượt agent gọi Gemini nhiều lần |
| `BIDPROOF_CACHE_GIAY` | 30 | Giữ dữ liệu một gói trong bộ nhớ bao lâu; ghi gì thì xóa ngay |
| `BIDPROOF_MIGRATE` | 1 | `0` thì không chạy migration lúc khởi động |
| `BIDPROOF_NAP_MAU` | 0 | `1` thì nạp gói mẫu nếu chưa có |
| `HOST`, `PORT` | 127.0.0.1, 8000 | Địa chỉ nghe |
| `BIDPROOF_VNPT` | `mau` | Dịch vụ VNPT; hiện chỉ có bản mẫu |
| `BIDPROOF_THU_THAP` | 1 | `0` thì máy chủ không tự thu tin đấu thầu (vẫn đẩy sự kiện SSE khi nơi khác thu) |
| `BIDPROOF_THU_GIAY` | 300 | Chu kỳ thu mỗi nguồn, tối thiểu 60; feed khai `<ttl>` dài hơn thì theo `<ttl>` |

## Mã nguồn

```
src/
  main.rs        chạy máy chủ, lệnh nap-mau, nap-luong-mau, migrate, xuat-demo, kiem-tra-song
  web.rs         API cho frontend (/api/du-lieu, /api/hoi-dap), API ghi, giao diện Jinja cũ, tệp tĩnh
  kho.rs         Postgres hoặc dữ liệu mẫu trong bộ nhớ, bộ đệm
  tinh_toan.rs   gom kết quả các quy tắc cho một trang hoặc một lần gọi API
  mo_hinh.rs     kiểu dữ liệu dùng chung
  doc_tep.rs     lấy chữ từng trang từ PDF và DOCX
  nop.rs         nộp tệp, đọc nền, soi, trả lời nghi vấn, duyệt
  luong_mau.rs   tệp nộp và thư viện mẫu cho lệnh nap-luong-mau
  thu_vien.rs    thư viện đề phòng: cất bản thay thế, lấy ra nộp
  tham_muu.rs    kho gói đã qua, API Tham mưu, nạp CSV; phép tính ở quy_tac/tham_muu.rs
  quy_tac/       tính hạn, so tên và số tiền, xếp người, dự trù, điểm nghi vấn
  vnpt.rs        SmartReader, SmartBot, eKYC: khung chung và bản mẫu
  xuat_demo.rs   gộp mọi trang Jinja thành một tệp
  thu_thap/      thu tin đấu thầu: nguồn, đọc RSS, tách thông tin, lưu Postgres, API và SSE
templates/, static/   giao diện Jinja cũ, nhúng vào binary lúc biên dịch
migrations/       lược đồ Postgres
du_lieu_mau/      gói thầu dùng để chạy thử
du_lieu_cong_khai/ số liệu thật từ báo và trang bán hàng, có nguồn
tests/
```

JSON của `/api/du-lieu` giữ đúng dạng của bản FastAPI trước đây, kiểu nằm ở `frontend/src/lib/types.ts`. Đổi tên hay bỏ trường nào thì sửa cả hai nơi.

## Nộp, soi và duyệt giấy tờ

Mỗi dòng trong bảng yêu cầu là một đầu giấy tờ. Trưởng phòng hoặc chủ dự án giao cho một người, người đó nộp tệp, máy đọc nền rồi ghi nghi vấn, xử lý xong thì người khác duyệt. Mã nằm ở `src/nop.rs`, quy tắc soi ở `src/quy_tac/soi.rs`, đọc số từ chữ ở `src/quy_tac/doc_so_lieu.rs`.

- Trạng thái tính từ lần nộp mới nhất: `chua_nop`, `dang_doc`, `con_nghi_van`, `cho_duyet`, `da_duyet`.
- Mức nghi vấn: `do` đang trượt, `vang` đạt nhưng đổi là hỏng, `xam` chưa rõ, `dat`. Đỏ chỉ hết khi nộp bản khác hoặc sửa số máy đọc sai. Dòng có `can_tra_loi` phải được người nộp trả lời.
- Số đọc từ thư bảo lãnh và chứng nhận phải được người nộp kiểm lại (`da_kiem_so`) trước khi chờ duyệt.
- Không ai duyệt giấy tờ mình nộp hoặc được giao. Chủ dự án có quyền giao và duyệt chỉ trong gói của mình.
- Duyệt xong thì thư bảo lãnh thay thư đang có của gói, giấy khác vào kho, nên bảng yêu cầu đổi ngay.
- Soi theo gói đã áp văn bản sửa đổi. Trước khi duyệt máy soi lại một lần.
- Trang không có chữ được ghi là bản quét và để người xem; chưa có phần đọc bản quét.

| API | Việc | Ai làm được |
|---|---|---|
| `GET /api/goi/{ma}/nop` | Các đầu giấy tờ, tệp mới nhất, số liệu, nghi vấn | Người trong gói, phòng khác chỉ thấy phần mình |
| `POST /api/goi/{ma}/yeu-cau/{yc}/tep?ten=` | Nộp tệp, thân yêu cầu là chính tệp, PDF hoặc DOCX tối đa 20 MB | Người được giao |
| `POST /api/goi/{ma}/tep?ten=` | Tải hồ sơ mời thầu | `sua_yeu_cau` |
| `GET /api/tep/{id}` | Mở tệp gốc | Người thấy đầu giấy tờ đó |
| `PUT /api/tep/{id}/so-lieu` | Xác nhận hoặc sửa số: `{"bao_lanh": {...}}` hoặc `{"het_han", "khong_thoi_han"}` | Người được giao |
| `PUT /api/nghi-van/{id}` | `{"tra_loi"}` | Người được giao |
| `PUT /api/goi/{ma}/yeu-cau/{yc}/duyet` | `{"tep_id", "dat", "ghi_chu"}`, trả lại thì phải ghi lý do | `duyet_giay_to` |
| `PUT /api/goi/{ma}/yeu-cau/{yc}/phu-trach` | `{"nguoi_dung_id", "han_nop"}` | `phan_cong` |
| `PUT /api/goi/{ma}/thanh-vien/{id}/chu-du-an` | `{"co"}` | Trưởng phòng |

## Thư viện đề phòng

Bản thay thế cất sẵn, mã ở `src/thu_vien.rs`. Một bản thay được cho mọi yêu cầu cần giấy tờ cùng tên, hoặc chỉ cho một gói nếu có `goi`.

| Loại | Là gì | Lấy ra được khi |
|---|---|---|
| `ban_that` | Giấy thật, ví dụ chứng nhận còn hạn khác | Có tệp, còn hạn đến ngày đóng thầu |
| `ban_soan` | Văn bản công ty tự viết | Thêm điều kiện: người khác đã duyệt |
| `can_xin` | Phải xin ngân hàng hoặc nơi cấp | Có tệp, lúc đó thành `ban_that` |

Trạng thái: `can_xin`, `chua_co_tep`, `cho_duyet`, `bi_tra_lai`, `het_han`, `san_sang`. Lấy ra dùng thì thành một lần nộp mới, máy soi lại và phải duyệt lại. Máy chưa tự soạn bản nào.

| API | Việc | Ai làm được |
|---|---|---|
| `GET /api/thu-vien?goi=` | Các bản người này được xem, bỏ `goi` để xem hết | Mọi người, theo phần việc |
| `POST /api/thu-vien` | `{"loai", "giay_to", "goi", "dung_khi", "het_han", "nguoi_dung_id", "han"}` | `them_giay_to`, giao cho người khác cần `phan_cong` |
| `POST /api/thu-vien/{id}/tep?ten=` | Tải hoặc thay tệp, thân yêu cầu là chính tệp | Người thêm hoặc người được giao |
| `GET /api/thu-vien/{id}/tep` | Mở tệp | Người thấy bản đó |
| `PUT /api/thu-vien/{id}/duyet` | `{"ma_bam", "dat", "ghi_chu"}` | `duyet_giay_to`, không phải người thêm |
| `DELETE /api/thu-vien/{id}` | Xóa khỏi thư viện, lần đã nộp vẫn giữ tệp | Người thêm hoặc người duyệt |
| `POST /api/goi/{ma}/yeu-cau/{yc}/thay` | `{"thu_vien_id"}` | Người được giao yêu cầu |

`GET /api/goi/{ma}/nop` trả thêm `du_phong` cho từng đầu giấy tờ: các bản hợp tên, `dung_duoc` là lấy ra được ngay.

## Tham mưu

Bốn tab của trang Tìm hiểu cùng tính từ kho gói đã qua (`goi_cong_khai`, `goi_cong_khai_nha_thau`). Kho chỉ biết bên trúng, không biết bên trượt, nên không bao giờ hiện tỷ lệ thắng. Gói mẫu chỉ so với gói mẫu, gói thật chỉ so với gói thật.

- **Đối thủ:** cộng điểm mỗi gói cùng nghề mà công ty từng trúng trước ngày đóng thầu. Cùng bên mời thầu nhân 20, cùng tỉnh nhân 8, cùng loại việc nhân 2, cùng hình thức nhân 2; giá gói càng lệch thì càng nhẹ. Tên chung như "Liên danh Số hóa" không tính là một công ty.
- **Gói tương tự:** cùng loại việc, cùng hình thức, giá từ 0,5 đến 2 lần. Dưới 10 gói thì nới từng bước và ghi rõ đã nới gì. Không trộn chỉ định thầu với đấu thầu. Dưới 5 gói thì không đưa khoảng giảm giá.
- **Đối tác và dự trù:** lấy các yêu cầu còn thiếu mà bên khác bù được, tìm bên có căn cứ, rồi so tự làm, liên danh và thuê ngoài. Thuế, báo cáo tài chính, tư cách và bảo lãnh thì không bên nào bù thay được. Thiếu một con số thì không ra tổng.
- **Bên mời thầu:** lịch sử mua sắm, điểm cần hỏi và liên hệ của cơ quan. Không nhận số di động.

| API | Thân | Quyền |
|---|---|---|
| `GET /api/goi/{ma}/tham-muu?sua_doi=&hinh_thuc=&bo=` | `bo` là id các gói bỏ khỏi phép tính, cách nhau dấu phẩy | Xem được gói; phần nào không đủ quyền thì trả `null` hoặc rỗng |
| `PUT /api/goi/{ma}/danh-dau` | `{"ten", "vai"}` | `sua_tim_hieu` |
| `POST .../lien-he`, `DELETE .../lien-he/{id}` | Bắt buộc có nguồn | `sua_tim_hieu` |
| `PUT .../phuong-an/{lien_danh\|thue_ngoai}`, `PUT .../phuong-an/{pa}/chon` | Đối tác, hạng mục, phần nhận hoặc đơn giá | `sua_tim_hieu` và `xem_gia` |

Một công ty không thể vừa là đối thủ vừa là đối tác của cùng gói (trả 409).

`nap-goi` đọc các tệp CSV của bộ dữ liệu dự án. Dữ liệu thật chưa rõ giấy phép thì không đưa vào repo này.

## Xem thử trọn luồng

`bidproof nap-luong-mau` nạp tệp nộp và bản dự phòng mẫu vào gói mẫu, dưới tên từng nhân viên mẫu: có giấy chưa nộp, còn nghi vấn, chờ duyệt, bị trả lại, đã duyệt. Tệp nào cũng ghi rõ là giấy tờ mẫu. Lệnh chỉ chạy tay và bỏ qua nếu gói mẫu đã có tệp. Đặt mật khẩu bằng `BIDPROOF_TAI_KHOAN` rồi đăng nhập từng người để xem đúng phần của họ.

## Thu thập tin thầu

Máy chủ tự đọc RSS công khai của Báo Đấu thầu (cơ quan của Bộ Tài chính; robots.txt cho phép, feed khai `<ttl>5</ttl>`): [Đấu thầu](https://baodauthau.vn/rss/dau-thau-2.rss), [Hồ sơ nhà thầu](https://baodauthau.vn/rss/ho-so-nha-thau-57.rss), [Đấu giá](https://baodauthau.vn/rss/dau-gia-16.rss), [Dự án đầu tư](https://baodauthau.vn/rss/dau-tu-3.rss). Không dùng muasamcong.mof.gov.vn vì API tìm kiếm của trang đó đòi token reCAPTCHA mỗi lần gọi.

- Chỉ chạy khi có `DATABASE_URL`. `BIDPROOF_THU_THAP` khác `0` thì lúc khởi động mỗi feed có một vòng riêng: lượt đầu chạy ngay, các feed lệch nhau 7 giây, sau đó mỗi `BIDPROOF_THU_GIAY` giây cộng lệch ngẫu nhiên tới 15 giây. Gửi `If-None-Match` theo ETag lần trước. Lỗi tải thì chờ 1, 2, 4... phút, tối đa 1 giờ. User-Agent: `BidProofBot/0.1 (+thu thap tin dau thau cong khai)`, timeout 20 giây, feed quá 5 MB thì bỏ.
- Nhiều pod cùng thu không sao: `link` là khóa duy nhất, ghi bằng `on conflict (link) do nothing`. Muốn chỉ một nơi thu thì đặt `BIDPROOF_THU_THAP=0` cho Deployment và chạy `bidproof thu-thap` bằng CronJob; lệnh trả mã lỗi khi mọi nguồn đều lỗi.
- Mỗi lượt của mỗi feed ghi một dòng `lan_thu` (kể cả lỗi, ghi ở cột `loi`); dòng cũ hơn 30 ngày tự xóa.
- Trigger Postgres gọi `pg_notify('tin_thau_moi', id)` và `pg_notify('lan_thu_moi', id)`. Mỗi máy chủ LISTEN hai kênh này bằng một kết nối riêng rồi phát qua SSE, nên mọi pod đều đẩy tin mới, kể cả tin do CronJob thu. Pooler kiểu transaction (cổng 6543) không giữ LISTEN; dùng Session pooler như đã dặn ở `DATABASE_URL`.

`loai`, `tinh`, `gia_tri_dong`, `nha_thau` do `thu_thap/tach.rs` đọc từ tiêu đề và tóm tắt bằng quy tắc, chưa ai xác nhận, nên mỗi tin có `"tach_tu_dong": true`. Không chắc thì để `null` (loại thì `khac`): ví dụ tiêu đề nêu hai tỉnh, "đường Hồ Chí Minh", tên phường trùng tên tỉnh, "Liên danh 3 thành viên" (không phải tên). Tỉnh trả về theo 34 tỉnh, thành sau sắp xếp 2025, tên tỉnh cũ đứng sau chữ "tỉnh" được quy về tỉnh mới; TP. Hồ Chí Minh ghi `TP.HCM`. "hơn 12 tỷ", "gần 300 tỷ" lấy đúng con số nêu. Đổi quy tắc thì tăng `PHIEN_BAN` trong `tach.rs` rồi chạy `bidproof tach-lai`.

### API

Không có `DATABASE_URL` thì các API dưới vẫn trả 200 với dữ liệu rỗng và `"co_csdl": false`. Tham số sai trả 422 `{ "loi": "..." }`.

`GET /api/tin-thau?q=&loai=&tinh=&tu=YYYY-MM-DD&den=YYYY-MM-DD&trang=1&so=30`

- `q`: tìm không phân biệt hoa thường trong tiêu đề, tóm tắt, nhà thầu (tối đa 200 ký tự). `loai`: `trung_thau`, `moi_thau`, `chi_dinh`, `dau_gia`, `khac`. `tinh`: đúng tên như trong `theo_tinh`, ví dụ `Hà Nội`, `TP.HCM`. `tu`, `den`: ngày đăng theo giờ Việt Nam, tính cả hai đầu. `so` tối đa 100.
- Sắp theo `dang_luc` mới nhất trước.

```json
{
  "tong": 204, "trang": 1, "so": 30, "co_csdl": true,
  "muc": [{
    "id": 12, "nguon": "baodauthau.vn", "chuyen_muc": "Đấu thầu",
    "tieu_de": "Đầu tư Kinh doanh Điện lực TP.HCM trúng gói thầu cải tạo lưới điện trung thế 26,546 tỷ đồng",
    "tom_tat": "Công ty CP Đầu tư Kinh doanh Điện lực Thành phố Hồ Chí Minh vừa được ...",
    "link": "https://baodauthau.vn/...-post216415.html",
    "anh": "https://cdn.baodauthau.vn/images/.../bai-2.jpg.avif",
    "dang_luc": "2026-12-23T09:33:43Z", "thu_luc": "2026-12-23T13:40:02.512Z",
    "loai": "trung_thau", "tinh": "TP.HCM", "gia_tri_dong": 26546000000,
    "nha_thau": "Đầu tư Kinh doanh Điện lực TP.HCM", "tach_tu_dong": true
  }]
}
```

`anh`, `tinh`, `gia_tri_dong`, `nha_thau` có thể `null`. Thời điểm là RFC 3339 theo UTC.

`GET /api/tin-thau/thong-ke`

```json
{
  "tong": 204, "hom_nay": 31,
  "theo_loai": [{ "loai": "trung_thau", "so": 74 }],
  "theo_tinh": [{ "tinh": "Hà Nội", "so": 30, "tong_gia_tri": 2650000000000 }],
  "theo_ngay": [{ "ngay": "2026-12-10", "so": 0 }],
  "lan_thu_cuoi": { "nguon": "baodauthau/dau-tu", "bat_dau": "...", "ket_thuc": "...", "so_doc": 50, "so_moi": 0, "loi": null },
  "dang_thu": false, "chu_ky_giay": 300, "co_csdl": true, "tu_thu": true
}
```

- `theo_loai` sắp theo số tin giảm dần. `theo_tinh` là 15 tỉnh nhiều tin nhất; `tong_gia_tri` (đồng) chỉ cộng giá trị tách được của tin trúng thầu, chỉ định, mời thầu.
- `theo_ngay` luôn đủ 14 ngày (giờ Việt Nam), cũ trước, hôm nay cuối, ngày không có tin thì `so: 0`.
- `lan_thu_cuoi` là lượt gần nhất của bất kỳ nguồn nào, `null` nếu chưa thu lần nào. `hom_nay` đếm theo ngày đăng.
- `dang_thu`: máy chủ trả lời đang tải một feed. `tu_thu`: máy chủ này có chạy vòng thu định kỳ.

`GET /api/tin-thau/su-kien` (Server-Sent Events, không nén, keep-alive mỗi 15 giây bằng dòng chú thích `: song`)

- `event: tin`, `id: <id>`, `data:` một tin như trong `muc` ở trên.
- `event: lan_thu`, `data:` như `lan_thu_cuoi`, gửi sau mỗi lượt của mỗi feed.
- `event: tre`, `data:` số sự kiện bị lỡ vì trình duyệt đọc chậm; nhận thì tải lại `/api/tin-thau`.
- Kết nối lại sau 5 giây (`retry`). Sự kiện xảy ra lúc mất kết nối không được gửi bù, nên sau khi nối lại nên tải lại danh sách.

## Hiệu năng

Template, CSS, JS và dữ liệu công khai được nhúng vào binary. Mỗi lần nạp một gói chỉ tốn một truy vấn: Postgres gộp sẵn gói thầu, yêu cầu, giấy tờ, nhân sự và trạng thái thành JSON. Kết quả được giữ trong bộ nhớ (`BIDPROOF_CACHE_GIAY`), ghi gì thì xóa ngay. Nếu chạy nhiều bản máy chủ cùng lúc, bản khác có thể thấy dữ liệu cũ tối đa bằng thời gian giữ đó. Trang được nén brotli hoặc gzip, tệp tĩnh được trình duyệt giữ một năm, đổi nội dung thì đổi tham số `?v=`.

Đo trên máy phát triển, dữ liệu mẫu, 8 kết nối, xoay vòng 5 trang Jinja: 3.700 yêu cầu/giây, trung vị 2 ms. Bản FastAPI trước đây: 200 yêu cầu/giây, trung vị 37 ms.
