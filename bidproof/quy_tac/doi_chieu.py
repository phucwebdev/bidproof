"""Kết luận từng dòng của bảng yêu cầu và danh sách việc còn thiếu."""
from bidproof.mo_hinh import GoiThau, HoSo, KetLuan, KetQua, YeuCau
from bidproof.quy_tac.bao_lanh import ra_bao_lanh
from bidproof.quy_tac.nhan_su import xep_nhan_su


def _gop(ds: list[KetQua]) -> tuple[KetLuan, str]:
    """Lấy kết luận xấu nhất, nêu mọi mục chưa đạt. Không ra Đạt khi còn mục chưa kiểm được."""
    vuong = [k for k in ds if k.ket_luan != KetLuan.DAT]
    if not vuong:
        return KetLuan.DAT, "Khớp với hồ sơ mời thầu"
    thu_tu = [KetLuan.THIEU, KetLuan.CHUA_KIEM_DUOC, KetLuan.CAN_NGUOI_XEM]
    xau_nhat = min((k.ket_luan for k in vuong), key=thu_tu.index)
    return xau_nhat, "; ".join(f"{k.muc}: {k.ly_do}" for k in vuong)


def ket_luan_dong(yc: YeuCau, goi: GoiThau, hs: HoSo) -> KetQua:
    if yc.loai == "bao_lanh":
        kl, ly_do = _gop(ra_bao_lanh(hs.bao_lanh, goi))
    elif yc.loai == "nhan_su":
        xep = xep_nhan_su(hs.nhan_su, goi.nhan_su_can, goi.ngay_dong_thau)
        kl = xep.ket_luan
        ly_do = f"Còn thiếu {xep.tong_thieu} vị trí" if xep.tong_thieu else "Đủ người cho mọi vai trò"
    else:
        giay_to = next((g for g in hs.giay_to if g.ten == yc.giay_to), None)
        if giay_to is None:
            kl, ly_do = KetLuan.THIEU, "Chưa có giấy tờ trong kho"
        elif yc.loai == "han" and giay_to.het_han:
            con_han = giay_to.het_han >= goi.ngay_dong_thau
            kl = KetLuan.DAT if con_han else KetLuan.THIEU
            ly_do = (f"Hết hạn {giay_to.het_han:%d/%m/%Y}, "
                     f"{'sau' if con_han else 'trước'} ngày đóng thầu {goi.ngay_dong_thau:%d/%m/%Y}")
        elif yc.loai == "han":
            kl, ly_do = KetLuan.CHUA_KIEM_DUOC, "Không đọc được ngày hết hạn"
        elif giay_to.da_xem:
            kl, ly_do = KetLuan.DAT, "Nhân viên đã xem và xác nhận"
        else:
            # Chưa có quy tắc cho loại này nên để người đọc kết luận.
            kl, ly_do = KetLuan.CAN_NGUOI_XEM, giay_to.ghi_chu or "Đã có giấy tờ, chưa có quy tắc tự kiểm"
    return KetQua(muc=yc.noi_dung, ket_luan=kl, ly_do=ly_do)


def bang_yeu_cau(goi: GoiThau, hs: HoSo) -> list[tuple[YeuCau, KetQua]]:
    return [(yc, ket_luan_dong(yc, goi, hs)) for yc in goi.yeu_cau]
