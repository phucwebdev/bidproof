# BidProof

Công cụ cho nhân viên phòng đấu thầu ở công ty số hóa tài liệu: biết gói thầu cần giấy tờ gì, công ty còn thiếu gì, phải xin ai và chỗ nào sai trước khi nộp. Bài dự thi VNPT AI Hackathon 2026 của đội AI Match, Track 1, đề 6.

## Hiện có gì

Máy chủ viết bằng Rust (axum), dữ liệu lưu trong Postgres của Supabase. Đang chạy trên một gói thầu giả.

| Phần | Tình trạng |
|---|---|
| Rà thư bảo lãnh: tên, số tiền, ngày hiệu lực, hạn | Chạy được, có kiểm thử |
| Xếp nhân sự, mỗi người một vai trò | Chạy được, có kiểm thử |
| Tính lại khi có văn bản sửa đổi | Chạy được với sửa đổi mẫu |
| Tìm hiểu gói thầu: thị trường, bên mời thầu, dự trù, báo giá, điểm cần xác minh | Chạy được, có kiểm thử. Thị trường, đơn giá tham khảo và giá máy quét là số thật kèm nguồn, còn lại là số mẫu |
| Lưu dữ liệu | Postgres (Supabase). Trạng thái việc, trạng thái điểm cần xác minh và giấy tờ thêm tay được lưu qua API |
| Giao diện | Lọc, xem chi tiết, đổi trạng thái việc, thêm giấy tờ |
| Tải tệp lên, tách yêu cầu | Chưa làm |
| Đăng nhập, phân quyền | Chưa làm: ai mở được trang thì ghi được |
| SmartReader, SmartBot, eKYC | Mới có bản mẫu, chưa gọi API thật |

Việc tiếp theo nằm ở [docs/viec-can-lam.md](docs/viec-can-lam.md).

## Chạy thử

Cần Rust bản stable mới (đã thử với 1.100).

```bash
cargo run
```

Mở http://127.0.0.1:8000, bấm "Áp dụng sửa đổi" để thấy hạn bảo lãnh đổi theo ngày đóng thầu mới. Không đặt `DATABASE_URL` thì máy chủ chạy bằng dữ liệu mẫu trong bộ nhớ, sửa gì cũng mất khi tắt.

Chạy kiểm thử bằng `cargo test`. Kiểm thử Postgres chỉ chạy khi có `TEST_DATABASE_URL` và sẽ xóa sạch các bảng của database đó, nên chỉ trỏ vào database dùng riêng để thử.

Muốn gửi bản xem thử cho người không cài gì thì gộp mọi trang thành một tệp:

```bash
cargo run -- xuat-demo demo.html
```

## Nối Supabase

1. Tạo dự án Supabase, vào Project Settings > Database > Connection string, chọn **Session pooler** (cổng 5432). Không dùng Transaction pooler (cổng 6543) vì sqlx cần prepared statement.
2. Chép `.env.example` thành `.env`, điền `DATABASE_URL`.
3. Tạo bảng và nạp gói thầu mẫu:

   ```bash
   cargo run -- nap-mau
   ```

4. `cargo run`. Máy chủ tự chạy migration khi khởi động, tắt bằng `BIDPROOF_MIGRATE=0`.

Mọi bảng đều bật RLS mà không có policy, nên REST API công khai của Supabase (khóa anon) không đọc hay ghi được gì. Chỉ máy chủ Rust truy cập qua kết nối Postgres.

## API

| Phương thức | Đường dẫn | Việc |
|---|---|---|
| GET | `/api/goi` | Danh sách gói thầu |
| GET | `/api/goi/{ma}?sua_doi=true` | Bảng yêu cầu, rà bảo lãnh, xếp nhân sự, dự trù, điểm nghi vấn đã tính sẵn |
| PUT | `/api/goi/{ma}/trang-thai` | Lưu trạng thái, thân `{"khoa": "YC-03", "gia_tri": "Đã gửi"}` |
| GET, POST | `/api/giay-to` | Xem, thêm giấy tờ vào kho chung |
| GET | `/healthz`, `/readyz` | Máy chủ còn sống; còn kết nối được database |

## CI/CD

`.github/workflows/ci-cd.yml` chạy mỗi lần đẩy mã và mỗi pull request:

1. `cargo fmt`, `clippy`, `cargo test` với Postgres 17 thật.
2. Dựng ảnh Docker. Pull request chỉ dựng thử; nhánh `main` đẩy lên `ghcr.io/<chủ repo>/bidproof`.
3. Trên `main`, môi trường `production`: chạy migration trên Supabase rồi gọi deploy hook. Bước nào thiếu secret thì bỏ qua.

Secret cần đặt trong Settings > Environments > production:

| Secret | Giá trị |
|---|---|
| `SUPABASE_DATABASE_URL` | Chuỗi kết nối Session pooler của Supabase |
| `DEPLOY_HOOK_URL` | Deploy hook của nơi chạy máy chủ, ví dụ Render (`https://api.render.com/deploy/srv-...?key=...`) |

Nơi chạy máy chủ cần biến `DATABASE_URL`, và có thể đặt `BIDPROOF_MIGRATE=0` vì CI/CD đã chạy migration.

## Mã nguồn

```
src/
  main.rs        chạy máy chủ, lệnh nap-mau, migrate, xuat-demo
  web.rs         trang, API, tệp tĩnh
  kho.rs         Postgres hoặc dữ liệu mẫu trong bộ nhớ, bộ đệm
  tinh_toan.rs   gom kết quả các quy tắc cho một trang
  mo_hinh.rs     kiểu dữ liệu dùng chung
  quy_tac/       tính hạn, so tên và số tiền, xếp người, dự trù, điểm nghi vấn
  vnpt.rs        SmartReader, SmartBot, eKYC: khung chung và bản mẫu
  xuat_demo.rs   gộp mọi trang thành một tệp
templates/, static/   giao diện và logo, nhúng vào binary lúc biên dịch
migrations/       lược đồ Postgres
du_lieu_mau/      gói thầu giả
du_lieu_cong_khai/ số liệu thật từ báo và trang bán hàng, có nguồn
tests/
```

## Hiệu năng

Template, CSS, JS và dữ liệu công khai được nhúng vào binary. Mỗi lần mở trang chỉ tốn một truy vấn: Postgres gộp sẵn gói thầu, yêu cầu, giấy tờ, nhân sự và trạng thái thành JSON. Kết quả được giữ trong bộ nhớ 30 giây (`BIDPROOF_CACHE_GIAY`), ghi gì thì xóa ngay. Nếu chạy nhiều bản máy chủ cùng lúc, bản khác có thể thấy dữ liệu cũ tối đa bằng thời gian giữ đó. Trang được nén brotli hoặc gzip, tệp tĩnh được trình duyệt giữ một năm, đổi nội dung thì đổi tham số `?v=`.

Đo trên máy phát triển, dữ liệu mẫu, 8 kết nối, xoay vòng 5 trang: 3.700 yêu cầu/giây, trung vị 2 ms. Bản FastAPI trước đây: 200 yêu cầu/giây, trung vị 37 ms. Trang Bảng yêu cầu nặng 14,8 KB, nén brotli còn 3,5 KB.

## Quy ước

- Không đủ dữ liệu thì kết luận là "Chưa kiểm được", không ghi "Đạt".
- Ngày, số tiền và xếp người tính bằng quy tắc trong `src/quy_tac/`, không để mô hình ngôn ngữ đoán.
- Điểm nghi vấn chỉ nêu số liệu và người cần hỏi, không kết luận ai sai. Ngưỡng nằm đầu tệp `src/quy_tac/nghien_cuu.rs`.
- Số liệu thật phải có liên kết nguồn, và phân biệt giá trúng với giá dự thầu.
