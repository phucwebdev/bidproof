# BidProof

Công cụ cho nhân viên phòng đấu thầu ở công ty số hóa tài liệu: biết gói thầu cần giấy tờ gì, công ty còn thiếu gì, phải xin ai và chỗ nào sai trước khi nộp. Bài dự thi VNPT AI Hackathon 2026 của đội AI Match, Track 1, đề 6.

## Hiện có gì

Đây là khung ban đầu, chạy trên một gói thầu giả.

| Phần | Tình trạng |
|---|---|
| Rà thư bảo lãnh: tên, số tiền, ngày hiệu lực, hạn | Chạy được, có kiểm thử |
| Xếp nhân sự, mỗi người một vai trò | Chạy được, có kiểm thử |
| Tính lại khi có văn bản sửa đổi | Chạy được với sửa đổi mẫu |
| Tìm hiểu gói thầu: thị trường, bên mời thầu, dự trù, báo giá, điểm cần xác minh | Chạy được, có kiểm thử. Thị trường, đơn giá tham khảo và giá máy quét là số thật kèm nguồn, còn lại là số mẫu |
| Giao diện | Lọc, xem chi tiết, đổi trạng thái việc, thêm giấy tờ. Thay đổi chỉ giữ trong phiên trình duyệt |
| Tải tệp lên, tách yêu cầu, lưu dữ liệu | Chưa làm |
| SmartReader, SmartBot, eKYC | Mới có bản mẫu, chưa gọi API thật |

Việc tiếp theo nằm ở [docs/viec-can-lam.md](docs/viec-can-lam.md).

## Chạy

Cần Python 3.11+, Node 20+ và pnpm.

```bash
# Backend: FastAPI ở cổng 8000
cd backend
python3 -m venv .venv && source .venv/bin/activate
pip install -r requirements-dev.txt
uvicorn bidproof.main:app --port 8000

# Frontend: Next.js ở cổng 3000
cd frontend
pnpm install && pnpm dev
```

Bật "Áp dụng văn bản sửa đổi số 1" ở thanh trên để thấy hạn bảo lãnh đổi theo ngày đóng thầu mới.
Kiểm thử: `cd backend && pytest`, `cd frontend && pnpm exec tsc --noEmit && pnpm lint`.

## Mã nguồn

```
backend/    FastAPI + quy tắc Python, dữ liệu, kiểm thử (xem backend/README.md)
frontend/   Next.js + shadcn/ui, quy ước trang trong frontend/RULES.md (xem frontend/README.md)
docs/       tài liệu, bộ công cụ thiết kế
DESIGN.md   hệ thống thiết kế
PRODUCT.md  người dùng, mục đích, nguyên tắc sản phẩm
```

## Quy ước

- Không đủ dữ liệu thì kết luận là "Chưa kiểm được", không ghi "Đạt".
- Ngày, số tiền và xếp người tính bằng quy tắc trong `backend/bidproof/quy_tac/`, không để mô hình ngôn ngữ đoán.
- Điểm nghi vấn chỉ nêu số liệu và người cần hỏi, không kết luận ai sai. Ngưỡng nằm đầu tệp `backend/bidproof/quy_tac/nghien_cuu.py`.
- Số liệu thật phải có liên kết nguồn, và phân biệt giá trúng với giá dự thầu.
- Mã khác chỉ gọi dịch vụ VNPT qua `backend/bidproof/vnpt/giao_dien.py`, để lúc nào cũng quay về bản mẫu được.
- Giao diện dùng component shadcn/ui, chỉ chế độ sáng, một màu chủ xanh mực; đỏ chỉ dùng cho chỗ thiếu hoặc sai. Chi tiết ở `DESIGN.md` và `frontend/RULES.md`.
- Không đưa lên repo: khóa API, tài khoản cuộc thi, giấy tờ thật của công ty, ảnh căn cước. `.gitignore` đã chặn các loại tệp thường gặp nhưng vẫn phải tự kiểm tra trước khi commit.
