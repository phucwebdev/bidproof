from datetime import date

import pytest

from bidproof.main import nap_ho_so
from bidproof.mo_hinh import KetLuan, NhanSu, ThuBaoLanh, ap_dung_sua_doi
from bidproof.quy_tac.bao_lanh import han_toi_thieu, ra_bao_lanh
from bidproof.quy_tac.doi_chieu import bang_yeu_cau
from bidproof.quy_tac.nhan_su import xep_nhan_su

DONG_THAU = date(2027, 1, 26)


def _nap(sua_doi):
    hs = nap_ho_so()
    return hs, ap_dung_sua_doi(hs.goi, hs.sua_doi) if sua_doi else hs.goi


def nguoi(ma, *vai_tro, han=date(2028, 1, 1)):
    return NhanSu(ho_ten=f"Người {ma}", so_dinh_danh=ma, vai_tro=vai_tro, chung_chi_het_han=han)


def thu(goi, **doi):
    dung = dict(ben_thu_huong=goi.ben_moi_thau, so_tien=goi.bao_lanh_so_tien,
                ngay_hieu_luc=goi.ngay_dong_thau, ngay_het_han=han_toi_thieu(goi))
    return ThuBaoLanh(**(dung | doi))


def test_doi_ngay_dong_thau_thi_han_bao_lanh_doi_theo():
    _, goc = _nap(False)
    hs, moi = _nap(True)
    assert han_toi_thieu(goc) == date(2027, 5, 18)
    assert han_toi_thieu(moi) == date(2027, 5, 25)
    han = {g.ngay_dong_thau: ra_bao_lanh(hs.bao_lanh, g)[-1] for g in (goc, moi)}
    assert han[goc.ngay_dong_thau].ket_luan == KetLuan.DAT
    assert han[moi.ngay_dong_thau].ket_luan == KetLuan.THIEU
    assert "thiếu 3 ngày" in han[moi.ngay_dong_thau].ly_do


def test_thu_bao_lanh_dung_het_thi_dat():
    _, goi = _nap(True)
    assert {k.ket_luan for k in ra_bao_lanh(thu(goi), goi)} == {KetLuan.DAT}


@pytest.mark.parametrize("truong", ["ben_thu_huong", "so_tien", "ngay_hieu_luc", "ngay_het_han"])
def test_thieu_du_lieu_thi_khong_bao_gio_ghi_dat(truong):
    _, goi = _nap(True)
    kq = ra_bao_lanh(thu(goi, **{truong: None}), goi)
    assert [k.ket_luan for k in kq].count(KetLuan.CHUA_KIEM_DUOC) == 1


def test_nguoi_hai_vai_chi_duoc_tinh_mot_lan():
    can = {"Biên mục": 1, "Quét": 1}
    assert xep_nhan_su([nguoi("1", "Biên mục", "Quét")], can, DONG_THAU).tong_thieu == 1
    # Phải đổi chỗ người 1 sang Quét thì mới đủ.
    du = [nguoi("1", "Biên mục", "Quét"), nguoi("2", "Biên mục")]
    assert xep_nhan_su(du, can, DONG_THAU).ket_luan == KetLuan.DAT


def test_trung_so_dinh_danh_la_mot_nguoi():
    kq = xep_nhan_su([nguoi("1", "Quét"), nguoi("1", "Quét")], {"Quét": 2}, DONG_THAU)
    assert kq.ket_luan == KetLuan.THIEU and kq.tong_thieu == 1


def test_chung_chi_het_han_va_thieu_ngay():
    het = nguoi("1", "Quét", han=date(2027, 1, 25))
    chua_ro = nguoi("2", "Quét", han=None)
    assert xep_nhan_su([het], {"Quét": 1}, DONG_THAU).ket_luan == KetLuan.THIEU
    assert xep_nhan_su([chua_ro], {"Quét": 1}, DONG_THAU).ket_luan == KetLuan.CHUA_KIEM_DUOC


def test_chung_nhan_het_han_khi_doi_ngay_dong_thau():
    kq = []
    for sua_doi in (False, True):
        hs, goi = _nap(sua_doi)
        kq.append({yc.giay_to: k.ket_luan for yc, k in bang_yeu_cau(goi, hs)}["Chứng nhận quản lý chất lượng"])
    assert kq == [KetLuan.DAT, KetLuan.THIEU]


def test_chi_xac_nhan_tay_moi_dat_khi_chua_co_quy_tac():
    hs, goi = _nap(True)
    da_xem = {g.ten: g.da_xem for g in hs.giay_to}
    for yc, k in bang_yeu_cau(goi, hs):
        if yc.loai == "khac":
            assert (k.ket_luan == KetLuan.DAT) == da_xem.get(yc.giay_to, False)
