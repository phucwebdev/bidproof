"""Rà thư bảo lãnh dự thầu so với hồ sơ mời thầu."""
from datetime import date, timedelta

from bidproof.mo_hinh import GoiThau, KetLuan, KetQua, ThuBaoLanh


def _dong(so: int) -> str:
    return f"{so:,}".replace(",", ".") + " đồng"


def han_toi_thieu(goi: GoiThau) -> date:
    # TODO: đối chiếu cách đếm ngày (có tính ngày đóng thầu hay không) với hồ sơ mời thầu thật.
    return goi.ngay_dong_thau + timedelta(days=goi.bao_lanh_so_ngay)


def ra_bao_lanh(thu: ThuBaoLanh, goi: GoiThau) -> list[KetQua]:
    kq = []

    def ghi(muc, gia_tri, dat, ly_do):
        if gia_tri is None:
            kq.append(KetQua(muc=muc, ket_luan=KetLuan.CHUA_KIEM_DUOC, ly_do="Không đọc được trong thư"))
        else:
            kq.append(KetQua(muc=muc, ket_luan=KetLuan.DAT if dat else KetLuan.THIEU, ly_do=ly_do))

    ten = thu.ben_thu_huong and " ".join(thu.ben_thu_huong.split())
    ghi("Tên bên thụ hưởng", ten or None, ten == " ".join(goi.ben_moi_thau.split()),
        f"Thư ghi “{ten}”, hồ sơ mời thầu ghi “{goi.ben_moi_thau}”")

    tien = thu.so_tien
    ghi("Số tiền", tien, tien is not None and tien >= goi.bao_lanh_so_tien,
        f"Thư ghi {_dong(tien or 0)}, cần từ {_dong(goi.bao_lanh_so_tien)}")

    hl = thu.ngay_hieu_luc
    ghi("Ngày hiệu lực", hl, hl is not None and hl <= goi.ngay_dong_thau,
        f"Hiệu lực từ {hl:%d/%m/%Y}, đóng thầu {goi.ngay_dong_thau:%d/%m/%Y}" if hl else "")

    het, can = thu.ngay_het_han, han_toi_thieu(goi)
    if het:
        ly_do = (f"{goi.ngay_dong_thau:%d/%m/%Y} + {goi.bao_lanh_so_ngay} ngày = {can:%d/%m/%Y}; "
                 f"thư ghi {het:%d/%m/%Y}")
        if het < can:
            ly_do += f", thiếu {(can - het).days} ngày"
    ghi("Hạn bảo lãnh", het, het is not None and het >= can, ly_do if het else "")
    return kq
