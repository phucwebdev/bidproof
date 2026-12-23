from datetime import date

import pytest

from bidproof.main import nap_cong_khai, nap_nghien_cuu
from bidproof.quy_tac.nghien_cuu import BaoGia, lap_du_tru, so_bao_gia, tim_nghi_van, tong_du_tru

GOC, MOI = date(2027, 1, 19), date(2027, 1, 26)


def chon(nc, ngay):
    return {t: next((d.bao_gia.doi_tac for d in ds if d.chon), None) for t, ds in so_bao_gia(nc, ngay).items()}


def nghi_van(nc, ngay=GOC):
    bg = so_bao_gia(nc, ngay)
    return " | ".join(n.van_de for n in tim_nghi_van(nc, bg, tong_du_tru(nc, lap_du_tru(nc, bg))))


def test_quy_doi_thue_va_khong_doan():
    b = dict(hang_muc="x", doi_tac="y", don_gia=1000, giao_ngay=1, bao_hanh_thang=1)
    assert BaoGia(**b, gom_thue=True).gia_gom_thue == 1000
    assert BaoGia(**b, gom_thue=False, thue_suat=8).gia_gom_thue == 1080
    assert BaoGia(**b).gia_gom_thue is None


def test_doi_ngay_dong_thau_lam_bao_gia_het_han_va_du_tru_doi():
    nc = nap_nghien_cuu()
    assert chon(nc, GOC)["Thuê máy quét A3"] == "Đối tác Mẫu 1"
    assert chon(nc, MOI)["Thuê máy quét A3"] == "Đối tác Mẫu 2"
    tong = [tong_du_tru(nc, lap_du_tru(nc, so_bao_gia(nc, d))) for d in (GOC, MOI)]
    # 18 máy-tháng, chênh 14.256.000 - 13.000.000, cộng dự phòng 8%
    assert tong[1] - tong[0] == round(18 * 1_256_000 * 1.08)


def test_thieu_don_gia_thi_khong_ra_tong():
    nc = nap_nghien_cuu()
    nc.bao_gia = [b for b in nc.bao_gia if b.hang_muc != "Ổ lưu trữ dữ liệu"]
    assert tong_du_tru(nc, lap_du_tru(nc, so_bao_gia(nc, GOC))) is None
    assert "Chưa lập được tổng dự trù" in nghi_van(nc)


@pytest.mark.parametrize("cau", ["mỗi trang thấp hơn", "Tiến độ nhanh hơn", "trúng phần lớn", "thấp hơn mức giữa 32%",
                                 "chưa rõ đã gồm thuế", "mới có 2 báo giá", "thiếu số trang"])
def test_neu_du_diem_nghi_van(cau):
    assert cau in nghi_van(nap_nghien_cuu())


def test_so_lieu_binh_thuong_thi_khong_nghi_van_oan():
    nc = nap_nghien_cuu()
    nc.quy_mo.gia_goi, nc.quy_mo.so_ngay = 11_200_000_000, 180
    nc.goi_tuong_tu = [g for g in nc.goi_tuong_tu if g.so_trang and g.ben_moi_thau != nc.ben_moi_thau.ten]
    nc.ben_moi_thau.tam_ung, nc.ben_moi_thau.ngay_thanh_toan = "20%", 30
    nc.bao_gia = [b.model_copy(update=dict(don_gia=100, gom_thue=True, hieu_luc_den=MOI, doi_tac=str(i), hang_muc=t))
                  for t in {b.hang_muc for b in nc.bao_gia} for i, b in enumerate(nc.bao_gia[:3])]
    assert nghi_van(nc, MOI) == ""


def test_hai_noi_ban_ghi_cong_suat_lech_nhau():
    nc, ck = nap_nghien_cuu(), nap_cong_khai()
    bg = so_bao_gia(nc, GOC)
    lech = [n for n in tim_nghi_van(nc, bg, 1, ck.may_quet) if "công suất" in n.van_de]
    assert len(lech) == 1 and "44.000" in lech[0].can_cu and "91.000" in lech[0].can_cu


def test_so_lieu_that_deu_co_nguon():
    ck = nap_cong_khai()
    assert all(x.nguon.startswith("https://") for x in [*ck.goi_tuong_tu, *ck.don_gia_trang, *ck.may_quet])
    assert sum(g.loai_gia == "trúng" for g in ck.goi_tuong_tu) == 4
