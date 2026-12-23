"""Gộp mọi trang, trước và sau văn bản sửa đổi, thành một tệp HTML để gửi xem thử.

Chạy từ thư mục gốc: python -m scripts.xuat_demo demo.html
"""
import base64
import re
import sys

from fastapi.testclient import TestClient

from bidproof.main import GOC, app

TRANG = ["thi-truong", "ben-moi-thau", "du-tru", "bao-gia", "xac-minh",
         "yeu-cau", "nhan-su", "viec", "ra-soat", "kho"]
MO_TA = ("Bản demo giao diện BidProof, công cụ rà hồ sơ dự thầu gói số hóa tài liệu. Người xem chuyển giữa các trang "
         "bằng thanh bên: thị trường, bên mời thầu, dự trù, báo giá, điểm cần xác minh và hồ sơ dự thầu; sửa dự trù thì tổng tính lại. Nền trắng, góc vuông, dữ liệu mẫu.")
CHUYEN = """
{
  let sd = "0";
  const ds = [...document.querySelectorAll(".app")];
  const hien = () => {
    const url = ds.some((a) => a.dataset.url === location.hash.slice(1)) ? location.hash.slice(1) : "thi-truong";
    for (const a of ds) { a.hidden = a.dataset.url !== url || a.dataset.sd !== sd; a.querySelector(".ben").classList.remove("mo"); }
    scrollTo(0, 0);
  };
  document.addEventListener("click", (e) => {
    const a = e.target.closest("[data-doi]");
    if (a) { e.preventDefault(); sd = a.dataset.doi; hien(); }
  });
  addEventListener("hashchange", hien);
  hien();
}
"""


def xuat() -> str:
    client = TestClient(app)
    khoi = []
    for url in TRANG:
        for q in ("", "?sua_doi=true"):
            r = client.get(f"/{url}{q}")
            r.raise_for_status()
            khoi.append(r.text.split("<!--khung-->")[1].split("<!--het-khung-->")[0])
    than = "\n".join(khoi).replace(' id="noi-dung" tabindex="-1"', "")
    than = re.sub(r'href="/([a-z-]+)(\?sua_doi=true)?"', r'href="#\1"', than)
    logo = "data:image/svg+xml;base64," + base64.b64encode((GOC / "static/logo.svg").read_bytes()).decode()
    than = than.replace("/static/logo.svg", logo)
    css, js = ((GOC / "static" / t).read_text(encoding="utf-8") for t in ("kieu.css", "giao_dien.js"))
    return f"""<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Demo giao diện BidProof</title>
<meta name="claude:search" content="{MO_TA}">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600&display=swap">
<style>
{css}</style>
</head>
<body>
{than}
<script>
{js}{CHUYEN}</script>
</body>
</html>
"""


if __name__ == "__main__":
    with open(sys.argv[1], "w", encoding="utf-8") as f:
        f.write(xuat())
