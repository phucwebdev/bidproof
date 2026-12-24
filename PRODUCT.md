# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
- Nhân viên phòng đấu thầu ở công ty số hóa tài liệu: mỗi ngày rà hồ sơ mời thầu hàng trăm trang, gom giấy tờ, xin chữ ký, theo dõi hạn.
- Giám đốc: cần biết trong vài giây hồ sơ đã sẵn sàng để ký chưa, chỗ nào sai.
- Ban giám khảo VNPT AI Hackathon 2026 (Track 1, đề 6): xem nhanh vài phút, phải thấy giá trị ngay. Người dùng xác nhận hai nhóm (người làm hồ sơ và giám khảo) quan trọng như nhau.

## Product Purpose
Cho biết gói thầu cần giấy tờ gì, công ty còn thiếu gì, phải xin ai và chỗ nào sai trước khi nộp. Thành công là không hồ sơ nào bị loại vì một lỗi nhỏ: sai tên bên thụ hưởng, lệch số tiền bảo lãnh, quên tính lại hạn sau văn bản sửa đổi, xếp trùng nhân sự.

## Positioning
Kiểm bằng quy tắc, không đoán: ngày, tiền, nhân sự tính bằng mã Python; thiếu dữ liệu thì ghi "Chưa kiểm được"; số liệu thị trường là số thật có nguồn; điểm nghi vấn chỉ nêu số liệu và người cần hỏi.

## Operating Context
Văn phòng, màn hình máy tính bàn, giờ hành chính; đôi khi xem trên điện thoại. Tài liệu đi kèm: hồ sơ mời thầu, thư bảo lãnh ngân hàng, văn bản sửa đổi, chứng chỉ nhân sự, báo giá đối tác. Quen phần mềm doanh nghiệp Việt (MISA AMIS/SME là tham chiếu người dùng đưa ra).

## Capabilities and Constraints
- Có: bảng yêu cầu, việc của tôi, lịch hạn, xếp nhân sự, rà soát bảo lãnh, đối thủ, gói tương tự, đối tác và dự trù, bên mời thầu, điểm cần xác minh, kho giấy tờ, tóm tắt cho giám đốc, công tắc văn bản sửa đổi.
- Chưa có: tải tệp lên, tách yêu cầu tự động, lưu dữ liệu; SmartReader/SmartBot/eKYC mới là bản mẫu.
- Stack: Next.js App Router + shadcn/ui (người dùng yêu cầu 100% component shadcn) gọi FastAPI `/api/du-lieu`.
- Không đổi quy tắc tính ngày, tiền, nhân sự trong việc thiết kế.

## Brand Commitments
- Tên BidProof, logo khối xanh mực + dấu đỏ có dấu tích. Người dùng cho phép làm lại toàn bộ phần nhìn.
- Tiếng Việt, câu ngắn, rõ, không quảng cáo.
- Người dùng chê: trông như mẫu AI, nhạt thiếu cá tính, rối chưa chuyên nghiệp, "công nghiệp hóa".

## Evidence on Hand
- Gói thầu mẫu MAU-2027-014 (dữ liệu mẫu), số liệu thị trường thật có nguồn trong `du_lieu_cong_khai/`.
- Không có khách hàng, lời chứng thực, giá bán, số đo hiệu quả: không được bịa.

## Product Principles
1. Thiếu căn cứ thì nói "Chưa kiểm được", không bao giờ "Đạt".
2. Mỗi kết luận truy được về quy tắc hoặc nguồn.
3. Chỉ ra việc tiếp theo và người cần hỏi, không đổ lỗi.
4. Đỏ chỉ dành cho chỗ thiếu hoặc sai.
