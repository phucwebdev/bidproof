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
    co: int

    @property
    def thieu(self) -> int:
        return self.can - self.co


class DongNguoi(BaseModel):
    nguoi: NhanSu
    xep_vao: str | None = None
    tinh_trang: str = ""  # vì sao không được xếp


class KetQuaXep(BaseModel):
    ket_luan: KetLuan
    dong: list[DongVaiTro]
    nguoi: list[DongNguoi]

    @property
    def tong_thieu(self) -> int:
        return sum(d.thieu for d in self.dong)


def _ghep(nguoi: dict[int, set[str]], can: dict[str, int]) -> dict[int, str]:
    """nguoi: dòng trong danh sách -> các vai trò làm được. Trả về dòng -> vai trò được xếp."""
    vi_tri = [vt for vt, n in can.items() for _ in range(n)]
    giu: dict[int, int] = {}  # dòng -> vị trí

    def tim(v: int, da_xet: set[int]) -> bool:
        for i, vai_tro in nguoi.items():
            if vi_tri[v] in vai_tro and i not in da_xet:
                da_xet.add(i)
                if i not in giu or tim(giu[i], da_xet):
                    giu[i] = v
                    return True
        return False

    for v in range(len(vi_tri)):
        tim(v, set())
    return {i: vi_tri[v] for i, v in giu.items()}


def xep_nhan_su(ds: list[NhanSu], can: dict[str, int], ngay_dong_thau: date) -> KetQuaXep:
    bang = [DongNguoi(nguoi=p) for p in ds]
    chac: dict[int, set[str]] = {}
    chua_ro: dict[int, set[str]] = {}
    dong_theo_so: dict[str, int] = {}
    for i, p in enumerate(ds):
        if p.chung_chi_het_han and p.chung_chi_het_han < ngay_dong_thau:
            bang[i].tinh_trang = "Chứng chỉ hết hạn trước ngày đóng thầu"
        elif not p.so_dinh_danh or not p.chung_chi_het_han:
            thieu = "số định danh" if not p.so_dinh_danh else "ngày hết hạn chứng chỉ"
            bang[i].tinh_trang = f"Chưa có {thieu}"
            chua_ro[i] = set(p.vai_tro)
        elif p.so_dinh_danh in dong_theo_so:
            dau = dong_theo_so[p.so_dinh_danh]
            chac[dau].update(p.vai_tro)
            bang[i].tinh_trang = f"Trùng số định danh với {ds[dau].ho_ten}"
        else:
            dong_theo_so[p.so_dinh_danh] = i
            chac[i] = set(p.vai_tro)

    xep = _ghep(chac, can)
    for i in chac:
        bang[i].xep_vao = xep.get(i)
        if i not in xep:
            bang[i].tinh_trang = "Dự phòng"
    du = sum(can.values())
    if len(xep) == du:
        ket_luan = KetLuan.DAT
    elif len(_ghep(chac | chua_ro, can)) == du:
        ket_luan = KetLuan.CHUA_KIEM_DUOC
    else:
        ket_luan = KetLuan.THIEU
    co = list(xep.values())
    return KetQuaXep(ket_luan=ket_luan, nguoi=bang,
                     dong=[DongVaiTro(vai_tro=vt, can=n, co=co.count(vt)) for vt, n in can.items()])
