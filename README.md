# BidProof

Công cụ cho nhân viên phòng đấu thầu ở công ty số hóa tài liệu: biết gói thầu cần giấy tờ gì, công ty còn thiếu gì, phải xin ai và chỗ nào sai trước khi nộp. Bài dự thi VNPT AI Hackathon 2026 của đội AI Match, Track 1, đề 6.

## Hiện có gì

Đây là khung ban đầu, chạy trên một gói thầu giả.

| Phần | Tình trạng |
|---|---|
| Rà thư bảo lãnh: tên, số tiền, ngày hiệu lực, hạn | Chạy được, có kiểm thử |
| Xếp nhân sự, mỗi người một vai trò | Chạy được, có kiểm thử |
| Tính lại khi có văn bản sửa đổi | Chạy được với sửa đổi mẫu |
| Năm trang giao diện | Chỉ xem, chưa nhập được |
| Tải tệp lên, tách yêu cầu, lưu dữ liệu | Chưa làm |
| SmartReader, SmartBot, eKYC | Mới có bản mẫu, chưa gọi API thật |

Việc tiếp theo nằm ở [docs/viec-can-lam.md](docs/viec-can-lam.md).

## Chạy thử

Cần Python 3.11 trở lên.

```bash
python3 -m venv .venv
source .venv/bin/activate        # Windows: .venv\Scripts\activate
pip install -r requirements-dev.txt
uvicorn bidproof.main:app --reload
```

Mở http://127.0.0.1:8000, bấm "Áp dụng văn bản sửa đổi" để thấy hạn bảo lãnh đổi theo ngày đóng thầu mới. Chạy kiểm thử bằng `pytest`.

## Mã nguồn

```
bidproof/
  main.py         năm trang
  mo_hinh.py      kiểu dữ liệu dùng chung
  quy_tac/        tính hạn, so tên và số tiền, xếp người
  vnpt/           SmartReader, SmartBot, eKYC: khung chung và bản mẫu
  templates/, static/
du_lieu_mau/      gói thầu giả
tests/
```

## Quy ước

- Không đủ dữ liệu thì kết luận là "Chưa kiểm được", không ghi "Đạt".
- Ngày, số tiền và xếp người tính bằng quy tắc trong `quy_tac/`, không để mô hình ngôn ngữ đoán.
- Mã khác chỉ gọi dịch vụ VNPT qua `vnpt/giao_dien.py`, để lúc nào cũng quay về bản mẫu được.
- Không đưa lên repo: khóa API, tài khoản cuộc thi, giấy tờ thật của công ty, ảnh căn cước. `.gitignore` đã chặn các loại tệp thường gặp nhưng vẫn phải tự kiểm tra trước khi commit.
