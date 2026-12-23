"""Rà thư bảo lãnh dự thầu so với hồ sơ mời thầu."""
from datetime import date, timedelta

from bidproof.mo_hinh import GoiThau, KetLuan, KetQua, ThuBaoLanh


def _dong(so: int) -> str:
    return f"{so:,}".replace(",", ".") + " đồng"


def _ngay(d: date) -> str:
    return f"{d:%d/%m/%Y}"


def han_toi_thieu(goi: GoiThau) -> date:
    # Ngày đóng thầu là ngày thứ 1 (khoản 32 Điều 4 Luật Đấu thầu 22/2023/QH15), nên trừ đi 1.
    return goi.ngay_dong_thau + timedelta(days=goi.bao_lanh_so_ngay - 1)


def ra_bao_lanh(thu: ThuBaoLanh, goi: GoiThau) -> list[KetQua]:
    kq = []

    def ghi(muc: str, trong_thu: str | None, dat: bool, phai_la: str, ly_do: str):
        if not trong_thu:
            ket_luan, ly_do = KetLuan.CHUA_KIEM_DUOC, "Không đọc được trong thư"
        else:
            ket_luan = KetLuan.DAT if dat else KetLuan.THIEU
        kq.append(KetQua(muc=muc, ket_luan=ket_luan, ly_do=ly_do,
                         trong_ho_so=trong_thu or "Không đọc được", phai_la=phai_la))

    ten, dung_ten = " ".join((thu.ben_thu_huong or "").split()), " ".join(goi.ben_moi_thau.split())
    ghi("Tên bên thụ hưởng", ten, ten == dung_ten, dung_ten,
        "Khớp tên bên mời thầu" if ten == dung_ten else f"Thư ghi “{ten}”, hồ sơ mời thầu ghi “{dung_ten}”")

    tien, can_tien = thu.so_tien, goi.bao_lanh_so_tien
    ghi("Số tiền", None if tien is None else _dong(tien), tien is not None and tien >= can_tien,
        f"từ {_dong(can_tien)}", f"Thư ghi {_dong(tien or 0)}, cần từ {_dong(can_tien)}")

    hl, dong = thu.ngay_hieu_luc, goi.ngay_dong_thau
    ghi("Ngày hiệu lực", hl and _ngay(hl), hl is not None and hl <= dong, f"không muộn hơn {_ngay(dong)}",
        f"Hiệu lực từ {_ngay(hl)}, đóng thầu {_ngay(dong)}" if hl else "")

    het, can = thu.ngay_het_han, han_toi_thieu(goi)
    ly_do = f"{goi.bao_lanh_so_ngay} ngày, tính cả ngày đóng thầu {_ngay(dong)}, là đến {_ngay(can)}"
    if het and het < can:
        ly_do += f", thư thiếu {(can - het).days} ngày"
    ghi("Hạn bảo lãnh", het and _ngay(het), het is not None and het >= can, f"từ {_ngay(can)}", ly_do)
    return kq
