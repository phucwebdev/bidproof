# Kiểm tra trước khi push

Ngày rà soát: 29/12/2026.

## Đã sẵn sàng

- Tải hồ sơ mời thầu PDF/DOCX, đọc từng trang và đánh dấu bản quét.
- Lập bảng yêu cầu nháp bằng Gemini, kiểm câu gốc theo trang và duyệt từng dòng.
- Nhập/sửa/xóa nhân sự và nhập CSV.
- Ghi văn bản sửa đổi và giữ bản gốc trong nhật ký.
- Agent rà thông báo, lưu đề xuất chờ nhận, không tự giao việc hoặc duyệt hồ sơ.
- Toggle VI/EN ở đăng nhập, landing, thanh trên và thanh bên. VI là mặc định.
- Ảnh và video demo agent nằm trong `artifacts/`.

## Còn cần tài khoản hoặc dữ liệu bên ngoài

- Nối VNPT SmartReader/SmartBot thật.
- Đặt `GEMINI_API_KEY` trên Render (agent đã đo trên 20 thông báo tự soạn, xem `docs/agent-demo.md`), và chạy đánh giá trên 10 hồ sơ thật đã gán nhãn.
- Nạp dữ liệu mẫu lên database của trang thật và chuyển Render sang gói luôn chạy.

## Còn thiếu trước khi nhận hồ sơ khách

- Tách dữ liệu theo công ty.
- OCR bản quét thật qua SmartReader.
- Playwright E2E trong CI.
- Nhắc hạn, sao lưu/khôi phục và xuất ZIP hồ sơ.
- Dịch toàn bộ nội dung chi tiết của từng bảng và lý do backend sang English. Toggle và các màn ưu tiên đã có khung locale, nhưng dữ liệu nghiệp vụ vẫn giữ tiếng Việt để không đổi khóa và kết luận.

## Lệnh kiểm tra

```bash
cd backend
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked

cd ../frontend
pnpm exec tsc --noEmit
pnpm lint
pnpm build
```
