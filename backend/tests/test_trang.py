import pytest
from fastapi.testclient import TestClient

from bidproof.main import app, nap_ho_so
from bidproof.vnpt import tao_dich_vu
from bidproof.vnpt.mau import SmartBotMau
from scripts.xuat_demo import TRANG, xuat

client = TestClient(app)


@pytest.mark.parametrize("url", [f"/{u}" for u in TRANG])
@pytest.mark.parametrize("q", ["", "?sua_doi=true"])
def test_moi_trang_deu_mo_duoc(url, q):
    r = client.get(url + q)
    assert r.status_code == 200
    assert ("26/01/2027" if q else "19/01/2027") in r.text


def test_hoi_dap_co_so_trang_hoac_khong_tra_loi():
    yeu_cau = nap_ho_so().goi.yeu_cau
    assert SmartBotMau().hoi("nhân sự cần chứng chỉ gì", yeu_cau).trang == [31]
    assert SmartBotMau().hoi("thời tiết hôm nay", yeu_cau).trang == []


def test_xuat_demo_khong_con_lien_ket_noi_bo():
    html = xuat()
    assert html.count('class="app"') == 2 * len(TRANG)
    assert 'href="/' not in html and 'src="/' not in html


def test_api_that_chua_viet_thi_bao_ro(monkeypatch):
    monkeypatch.setenv("BIDPROOF_VNPT", "that")
    with pytest.raises(NotImplementedError):
        tao_dich_vu()
