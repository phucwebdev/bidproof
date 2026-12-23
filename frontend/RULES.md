# Quy ước trang BidProof (frontend)

Mọi trang trong `src/app/(app)` theo đúng khung này. Trang nào lệch là lỗi, không phải phong cách.

## 1. Khung một trang

```
<PageHeader title info? actions />   ← luôn có, luôn đầu tiên
<Stat × 3–4 />                             ← tùy chọn, tối đa một hàng
<nội dung chính />                         ← một khối chính: bảng, danh sách hoặc biểu mẫu
<khối phụ />                               ← tối đa hai, xếp dưới hoặc cột phải ở xl
```

- `PageHeader`: tiêu đề = tên trong thanh bên (`config/nav.ts`), 1–3 từ. Không có câu mô tả. Lưu ý thật cần (nguồn, cách tính, giới hạn của số liệu) để trong `info`, hiện khi bấm nút “i”.
- Nút hành động của trang (Xuất CSV, Thêm, Tóm tắt) nằm ở `actions` của `PageHeader` hoặc thanh lọc, không rải trong thân trang.
- Khoảng cách dọc giữa các khối: `gap-6` (do layout lo). Không tự thêm `mt-*` giữa các khối.

## 2. Số liệu (Stat)

- Tối đa 4 thẻ, bọc trong `<StatGrid cot={3|4}>`: biểu tượng trong vòng tròn xám, nhãn nhỏ, số đậm.
- Mỗi ô chỉ có nhãn (≤ 3 từ) và số, không có dòng gợi ý. Nhãn không tự nói đủ nghĩa thì dùng `info`. `tone` theo ý nghĩa: `destructive` chỉ khi có lỗi/thiếu thật.
- Không lặp lại số đã có trong tiêu đề hoặc bảng ngay dưới.

## 3. Thẻ (Card)

- Mỗi thẻ có `CardTitle` ngắn, không dùng `CardDescription`. Lưu ý để trong `InfoTip` cạnh tiêu đề.
- Cặp nhãn và giá trị (thông tin gói, chi tiết yêu cầu) trình bày thành bảng hai cột: cột nhãn nền nhạt, có đường kẻ giữa.
- Không lồng thẻ trong thẻ. Danh sách bên trong thẻ dùng `divide-y`, không dùng thẻ con.
- Liên kết sang trang khác đặt ở `CardAction` dạng `Button variant="ghost" size="sm"` + mũi tên.

## 4. Bảng

- Dùng `Table` của shadcn. `TableHeader` có sẵn chữ xám; bảng chỉ kẻ ngang. Không tự thêm nền, kẻ dọc hay lề cột (`pl-*`, `pr-*`).
- Bọc thanh công cụ và các bảng bằng `className={KHUNG_BANG}` (`filter-bar.tsx`). `FilterBar` nằm giữa hai đường kẻ: `trai` là nút xuất và cách gom, bên phải là ô tìm và bộ lọc.
- Mỗi loại thông tin một cột riêng, mỗi dòng một hàng chữ ở màn rộng. Chỉ dồn dòng phụ ở màn hẹp.
- Số căn phải và có `.so` (tabular).
- Màn hẹp: ẩn cột phụ bằng `hidden md:table-cell` / `lg:` / `xl:` và gộp thông tin vào dòng phụ dưới cột chính. Bảng không bao giờ làm tràn ngang trang.
- Danh sách lựa chọn luôn là dropdown `FilterSelect` (có số đếm), không dùng hàng nút hay tab để lọc.
- Bảng có thể dài trên 10 dòng thì gom nhóm bằng `GroupTables`: mỗi nhóm một khung bảng riêng, đóng mở được, có số đếm. Chia cột cố định nên phải đặt `w-*` cho mọi cột trừ cột giãn.
- Người phụ trách dùng `Person` (chữ đầu tên và họ tên).
- Có lọc thì có `NoResults` khi rỗng và `SoDong` dưới bảng (chỉ hiện khi đang lọc).
- Trong thân bảng chỉ cột tên chính đậm vừa. Nút Thêm nằm ở `PageHeader`.
- `FilterSelect` chưa chọn thì hiện tên bộ lọc, đã chọn thì chỉ hiện giá trị. Dòng phụ dưới ô chỉ giữ khi người dùng cần để làm việc, tối đa một dòng.

## 5. Trạng thái và màu

- Kết luận luôn dùng `StatusBadge` (chữ + biểu tượng). Không tự tô màu chữ cho kết luận.
- Đỏ (`destructive`) chỉ cho thiếu/sai/quá hạn. Cam (`warning`) cho cần người xem. Xanh lá (`success`) cho đạt. Chưa đủ căn cứ: “Chưa kiểm được”, không bao giờ “Đạt”.
- Khung trắng trên nền xám rất nhạt, thanh bên xám nhạt, mục đang mở nền trắng có viền. Bo góc nhẹ theo `--radius` và `--radius-tron` trong `globals.css`, không ghi số bo góc riêng. Không đổ bóng trang trí, không chuyển màu.
- Màu chỉ lấy từ token trong `globals.css`. Không mã hex, không `bg-blue-500` kiểu Tailwind thô.

## 6. Chữ

- Phông Inter. Tiêu đề trang 26px (`PageHeader`), tiêu đề thẻ 15px, nội dung và bảng 14px, đầu cột 13px, chú thích 12px.
- **Ít chữ nhất có thể.** Số, biểu tượng, nhãn trạng thái nói được thì không viết câu. Không lặp thông tin đã có ở tiêu đề, đầu cột hoặc đầu nhóm.
- Nút chính một, hai từ: “Thêm”, “Tóm tắt”. Nút phụ chỉ có biểu tượng, luôn kèm `aria-label`.
- Không cắt: chữ trên `StatusBadge`, liên kết nguồn, loại giá trúng/dự thầu. Lưu ý “chỉ để tham khảo” chuyển vào `InfoTip`, không xóa.
- Không viết “Bản demo”, “dữ liệu mẫu”, “thử ngay”, “AI”, dấu chấm than, emoji.

## 7. Responsive

- Kiểm ở 320, 390, 768, 1024, 1280, 1440. Không tràn ngang ở bất kỳ khổ nào.
- Vùng bấm tối thiểu 24×24px (nút chữ trong bảng dùng `py` âm để nới vùng bấm).
- Tab nhiều mục: bọc trong vùng cuộn ngang ở màn hẹp, không bẻ dòng.

## 8. Dữ liệu và nghiệp vụ

- Trang là Server Component, lấy dữ liệu qua `duLieu()`; phần tương tác tách sang `src/features/<trang>/`.
- Không tính ngày, tiền, xếp nhân sự ở frontend. Backend Rust (`backend/`) là nơi duy nhất tính.
- Số liệu thật có nguồn thì hiện `SourceLink`.
