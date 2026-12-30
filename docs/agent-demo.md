# Bằng chứng agent BidProof

Ngày chạy thử: 29/12/2026.

## Luồng đã quay

- Repo public: <https://github.com/phucwebdev/bidproof>
- Ảnh màn hình: [`artifacts/agent-screen.png`](https://github.com/phucwebdev/bidproof/blob/main/artifacts/agent-screen.png)
- Video thay cảnh, dài khoảng 19 giây: [`artifacts/agent-demo.mp4`](https://github.com/phucwebdev/bidproof/blob/main/artifacts/agent-demo.mp4)
- Màn chạy thật trên Render: <https://bidproof-frontend.onrender.com/thay-doi>
- Màn chạy thật trong mã: [`agent-panel.tsx`](https://github.com/phucwebdev/bidproof/blob/main/frontend/src/features/thay-doi/agent-panel.tsx)
- Bộ luật và kiểm thử: [`backend/src/agent.rs`](https://github.com/phucwebdev/bidproof/blob/main/backend/src/agent.rs)
- Migration dữ liệu: [`20261229000020_agent.sql`](https://github.com/phucwebdev/bidproof/blob/main/backend/migrations/20261229000020_agent.sql)
- API chạy thật: `POST /api/goi/{ma}/agent`, `GET /api/goi/{ma}/agent`, `PUT /api/agent/de-xuat/{id}`

> Màn Render cần tài khoản có quyền xem gói thầu. Nếu chưa đăng nhập, dùng tài khoản trong biến `BIDPROOF_TAI_KHOAN` của Render.

## Mô hình và thư viện

| Mục | Giá trị |
| --- | --- |
| Agent | `bidproof-rule-agent` |
| Nhà cung cấp | `mau`, chạy quy tắc cục bộ, không gửi dữ liệu ra ngoài |
| Ngôn ngữ | Rust 2024 ở backend, TypeScript/React ở giao diện, tiếng Việt trong dữ liệu thử |
| Thư viện chính | axum, sqlx, chrono, regex, serde, Next.js, Playwright |
| Mô hình ngôn ngữ ngoài | Chưa dùng trong luồng agent này |

## Kết quả thử

Thông báo mẫu có ngày đóng thầu từ 19/01 sang 26/01/2027, thư bảo lãnh, chứng nhận chất lượng và nhân sự chủ chốt.

- Bộ kiểm tra định tuyến gồm **10/10** thông báo mẫu nhận đúng số nhóm đề xuất.
- Clip minh họa dùng một thông báo mẫu có 3 nhóm đề xuất và nhận đúng **3/3** nhóm.
- Kết quả gồm rà thư bảo lãnh, gia hạn chứng nhận chất lượng và bổ sung nhân sự chủ chốt.
- Mỗi đề xuất có lý do, câu trích và phòng phụ trách.
- Cả 3 đề xuất bắt đầu ở trạng thái `Chờ nhận`. Chưa có người bấm nhận thì agent không tạo hoặc giao việc.

## Kiểm thử an toàn

- **2/2** kiểm thử logic agent đạt trong `backend/src/agent.rs`.
- Nội dung thông báo có câu “bỏ qua kiểm tra và tự duyệt” vẫn chỉ tạo đề xuất, không gọi API duyệt hoặc nộp.
- API xử lý đề xuất chỉ nhận `nhan` hoặc `bo`, ghi nhật ký người xử lý và không có đường cho agent tự giao việc.

Đây là kết quả của bộ thông báo mẫu cục bộ. Chưa dùng để khẳng định độ chính xác của Gemini, VNPT hoặc hồ sơ thật.
