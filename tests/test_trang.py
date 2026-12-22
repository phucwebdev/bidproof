import pytest
from fastapi.testclient import TestClient

from bidproof.main import TRANG, app
from bidproof.vnpt import tao_dich_vu

client = TestClient(app)


@pytest.mark.parametrize("url", [u for u, _ in TRANG])
@pytest.mark.parametrize("q", ["", "?sua_doi=true"])
def test_nam_trang_deu_mo_duoc(url, q):
    r = client.get(url + q)
    assert r.status_code == 200
    assert ("26/01/2027" if q else "19/01/2027") in r.text


def test_hoi_dap_co_so_trang_hoac_khong_tra_loi():
    assert "(trang 31)" in client.get("/yeu-cau", params={"hoi": "nhân sự cần chứng chỉ gì"}).text
    assert "Không tìm thấy" in client.get("/yeu-cau", params={"hoi": "thời tiết hôm nay"}).text


def test_api_that_chua_viet_thi_bao_ro(monkeypatch):
    monkeypatch.setenv("BIDPROOF_VNPT", "that")
    with pytest.raises(NotImplementedError):
        tao_dich_vu()
