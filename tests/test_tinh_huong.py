"""Chạy các tình huống giả qua quy tắc. Tình huống có `chua_lam` được phép sai cho tới khi có quy tắc."""
import json
from datetime import date
from pathlib import Path

import pytest

from bidproof.mo_hinh import GoiThau, KetLuan, NhanSu, ThuBaoLanh
from bidproof.quy_tac.bao_lanh import ra_bao_lanh
from bidproof.quy_tac.nhan_su import xep_nhan_su

TINH_HUONG = json.loads((Path(__file__).parent / "du_lieu" / "tinh_huong.json").read_text(encoding="utf-8"))["tinh_huong"]
MONG_DOI = {
    "Đạt": {KetLuan.DAT},
    "Bị loại": {KetLuan.THIEU},
    "Được bổ sung": {KetLuan.THIEU},
    "Chưa kết luận được": {KetLuan.CAN_NGUOI_XEM, KetLuan.CHUA_KIEM_DUOC},
}


def _bao_lanh(goi: dict, thu: dict) -> KetLuan:
    g = GoiThau(ten="Gói mẫu", ben_moi_thau=goi["thu_huong"],
                ngay_dong_thau=date.fromisoformat(goi.get("gia_han_den") or goi["dong_thau"]),
                bao_lanh_so_ngay=goi["bao_lanh_ngay"], bao_lanh_so_tien=goi["so_tien"], nhan_su_can={}, yeu_cau=[])
    t = ThuBaoLanh(ben_thu_huong=thu["thu_huong"], so_tien=thu["so_tien"],
                   ngay_hieu_luc=thu["hieu_luc_tu"], ngay_het_han=thu["het_han"])
    ket_luan = {k.ket_luan for k in ra_bao_lanh(t, g)}
    return next((k for k in (KetLuan.THIEU, KetLuan.CHUA_KIEM_DUOC, KetLuan.CAN_NGUOI_XEM) if k in ket_luan), KetLuan.DAT)


def _nhan_su(dk: dict) -> KetLuan:
    ds = [NhanSu(**{k: p[k] for k in NhanSu.model_fields}) for p in dk["nguoi"]]
    return xep_nhan_su(ds, dk["can"], date.fromisoformat(dk["dong_thau"])).ket_luan


def _tham_so(t: dict):
    dau = [pytest.mark.xfail(reason=t["chua_lam"], strict=True)] if t["chua_lam"] else []
    return pytest.param(t, id=t["ma"], marks=dau)


@pytest.mark.parametrize("t", [_tham_so(t) for t in TINH_HUONG])
def test_tinh_huong(t):
    dk = t["du_kien"]
    ra = _bao_lanh(dk["goi"], dk["thu"]) if t["nhom"] == "Bảo lãnh" else _nhan_su(dk)
    assert ra in MONG_DOI[t["dap_an"]], t["giai_thich"]
