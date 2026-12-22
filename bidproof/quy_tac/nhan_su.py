"""Xếp mỗi người vào đúng một vai trò (ghép cặp cực đại).

Người trùng số định danh chỉ tính một lần. Chứng chỉ hết hạn trước ngày đóng thầu
không được tính. Thiếu số định danh hoặc ngày hết hạn thì ghi là chưa kiểm được.
"""
from datetime import date

from pydantic import BaseModel

from bidproof.mo_hinh import KetLuan, NhanSu


class DongVaiTro(BaseModel):
    vai_tro: str
    can: int
    nguoi: list[str]

    @property
    def thieu(self) -> int:
        return self.can - len(self.nguoi)


class KetQuaXep(BaseModel):
    ket_luan: KetLuan
    dong: list[DongVaiTro]
    ghi_chu: list[str]

    @property
    def tong_thieu(self) -> int:
        return sum(d.thieu for d in self.dong)


def _ghep(nguoi: list[tuple[str, set[str]]], can: dict[str, int]) -> list[DongVaiTro]:
    vi_tri = [vt for vt, n in can.items() for _ in range(n)]
    giu: dict[int, int] = {}  # người -> vị trí

    def tim(v: int, da_xet: set[int]) -> bool:
        for i, (_, vai_tro) in enumerate(nguoi):
            if vi_tri[v] in vai_tro and i not in da_xet:
                da_xet.add(i)
                if i not in giu or tim(giu[i], da_xet):
                    giu[i] = v
                    return True
        return False

    for v in range(len(vi_tri)):
        tim(v, set())
    return [DongVaiTro(vai_tro=vt, can=n,
                       nguoi=[nguoi[i][0] for i, v in sorted(giu.items()) if vi_tri[v] == vt])
            for vt, n in can.items()]


def xep_nhan_su(ds: list[NhanSu], can: dict[str, int], ngay_dong_thau: date) -> KetQuaXep:
    chac: dict[str, tuple[str, set[str]]] = {}
    chua_ro: list[tuple[str, set[str]]] = []
    ghi_chu = []
    da_thay: dict[str, str] = {}
    for p in ds:
        if p.so_dinh_danh:
            if p.so_dinh_danh in da_thay:
                ghi_chu.append(f"{p.ho_ten} và {da_thay[p.so_dinh_danh]} cùng số định danh, tính là một người")
            da_thay.setdefault(p.so_dinh_danh, p.ho_ten)
        if p.chung_chi_het_han and p.chung_chi_het_han < ngay_dong_thau:
            ghi_chu.append(f"{p.ho_ten}: chứng chỉ hết hạn {p.chung_chi_het_han:%d/%m/%Y}, không tính")
        elif not p.so_dinh_danh or not p.chung_chi_het_han:
            thieu = "số định danh" if not p.so_dinh_danh else "ngày hết hạn chứng chỉ"
            ghi_chu.append(f"{p.ho_ten}: chưa có {thieu}, chưa kiểm được")
            chua_ro.append((p.ho_ten, set(p.vai_tro)))
        elif p.so_dinh_danh in chac:
            chac[p.so_dinh_danh][1].update(p.vai_tro)
        else:
            chac[p.so_dinh_danh] = (p.ho_ten, set(p.vai_tro))

    dong = _ghep(list(chac.values()), can)
    if all(d.thieu == 0 for d in dong):
        ket_luan = KetLuan.DAT
    elif all(d.thieu == 0 for d in _ghep([*chac.values(), *chua_ro], can)):
        ket_luan = KetLuan.CHUA_KIEM_DUOC
    else:
        ket_luan = KetLuan.THIEU
    return KetQuaXep(ket_luan=ket_luan, dong=dong, ghi_chu=ghi_chu)
