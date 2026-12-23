# Việc cần làm

Lịch theo kế hoạch cuối. Cột phụ trách ghi theo mảng, đội thay bằng tên người.

## Trước khi viết thêm mã

- [ ] Hỏi Ban tổ chức: đội Track 1 có được viết mã trước 30/12 không, có được dùng mã viết sẵn không
- [ ] Hỏi SmartReader có những mẫu giấy tờ nào, có cho tự đặt trường không, hạn mức bao nhiêu trang
- [ ] Hỏi SmartBot có trả nguồn trích dẫn không, eKYC có dùng riêng phần đọc giấy tờ được không
- [x] Đối chiếu cách đếm ngày bảo lãnh: ngày đóng thầu là ngày thứ 1 (khoản 32 Điều 4 Luật Đấu thầu 22/2023/QH15)
- [ ] Hỏi người làm thầu: chứng chỉ phải còn hạn vào ngày nào, một người có được kê cho hai vai trò không

## Bản thử (MVP)

| Ngày | Việc | Chỗ sửa | Phụ trách |
|---|---|---|---|
| 30/12 | Nối SmartReader, SmartBot | `backend/src/vnpt.rs` | AI |
| 30/12 | Tải hồ sơ mời thầu lên, tách yêu cầu kèm số trang | `backend/src/web.rs`, mô-đun mới | AI, Backend |
| 30/12 | Đọc văn bản sửa đổi thành `SuaDoi` | mô-đun mới | AI |
| 31/12 | ~~Lưu dữ liệu vào SQLite thay cho tệp JSON mẫu~~ Đã làm: Postgres trên Supabase | `backend/src/kho.rs` | Backend |
| 31/12 | Tải và sửa giấy tờ trong kho | trang Kho giấy tờ | Backend, Giao diện |
| 31/12 | Nối eKYC, có ô nhập tay số định danh | `backend/src/vnpt.rs`, trang Xếp nhân sự | AI |
| 01/01 | Hạn và trạng thái cho từng việc | trang Việc của tôi | Backend, Giao diện |
| 01/01 | Trang tóm tắt cho giám đốc | trang Rà soát | Giao diện |
| 02/01 | Người ngoài dùng thử, sửa lỗi, tài liệu Việt và Anh | | Cả đội |

Phải giữ: bảng yêu cầu có văn bản sửa đổi, đối chiếu giấy tờ, xếp nhân sự, rà bảo lãnh.
Nếu trễ thì bỏ theo thứ tự: tính liên danh và cảnh báo yêu cầu bất thường, SmartVoice, eKYC, trang cho giám đốc.

## Quy tắc còn thiếu

Các tình huống này đã nằm trong `backend/tests/du_lieu/tinh_huong.json`, đánh dấu ở trường `chua_lam`. Làm xong quy tắc nào thì xóa dấu ở tình huống đó.

- [ ] Bảo lãnh: số tiền bằng chữ, ngày ký thư, cam kết theo mẫu 04A/04B, ủy quyền của người ký, mức gấp 3 lần cho nhà thầu từng vi phạm
- [ ] Nhân sự: đang bận gói khác, bằng giả, không có bằng gốc

## Phần tìm hiểu gói thầu

- [ ] Nhập báo giá và gói tương tự ngay trên giao diện, thay cho tệp JSON
- [ ] Lưu dự trù đã sửa để trang Cần xác minh và trang tóm tắt dùng theo
- [ ] Hỏi người làm thầu xem các ngưỡng cảnh báo có hợp lý không
- [ ] Mở lại từng nguồn trong `du_lieu_cong_khai/` trước khi đưa vào bài thi

## Máy chủ và triển khai

- [x] Tạo dự án Supabase cho BidProof, chạy migration và nạp gói mẫu
- [ ] Đặt secret `SUPABASE_DATABASE_URL` trong environment `staging` và `production` của GitHub
- [ ] Chọn cụm Kubernetes (đặt secret `KUBE_CONFIG`) hoặc Render (đặt `DEPLOY_HOOK_URL`); cụm nên ở châu Âu, gần Supabase eu-west-1
- [ ] Đổi `bidproof.example.com` trong `deploy/k8s/overlays/production/ingress.yaml` thành tên miền thật
- [x] Frontend lưu trạng thái việc qua `PUT /api/goi/{ma}/trang-thai` thay cho phiên trình duyệt
- [x] Đăng nhập và phân quyền theo vai trò, quyền nằm trong bảng `vai_tro_quyen`
- [ ] Hỏi người làm thầu xem sáu vai trò và ai được làm bước nào có đúng không
- [ ] Đặt `BIDPROOF_TAI_KHOAN` trên Render trước khi gộp phần đăng nhập, không thì không ai vào được
- [x] Người dùng tự đổi mật khẩu
- [ ] Nhập số nhân sự chủ chốt cần có cho gói mới
- [ ] Ghi yêu cầu làm rõ của bên mời thầu sau khi nộp, kèm hạn trả lời
- [ ] Trang nhập báo giá, gói tương tự và nhân sự thay cho dữ liệu mẫu trong cột `goi_thau.nghien_cuu`
