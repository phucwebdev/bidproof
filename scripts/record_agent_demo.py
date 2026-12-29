"""Quay clip 16 giây cho màn agent ở máy cục bộ.

Chạy khi backend ở :8000 và frontend ở :3000 đã bật. Clip chỉ dùng dữ liệu mẫu.
"""
from pathlib import Path
from playwright.sync_api import sync_playwright

OUT = Path("artifacts")
OUT.mkdir(exist_ok=True)

with sync_playwright() as p:
    browser = p.chromium.launch(headless=True)
    page = browser.new_page(viewport={"width": 1280, "height": 800}, record_video_dir=str(OUT))
    page.goto("http://127.0.0.1:3000/dang-nhap")
    page.get_by_label("Tên đăng nhập").fill("tranquocviet")
    page.get_by_label("Mật khẩu").fill("may-minh-tranquocviet")
    page.get_by_role("button", name="Đăng nhập").click()
    page.wait_for_url("**/soi-ho-so")
    page.goto("http://127.0.0.1:3000/thay-doi")
    page.get_by_label("Thông báo sửa đổi").fill(
        "Thông báo 01: dời đóng thầu từ 19/01 sang 26/01/2027. "
        "Thư bảo lãnh phải còn hiệu lực. Chứng nhận chất lượng hết hạn 22/01. "
        "Bổ sung nhân sự chủ chốt."
    )
    page.get_by_role("button", name="Chạy agent").click()
    page.get_by_text("Agent tạo 3 đề xuất chờ nhận").wait_for()
    page.screenshot(path=str(OUT / "agent-screen.png"), full_page=True)
    page.wait_for_timeout(16_000)
    video = page.video
    page.close()
    path = video.path()
    browser.close()
    target = OUT / "agent-demo.mp4"
    Path(path).replace(target)
    print(target)
