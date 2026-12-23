"""Tìm hiểu gói thầu: so với gói tương tự, lập dự trù, so báo giá và nêu điểm nghi vấn.

Các ngưỡng dưới đây là mức đội tự đặt để nhắc người đọc, không phải quy định pháp luật.
Một điểm nghi vấn chỉ nói rằng cần xác minh, không kết luận ai làm sai.
"""
from collections import defaultdict
from datetime import date
from statistics import median

from pydantic import BaseModel

LECH_DON_GIA = 0.10  # giá gói trên mỗi trang thấp hơn mức giữa của các gói cũ
LECH_BAO_GIA = 0.25  # báo giá thấp hơn mức giữa của cùng hạng mục
TY_LE_TRUNG = 0.5  # một nhà thầu trúng từ nửa số gói của bên mời thầu trở lên
LECH_CONG_SUAT = 0.20  # hai nơi bán ghi công suất khác nhau cho cùng một máy
SO_GOI_TOI_THIEU = 3
SO_BAO_GIA_TOI_THIEU = 3


class QuyMo(BaseModel):
    gia_goi: int
    so_trang: int
    so_ngay: int


class BenMoiThau(BaseModel):
    ten: str
    loai: str
    dia_ban: str
    nguoi_lien_he: str
    nguon_von: str
    tam_ung: str | None = None
    ngay_thanh_toan: int | None = None


class GoiTuongTu(BaseModel):
    ten: str
    ben_moi_thau: str
    nam: int
    gia_goi: int
    gia_trung: int
    so_trang: int | None = None
    so_ngay: int
    so_nha_thau: int
    trung_thau: str
    nguon: str

    @property
    def don_gia(self) -> float | None:
        return self.gia_trung / self.so_trang if self.so_trang else None

    @property
    def trang_moi_ngay(self) -> float | None:
        return self.so_trang / self.so_ngay if self.so_trang else None

    @property
    def giam_gia(self) -> float:
        return 1 - self.gia_trung / self.gia_goi


class BaoGia(BaseModel):
    hang_muc: str
    doi_tac: str
    don_gia: int
    gom_thue: bool | None = None
    thue_suat: int | None = None
    hieu_luc_den: date | None = None
    giao_ngay: int
    bao_hanh_thang: int

    @property
    def gia_gom_thue(self) -> int | None:
        """None khi chưa rõ thuế: không đoán để so."""
        if self.gom_thue:
            return self.don_gia
        if self.gom_thue is None or self.thue_suat is None:
            return None
        return round(self.don_gia * (100 + self.thue_suat) / 100)


class HangMuc(BaseModel):
    ten: str
    don_vi: str
    khoi_luong: int
    don_gia: int | None = None
    bao_gia: str | None = None  # lấy đơn giá từ báo giá của hạng mục này


class CauHoiChung(BaseModel):
    cau_hoi: str
    vi_sao: str
    hoi_ai: str


class NghienCuu(BaseModel):
    quy_mo: QuyMo
    ben_moi_thau: BenMoiThau
    goi_tuong_tu: list[GoiTuongTu]
    bao_gia: list[BaoGia]
    du_tru: list[HangMuc]
    du_phong_phan_tram: int
    cau_hoi_chung: list[CauHoiChung] = []


class GoiCongKhai(BaseModel):
    """Gói thầu thật do báo đăng. loai_gia cho biết đó là giá trúng hay mới là giá dự thầu."""
    goi: str
    gia_goi_ty: float
    gia_nha_thau_ty: float
    loai_gia: str
    so_nha_thau: int
    nha_thau: str
    nguon: str

    @property
    def giam_gia(self) -> float:
        return 1 - self.gia_nha_thau_ty / self.gia_goi_ty


class DonGiaTrang(BaseModel):
    nguon_so_lieu: str
    tong_dong: int
    so_trang: int
    nguon: str

    @property
    def dong_moi_trang(self) -> float:
        return self.tong_dong / self.so_trang


class MayQuet(BaseModel):
    may: str
    nha_ban: str
    gia_dong: int
    vat: str
    cong_suat_to_ngay: int | None = None
    nguon: str


class CongKhai(BaseModel):
    ngay_tra: date
    goi_tuong_tu: list[GoiCongKhai]
    don_gia_trang: list[DonGiaTrang]
    may_quet: list[MayQuet]


class DongBaoGia(BaseModel):
    bao_gia: BaoGia
    vuong: list[str]
    chon: bool = False


class DongDuTru(BaseModel):
    hang_muc: HangMuc
    don_gia: int | None
    nguon: str


class NghiVan(BaseModel):
    ma: str
    quan_trong: bool
    van_de: str
    can_cu: str
    hoi_ai: str
    cau_hoi: str
    trang: str  # trang có số liệu gốc


def _so(n: float) -> str:
    return f"{round(n):,}".replace(",", ".")


def _pt(x: float) -> str:
    return f"{x * 100:.0f}%"


def so_bao_gia(nc: NghienCuu, ngay_dong_thau: date) -> dict[str, list[DongBaoGia]]:
    """Chọn giá thấp nhất trong các báo giá không vướng gì."""
    nhom: dict[str, list[BaoGia]] = defaultdict(list)
    for b in nc.bao_gia:
        nhom[b.hang_muc].append(b)
    kq = {}
    for ten, ds in nhom.items():
        gia = [b.gia_gom_thue for b in ds if b.gia_gom_thue is not None]
        giua = median(gia) if len(gia) >= SO_BAO_GIA_TOI_THIEU else None
        dong = []
        for b in ds:
            vuong = []
            if b.gia_gom_thue is None:
                vuong.append("Chưa rõ đã gồm thuế chưa")
            elif giua and b.gia_gom_thue < giua * (1 - LECH_BAO_GIA):
                vuong.append(f"Thấp hơn mức giữa {_pt(1 - b.gia_gom_thue / giua)}")
            if b.hieu_luc_den is None:
                vuong.append("Không ghi hạn báo giá")
            elif b.hieu_luc_den < ngay_dong_thau:
                vuong.append("Hết hạn trước ngày đóng thầu")
            dong.append(DongBaoGia(bao_gia=b, vuong=vuong))
        dung = [d for d in dong if not d.vuong]
        if dung:
            min(dung, key=lambda d: d.bao_gia.gia_gom_thue).chon = True
        kq[ten] = dong
    return kq


def lap_du_tru(nc: NghienCuu, bao_gia: dict[str, list[DongBaoGia]]) -> list[DongDuTru]:
    kq = []
    for h in nc.du_tru:
        if h.bao_gia is None:
            kq.append(DongDuTru(hang_muc=h, don_gia=h.don_gia, nguon="Định mức công ty"))
            continue
        chon = next((d.bao_gia for d in bao_gia.get(h.bao_gia, []) if d.chon), None)
        kq.append(DongDuTru(hang_muc=h, don_gia=chon and chon.gia_gom_thue,
                            nguon=f"Báo giá {chon.doi_tac}" if chon else "Chưa có báo giá dùng được"))
    return kq


def tong_du_tru(nc: NghienCuu, dong: list[DongDuTru]) -> int | None:
    """None khi còn dòng chưa có đơn giá: không cộng thiếu rồi coi là đủ."""
    if any(d.don_gia is None for d in dong):
        return None
    goc = sum(d.hang_muc.khoi_luong * d.don_gia for d in dong)
    return round(goc * (100 + nc.du_phong_phan_tram) / 100)


def don_gia_giua(ds: list[GoiTuongTu]) -> float | None:
    gia = [g.don_gia for g in ds if g.don_gia]
    return median(gia) if gia else None


def theo_nha_thau(ds: list[GoiTuongTu]) -> list[tuple[str, int, int]]:
    """(nhà thầu, số gói trúng, tổng giá trúng), nhiều tiền trước."""
    gom: dict[str, list[int]] = defaultdict(list)
    for g in ds:
        gom[g.trung_thau].append(g.gia_trung)
    return sorted(((t, len(v), sum(v)) for t, v in gom.items()), key=lambda x: -x[2])


def tim_nghi_van(nc: NghienCuu, bao_gia: dict[str, list[DongBaoGia]], tong: int | None,
                 may_quet: list[MayQuet] | None = None) -> list[NghiVan]:
    kq: list[NghiVan] = []

    def neu(quan_trong, van_de, can_cu, hoi_ai, cau_hoi, trang):
        kq.append(NghiVan(ma=f"NV-{len(kq) + 1:02}", quan_trong=quan_trong, van_de=van_de, can_cu=can_cu,
                          hoi_ai=hoi_ai, cau_hoi=cau_hoi, trang=trang))

    q, ben = nc.quy_mo, nc.ben_moi_thau
    gia_trang, giua = q.gia_goi / q.so_trang, don_gia_giua(nc.goi_tuong_tu)
    if giua and gia_trang < giua * (1 - LECH_DON_GIA):
        neu(True, "Giá gói tính trên mỗi trang thấp hơn các gói trước",
            f"Gói này {_so(gia_trang)} đồng/trang, mức giữa các gói cũ {_so(giua)} đồng/trang, thấp hơn {_pt(1 - gia_trang / giua)}",
            "Bên mời thầu", "Đơn giá mỗi trang của gói đã gồm chỉnh lý, biên mục và kiểm tra chất lượng chưa? "
            "Khối lượng trang được xác định bằng cách nào?", "du-tru")

    toc_do = [g.trang_moi_ngay for g in nc.goi_tuong_tu if g.trang_moi_ngay]
    can = q.so_trang / q.so_ngay
    if toc_do and can > max(toc_do):
        neu(True, "Tiến độ nhanh hơn mọi gói tương tự đang có",
            f"Cần {_so(can)} trang/ngày, gói nhanh nhất trước đây {_so(max(toc_do))} trang/ngày",
            "Phòng Kỹ thuật, bên mời thầu", f"Có thể quét và nhập {_so(can)} trang mỗi ngày trong {q.so_ngay} ngày không? "
            "Bên mời thầu có cho bàn giao từng đợt không?", "du-tru")

    if tong is None:
        neu(True, "Chưa lập được tổng dự trù", "Còn hạng mục chưa có báo giá dùng được", "Phòng Kinh doanh",
            "Xin thêm báo giá còn hạn cho hạng mục đang trống.", "du-tru")
    elif tong > q.gia_goi:
        neu(True, "Dự trù vượt giá gói thầu", f"Dự trù {_so(tong)} đồng, giá gói {_so(q.gia_goi)} đồng",
            "Phòng Kỹ thuật, Kế toán", "Hạng mục nào trong dự trù có thể giảm mà vẫn đạt yêu cầu?", "du-tru")

    cua_ben = [g for g in nc.goi_tuong_tu if g.ben_moi_thau == ben.ten]
    if len(cua_ben) >= SO_GOI_TOI_THIEU:
        ten, so = max(((t, n) for t, n, _ in theo_nha_thau(cua_ben)), key=lambda x: x[1])
        if so / len(cua_ben) >= TY_LE_TRUNG:
            neu(True, "Một nhà thầu trúng phần lớn gói của bên mời thầu",
                f"{ten} trúng {so} trong {len(cua_ben)} gói đã biết. Đây chưa phải dấu hiệu sai phạm",
                "Người phụ trách đấu thầu của công ty", "Hồ sơ mời thầu có yêu cầu nào hẹp hơn mức cần thiết, "
                "nên gửi câu hỏi làm rõ không?", "ben-moi-thau")
    if ben.ngay_thanh_toan is None or ben.tam_ung is None:
        neu(False, "Chưa rõ tạm ứng và thời gian thanh toán", "Không tìm thấy trong dữ liệu về bên mời thầu",
            "Nhà thầu từng làm với bên mời thầu, dự thảo hợp đồng", "Mức tạm ứng là bao nhiêu, "
            "sau nghiệm thu bao lâu thì được thanh toán?", "ben-moi-thau")

    for ten, ds in bao_gia.items():
        for d in ds:
            for v in d.vuong:
                neu(not any(x.chon for x in ds), f"{ten}: {v[0].lower() + v[1:]}",
                    f"{d.bao_gia.doi_tac}, {_so(d.bao_gia.don_gia)} đồng, "
                    + (f"báo giá đến {d.bao_gia.hieu_luc_den:%d/%m/%Y}" if d.bao_gia.hieu_luc_den else "không ghi hạn"),
                    d.bao_gia.doi_tac, "Nhờ xác nhận lại cấu hình, phạm vi, thuế và gia hạn báo giá đến sau ngày đóng thầu.",
                    "bao-gia")
        if len(ds) < SO_BAO_GIA_TOI_THIEU:
            neu(False, f"{ten}: mới có {len(ds)} báo giá", f"Nên có ít nhất {SO_BAO_GIA_TOI_THIEU} để so",
                "Phòng Kinh doanh", f"Xin thêm báo giá cho hạng mục “{ten}”.", "bao-gia")

    theo_may: dict[str, list[MayQuet]] = defaultdict(list)
    for m in may_quet or []:
        theo_may[m.may].append(m)
    for may, ds in theo_may.items():
        co = sorted((m for m in ds if m.cong_suat_to_ngay), key=lambda m: m.cong_suat_to_ngay)
        if co and co[0].cong_suat_to_ngay < co[-1].cong_suat_to_ngay * (1 - LECH_CONG_SUAT):
            neu(False, f"{may}: hai nơi bán ghi công suất khác nhau",
                "; ".join(f"{m.nha_ban} ghi {_so(m.cong_suat_to_ngay)} tờ/ngày" for m in (co[0], co[-1])),
                "Hãng sản xuất, nơi bán", f"Công suất quét mỗi ngày của {may} theo tài liệu của hãng là bao nhiêu?", "bao-gia")

    thieu = [g.ten for g in nc.goi_tuong_tu if not g.so_trang]
    if thieu:
        neu(False, f"{len(thieu)} gói tương tự thiếu số trang nên chưa so được đơn giá", ", ".join(thieu),
            "Trang công bố kết quả đấu thầu", "Khối lượng của gói này là bao nhiêu trang?", "du-tru")
    return sorted(kq, key=lambda n: not n.quan_trong)
