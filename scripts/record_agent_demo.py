"""Quay clip 16 giây cho màn agent ở máy cục bộ.

Chạy khi backend ở :8000 và frontend ở :3000 đã bật. Clip chỉ dùng dữ liệu mẫu.
"""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright

OUT = Path("artifacts")
OUT.mkdir(exist_ok=True)
BASE_URL = os.getenv("BIDPROOF_DEMO_URL", "http://127.0.0.1:3000").rstrip("/")
LANGUAGE = os.getenv("BIDPROOF_DEMO_LANGUAGE", "vi").lower()
USERNAME = os.getenv("BIDPROOF_DEMO_USERNAME", "tranquocviet")
PASSWORD = os.getenv("BIDPROOF_DEMO_PASSWORD", "may-minh-tranquocviet")

with sync_playwright() as p:
    browser = p.chromium.launch(headless=True)
    page = browser.new_page(viewport={"width": 1280, "height": 800}, record_video_dir=str(OUT))
    page.goto(f"{BASE_URL}/dang-nhap")
    page.get_by_label("Tên đăng nhập").fill(USERNAME)
    page.get_by_label("Mật khẩu").fill(PASSWORD)
    page.get_by_role("button", name="Đăng nhập").click()
    page.wait_for_url("**/soi-ho-so")
    if LANGUAGE == "en":
        page.get_by_role("button", name="Switch to English").click()
        page.wait_for_timeout(500)
    page.goto(f"{BASE_URL}/thay-doi")
    page.locator("textarea").fill(
        "Notice 01: move tender close from 19/01 to 26/01/2027. "
        "The bid bond must remain valid. The quality certificate expires on 22/01. "
        "Add key personnel."
        if LANGUAGE == "en"
        else "Thông báo 01: dời đóng thầu từ 19/01 sang 26/01/2027. "
        "Thư bảo lãnh phải còn hiệu lực. Chứng nhận chất lượng hết hạn 22/01. "
        "Bổ sung nhân sự chủ chốt."
    )
    page.get_by_role("button", name="Run agent" if LANGUAGE == "en" else "Chạy agent").click()
    page.get_by_text("Pending review" if LANGUAGE == "en" else "Chờ nhận").first.wait_for(timeout=180_000)
    page.screenshot(path=str(OUT / "agent-screen.png"), full_page=True)
    page.wait_for_timeout(16_000)
    video = page.video
    page.close()
    path = video.path()
    browser.close()
    target = OUT / "agent-demo.mp4"
    Path(path).replace(target)
    print(target)
