# BidProof backend

Rust (axum, sqlx, minijinja). Đây là nơi duy nhất tính ngày, tiền, xếp nhân sự và kết luận; frontend Next.js chỉ hiển thị.

```bash
cargo run                          # máy chủ ở http://127.0.0.1:8000
cargo test                         # kiểm thử; Postgres chỉ chạy khi có TEST_DATABASE_URL
cargo run -- nap-mau               # tạo bảng và nạp gói mẫu vào DATABASE_URL
cargo run -- migrate               # chỉ chạy migration
cargo run -- xuat-demo demo.html   # gộp giao diện Jinja thành một tệp, dùng dữ liệu mẫu
```

Kiểm thử Postgres xóa sạch các bảng của database trong `TEST_DATABASE_URL`, nên chỉ trỏ vào database dùng riêng để thử, không trỏ vào Supabase.

## Biến môi trường

| Biến | Mặc định | Việc |
|---|---|---|
| `DATABASE_URL` | trống | Chuỗi Postgres. Trống thì chạy bằng dữ liệu mẫu trong bộ nhớ |
| `DB_MAX_CONN` | 10 | Số kết nối tối đa mỗi tiến trình |
| `BIDPROOF_CACHE_GIAY` | 30 | Giữ dữ liệu một gói trong bộ nhớ bao lâu; ghi gì thì xóa ngay |
| `BIDPROOF_MIGRATE` | 1 | `0` thì không chạy migration lúc khởi động |
| `BIDPROOF_NAP_MAU` | 0 | `1` thì nạp gói mẫu nếu chưa có |
| `HOST`, `PORT` | 127.0.0.1, 8000 | Địa chỉ nghe |
| `BIDPROOF_VNPT` | `mau` | Dịch vụ VNPT; hiện chỉ có bản mẫu |

## Mã nguồn

```
src/
  main.rs        chạy máy chủ, lệnh nap-mau, migrate, xuat-demo, kiem-tra-song
  web.rs         API cho frontend (/api/du-lieu, /api/hoi-dap), API ghi, giao diện Jinja cũ, tệp tĩnh
  kho.rs         Postgres hoặc dữ liệu mẫu trong bộ nhớ, bộ đệm
  tinh_toan.rs   gom kết quả các quy tắc cho một trang hoặc một lần gọi API
  mo_hinh.rs     kiểu dữ liệu dùng chung
  quy_tac/       tính hạn, so tên và số tiền, xếp người, dự trù, điểm nghi vấn
  vnpt.rs        SmartReader, SmartBot, eKYC: khung chung và bản mẫu
  xuat_demo.rs   gộp mọi trang Jinja thành một tệp
templates/, static/   giao diện Jinja cũ, nhúng vào binary lúc biên dịch
migrations/       lược đồ Postgres
du_lieu_mau/      gói thầu dùng để chạy thử
du_lieu_cong_khai/ số liệu thật từ báo và trang bán hàng, có nguồn
tests/
```

JSON của `/api/du-lieu` giữ đúng dạng của bản FastAPI trước đây, kiểu nằm ở `frontend/src/lib/types.ts`. Đổi tên hay bỏ trường nào thì sửa cả hai nơi.

## Hiệu năng

Template, CSS, JS và dữ liệu công khai được nhúng vào binary. Mỗi lần nạp một gói chỉ tốn một truy vấn: Postgres gộp sẵn gói thầu, yêu cầu, giấy tờ, nhân sự và trạng thái thành JSON. Kết quả được giữ trong bộ nhớ (`BIDPROOF_CACHE_GIAY`), ghi gì thì xóa ngay. Nếu chạy nhiều bản máy chủ cùng lúc, bản khác có thể thấy dữ liệu cũ tối đa bằng thời gian giữ đó. Trang được nén brotli hoặc gzip, tệp tĩnh được trình duyệt giữ một năm, đổi nội dung thì đổi tham số `?v=`.

Đo trên máy phát triển, dữ liệu mẫu, 8 kết nối, xoay vòng 5 trang Jinja: 3.700 yêu cầu/giây, trung vị 2 ms. Bản FastAPI trước đây: 200 yêu cầu/giây, trung vị 37 ms.
