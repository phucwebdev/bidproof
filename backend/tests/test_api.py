"""API JSON cho giao diện Next.js: phải trả cùng số liệu với quy tắc, có cả bản sửa đổi."""
from fastapi.testclient import TestClient

from bidproof.main import app

client = TestClient(app)


def test_api_du_lieu_doi_theo_sua_doi():
    goc, moi = (client.get(f"/api/du-lieu{q}").json() for q in ("", "?sua_doi=true"))
    assert goc["sua_doi"] is False and moi["sua_doi"] is True
    assert moi["goi"]["ngay_dong_thau"] == moi["van_ban_sua_doi"]["ngay_dong_thau"]
    assert moi["ngay_dong_thau_goc"] == goc["goi"]["ngay_dong_thau"]
    assert sum(goc["dem"].values()) == len(goc["bang"])


def test_api_co_truong_tinh_san():
    d = client.get("/api/du-lieu").json()
    assert all("giam_gia" in g for g in d["ck"]["goi_tuong_tu"])
    assert all("don_gia" in g for g in d["nc"]["goi_tuong_tu"])
    assert all("thieu" in r for r in d["xep"]["dong"])


def test_api_hoi_dap():
    ds = client.get("/api/hoi-dap").json()
    assert ds and all({"cau_hoi", "noi_dung", "trang"} <= set(h) for h in ds)
