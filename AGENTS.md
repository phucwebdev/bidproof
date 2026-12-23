# Làm việc với BidProof

Đọc `README.md` trước khi thay đổi nghiệp vụ. Khi làm giao diện, đọc `DESIGN.md`
và `docs/bo-cong-cu-thiet-ke.md`. Quy ước của dự án và yêu cầu của người dùng có
ưu tiên cao hơn phong cách mặc định trong skill bên ngoài.

## Dùng bộ skill thiết kế

- UI/UX Pro Max (`ui-ux-pro-max`): tìm hướng dẫn đúng vấn đề UI/UX trước khi sửa.
- Taste (`design-taste-frontend`): định hướng thị giác và đối chiếu trong browser
  khi người dùng yêu cầu thiết kế hoặc thay đổi phong cách.
- Impeccable (`impeccable`): audit, critique, polish hoặc harden một bề mặt cụ thể.
- Hallmark (`hallmark`): chọn theme cho bề mặt mới hoặc kiểm tra chất lượng;
  giao diện BidProof hiện có phải giữ chuẩn `DESIGN.md`.
- Bộ Emil Kowalski: chọn skill phù hợp cho interaction, mobile và animation.
- GSAP: chỉ nạp skill liên quan khi thực sự triển khai chuyển động bằng GSAP.
- Scroll World: dành cho landing page kể chuyện bằng cảnh cuộn; cần kiểm tra
  backend tạo media và chi phí trước khi chạy quy trình tạo cảnh.
- React Bits / Canvas UI: chọn component phù hợp stack, đọc nguồn và dependency
  của component. Không chuyển dự án Jinja sang React chỉ để dùng thư viện.
- Awesome DESIGN.md là tài liệu tham khảo; Google DESIGN.md cung cấp định dạng
  và linter. OpenDesign là ứng dụng riêng phục vụ prototype/slide.

Chọn một skill chính cho mỗi công việc, nạp các skill bổ trợ khi cần. Không yêu
cầu mọi bộ cùng điều khiển một giao diện. Các skill được cài ở cấp người dùng,
không nằm trong Git của dự án; xem hướng dẫn cài lại trong tài liệu bộ công cụ.

Khi kiểm tra, phân biệt kết quả đọc mã/lint với kết quả đã thử trong trình duyệt.
Không tự tuyên bố một luồng hoạt động chỉ từ kết quả lint. Không thay đổi các quy
tắc tính ngày, tiền, nhân sự trong một tác vụ chỉ sửa thiết kế.
