# BidProof backend

FastAPI + quy tắc kiểm tra bằng Python. Đây là nơi duy nhất tính ngày, tiền, xếp nhân sự và kết luận.

```bash
python3 -m venv .venv && source .venv/bin/activate
pip install -r requirements-dev.txt
uvicorn bidproof.main:app --reload --port 8000
pytest
```

```
bidproof/
  main.py         API cho frontend (/api/du-lieu, /api/hoi-dap) và giao diện Jinja cũ
  mo_hinh.py      kiểu dữ liệu dùng chung
  quy_tac/        tính hạn, so tên và số tiền, xếp người, dự trù, điểm nghi vấn
  vnpt/           SmartReader, SmartBot, eKYC: khung chung và bản dựng sẵn
  templates/, static/   giao diện Jinja cũ
du_lieu_mau/      gói thầu dùng để chạy thử
du_lieu_cong_khai/ số liệu thật từ báo và trang bán hàng, có nguồn
scripts/          xuất giao diện Jinja thành một tệp
tests/
```
