---
name: BidProof
description: Giao diện làm hồ sơ dự thầu, rõ dữ liệu và dễ kiểm tra.
colors:
  primary: "#1f4fd1"
  primary-hover: "#1a43b3"
  background: "#ffffff"
  sidebar: "#ffffff"
  text: "#1b2230"
  muted: "#596273"
  border: "#d5d9e0"
  selected: "#ffffff"
  danger: "#c62f2a"
  success: "#1f7a54"
  review: "#94600c"
  unknown: "#4c5566"
typography:
  body:
    fontFamily: Be Vietnam Pro
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.5
  heading:
    fontFamily: Be Vietnam Pro
    fontSize: 24px
    fontWeight: 600
    lineHeight: 1.25
  section:
    fontFamily: Be Vietnam Pro
    fontSize: 16px
    fontWeight: 600
    lineHeight: 1.35
  caption:
    fontFamily: Be Vietnam Pro
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.5
rounded:
  sm: 0px
  md: 0px
  lg: 0px
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
  page: 28px
components:
  page:
    backgroundColor: "{colors.background}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.background}"
    rounded: "{rounded.lg}"
    height: 32px
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.background}"
  secondary-text:
    backgroundColor: "{colors.background}"
    textColor: "{colors.muted}"
    typography: "{typography.caption}"
  selected-row:
    backgroundColor: "{colors.selected}"
    textColor: "{colors.text}"
  sidebar:
    backgroundColor: "{colors.sidebar}"
    textColor: "{colors.text}"
  divider:
    backgroundColor: "{colors.border}"
    height: 1px
  status-missing:
    backgroundColor: "{colors.background}"
    textColor: "{colors.danger}"
  status-passed:
    backgroundColor: "{colors.background}"
    textColor: "{colors.success}"
  status-review:
    backgroundColor: "{colors.background}"
    textColor: "{colors.review}"
  status-unknown:
    backgroundColor: "{colors.background}"
    textColor: "{colors.unknown}"
---

# BidProof — hệ thống thiết kế

## Overview

Giao diện chính là ứng dụng Next.js + shadcn/ui trong `frontend/` (preset `radix-nova`,
icon Lucide). Token nằm ở `frontend/src/app/globals.css`; component ở
`frontend/src/components/ui` sinh bằng shadcn CLI. Giao diện Jinja cũ
(`backend/bidproof/templates`) chỉ để đối chiếu.

Người dùng là nhân viên đấu thầu: cần đọc yêu cầu, thấy phần còn thiếu, tìm người
phụ trách và đối chiếu giấy tờ. Ưu tiên bảng dữ liệu, nhãn rõ, thao tác trực tiếp
và thông tin có nguồn. Trực quan trước, trang trí sau.

## Colors

`primary` xanh mực ký dùng cho điều hướng và thao tác chính; `destructive` đỏ dấu
cho thiếu, sai hoặc điểm cần chú ý. `success` cho Đạt, `warning` cho Cần người
xem, `outline` cho Chưa kiểm được. Không viết mã màu trong component; dùng token.
Trạng thái luôn có chữ và biểu tượng (`StatusBadge`), màu không phải tín hiệu duy nhất.

## Typography

IBM Plex Sans (subset vietnamese) qua `next/font`, fallback Segoe UI, Arial. Số
tiền, ngày, bộ đếm dùng class `so` (`tabular-nums`). Tiêu đề trang 24px semibold,
tiêu đề khối 16px, chữ chính 14px, chú thích 12–13px.

## Layout

Shadcn `Sidebar` (thu gọn thành icon, Sheet trên mobile), header dính cao 56px
gồm breadcrumb, hạn đóng thầu, công tắc văn bản sửa đổi. Nội dung tối đa 80rem,
lề 16/24/32px. Dữ liệu đặt trong `Card`; bảng dùng `Table` trong `Card py-0`,
bảng chỉ kẻ ngang, đầu cột chữ xám. Trên mobile ẩn cột phụ và đưa thông tin phụ xuống dòng
dưới ô chính, không để bảng cuộn ngang.

## Elevation & Depth

Card dùng viền mảnh mặc định của shadcn, không thêm bóng hay gradient. Header
dùng nền trắng mờ khi cuộn.

## Shapes

Bo góc nhẹ theo ảnh mẫu người dùng gửi (24/12/2026). Độ bo nằm ở hai biến trong `globals.css`:
`--radius` cho khung, nút, ô nhập và `--radius-tron` cho hình tròn. Đặt cả hai về `0px` là góc vuông toàn bộ.

## Motion & Micro-interaction

Chỉ dùng chuyển động có sẵn trong component shadcn (Sheet, Dialog, Tooltip,
Accordion). Không thêm hiệu ứng xuất hiện khi cuộn.

## Voice & Content Strategy

Viết tiếng Việt ngắn, cụ thể, dùng thuật ngữ đang có trong ứng dụng. Thiếu dữ liệu
phải ghi “Chưa kiểm được”; không đổi thành “Đạt”. Phân biệt dữ liệu mẫu và số liệu
thật có nguồn. Không tự thêm lời chứng thực, kết quả kinh doanh hay khả năng API.

## Components

- Trạng thái: `StatusBadge` (Badge + icon). Badge có thêm biến thể `success`, `warning`.
- Lọc: mọi danh sách lựa chọn dùng dropdown `FilterSelect` có số đếm, chưa chọn thì hiện tên bộ lọc, đã chọn thì chỉ hiện giá trị; `InputGroup` để tìm.
- Ít chữ nhất có thể: không câu mô tả dưới tiêu đề, lưu ý cần thiết nằm trong nút “i” (`InfoTip`).
- Bảng dài: gom theo nhóm bằng `GroupTables` + `gomNhom`, mỗi nhóm một khung bảng riêng, đóng mở được.
- Gói thầu và tin thầu luôn chia theo lĩnh vực (`TEN_LINH_VUC` trong `lib/tin-thau.ts`). Đổi gói ở `GoiSwitcher`.
- Chi tiết một dòng: `Sheet` bên phải. Tóm tắt cho giám đốc: `Dialog`.
- Biểu đồ thanh: `BarList` dựa trên `Progress`.
- Rỗng: `Empty` với nút xóa bộ lọc. Phản hồi thao tác: `sonner`.
- Form: `FieldGroup` + `Field` + `FieldLabel`.

## Do's and Don'ts

- Giữ nghiệp vụ, nguồn dữ liệu và trạng thái “Chưa kiểm được” khi sửa UI.
- Số liệu tính ở backend Rust; web chỉ định dạng và hiển thị.
- Dùng component shadcn có sẵn trước khi viết markup riêng.
- Kiểm tra desktop, mobile (390px), bàn phím, dữ liệu dài, trạng thái rỗng và lỗi.
- Không coi kết quả lint hay ảnh chụp là bằng chứng đủ cho toàn bộ luồng sử dụng.

## Thế giới hình ảnh (23/12/2026, làm lại toàn bộ)

Mực ký trên giấy lạnh. Một màu chủ là xanh mực, đỏ dấu chỉ xuất hiện ở chỗ sai hoặc thiếu.
Tham chiếu mức hoàn thiện: bản Nexora Flow của nhóm (VAIC).

- Chữ: Inter cho toàn bộ giao diện (24/12/2026, theo ảnh mẫu). Tên chính trong bảng đậm vừa và đen, thông tin còn lại xám đậm.
- Khung ứng dụng: sidebar xám nhạt, nội dung là khung trắng trên nền xám rất nhạt. Mục đang mở nền trắng có viền
  và vạch xanh ở mép trái; từng nhóm mục đóng mở được.
- Thẻ: viền mảnh, gần như không bóng; số lớn màu chữ thường, sắc thái nằm ở biểu tượng trong vòng tròn xám.
- Chỉ chế độ sáng (23/12/2026, theo yêu cầu người dùng). Quy ước từng trang ở `frontend/RULES.md`.
- Landing: tiêu đề lớn bên trái; bên phải là khung rà thư bảo lãnh dùng được, bật văn bản sửa đổi là hạn tính lại
  (cả hai kết quả do backend tính sẵn). Không lưới thẻ biểu tượng, không gradient chữ, không nhãn nhỏ trên tiêu đề.
