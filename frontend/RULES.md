# Quy ước trang BidProof (frontend)

Mọi trang trong `src/app/(app)` theo đúng khung này. Trang nào lệch là lỗi, không phải phong cách.

## 1. Khung một trang

```
<PageHeader title description actions />   ← luôn có, luôn đầu tiên
<Stat × 3–4 />                             ← tùy chọn, tối đa một hàng
<nội dung chính />                         ← một khối chính: bảng, danh sách hoặc biểu mẫu
<khối phụ />                               ← tối đa hai, xếp dưới hoặc cột phải ở xl
```

- `PageHeader`: tiêu đề = tên trong thanh bên (`config/nav.ts`), không thêm chữ. Mô tả một câu, tối đa hai dòng ở 1440px, nói trang giúp làm gì; không nhắc “dữ liệu mẫu”, “bản demo”, “thử”.
- Nút hành động của trang (Xuất CSV, Thêm, Tóm tắt) nằm ở `actions` của `PageHeader` hoặc thanh lọc, không rải trong thân trang.
- Khoảng cách dọc giữa các khối: `gap-6` (do layout lo). Không tự thêm `mt-*` giữa các khối.

## 2. Số liệu (Stat)

- Tối đa 4 ô, cùng một hàng (`grid-cols-2 lg:grid-cols-4`, 3 ô thì `sm:grid-cols-3`).
- Mỗi ô: nhãn ngắn (≤ 4 từ), số, gợi ý một dòng. Có biểu tượng thì dùng `tone` theo ý nghĩa: `destructive` chỉ khi có lỗi/thiếu thật.
- Không lặp lại số đã có trong tiêu đề hoặc bảng ngay dưới.

## 3. Thẻ (Card)

- Mỗi thẻ có `CardTitle` (danh từ, viết hoa chữ đầu) và tối đa một `CardDescription` một câu.
- Không lồng thẻ trong thẻ. Danh sách bên trong thẻ dùng `divide-y`, không dùng thẻ con.
- Liên kết sang trang khác đặt ở `CardAction` dạng `Button variant="ghost" size="sm"` + mũi tên.

## 4. Bảng

- Dùng `Table` của shadcn trong `Card className="py-0"`. Đầu bảng `TableHeader className="bg-muted/50"`.
- Cột đầu `pl-4`, cột cuối `pr-4`. Số căn phải và có `.so` (tabular).
- Màn hẹp: ẩn cột phụ bằng `hidden md:table-cell` / `lg:` / `xl:` và gộp thông tin vào dòng phụ dưới cột chính. Bảng không bao giờ làm tràn ngang trang.
- Danh sách lựa chọn luôn là dropdown `FilterSelect` (có số đếm), không dùng hàng nút hay tab để lọc.
- Bảng có thể dài trên 10 dòng thì gom nhóm bằng `GroupRow`, cho đóng mở từng nhóm.
- Có lọc thì có `NoResults` khi rỗng và dòng “Hiển thị x/y …” dưới bảng.

## 5. Trạng thái và màu

- Kết luận luôn dùng `StatusBadge` (chữ + biểu tượng). Không tự tô màu chữ cho kết luận.
- Đỏ (`destructive`) chỉ cho thiếu/sai/quá hạn. Cam (`warning`) cho cần người xem. Xanh lá (`success`) cho đạt. Chưa đủ căn cứ: “Chưa kiểm được”, không bao giờ “Đạt”.
- Nền trắng, không bo góc, không đổ bóng trang trí, không chuyển màu.
- Màu chỉ lấy từ token trong `globals.css`. Không mã hex, không `bg-blue-500` kiểu Tailwind thô.

## 6. Chữ

- Tiêu đề trang 28px (`PageHeader`), tiêu đề thẻ 16px, nội dung 14px, chú thích 12–13px.
- Câu ngắn, tiếng Việt thường ngày. Nút ghi động từ: “Xuất CSV”, “Thêm giấy tờ”, “Mở rà soát”.
- Không viết “Bản demo”, “dữ liệu mẫu”, “thử ngay”, “AI”, dấu chấm than, emoji.

## 7. Responsive

- Kiểm ở 320, 390, 768, 1024, 1280, 1440. Không tràn ngang ở bất kỳ khổ nào.
- Vùng bấm tối thiểu 24×24px (nút chữ trong bảng dùng `py` âm để nới vùng bấm).
- Tab nhiều mục: bọc trong vùng cuộn ngang ở màn hẹp, không bẻ dòng.

## 8. Dữ liệu và nghiệp vụ

- Trang là Server Component, lấy dữ liệu qua `duLieu()`; phần tương tác tách sang `src/features/<trang>/`.
- Không tính ngày, tiền, xếp nhân sự ở frontend. Backend Rust (`backend/`) là nơi duy nhất tính.
- Số liệu thật có nguồn thì hiện `SourceLink`.
