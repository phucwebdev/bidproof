"""Kiểu dữ liệu dùng chung. Trường nào có thể đọc thiếu thì để None, không đoán."""
from datetime import date
from enum import StrEnum

from pydantic import BaseModel


class KetLuan(StrEnum):
    DAT = "Đạt"
    THIEU = "Thiếu"
    CAN_NGUOI_XEM = "Cần người xem"
    CHUA_KIEM_DUOC = "Chưa kiểm được"


class GiayTo(BaseModel):
    ten: str
    loai: str = ""
    cua_ai: str
    het_han: date | None = None
    ghi_chu: str = ""
    da_xem: bool = False  # nhân viên đã đọc và xác nhận


class NhanSu(BaseModel):
    ho_ten: str
    so_dinh_danh: str | None = None
    vai_tro: list[str]
    chung_chi_het_han: date | None = None


class ThuBaoLanh(BaseModel):
    ben_thu_huong: str | None = None
    so_tien: int | None = None
    ngay_hieu_luc: date | None = None
    ngay_het_han: date | None = None


class YeuCau(BaseModel):
    ma: str
    loai: str  # "bao_lanh", "nhan_su", "han" (chỉ xét hạn giấy tờ) hoặc "khac"
    nhom: str = ""
    noi_dung: str
    trang: int
    phong: str
    nguoi: str = ""
    giay_to: str = ""
    truoc_dong_thau: int = 7  # việc phải xong trước ngày đóng thầu bao nhiêu ngày
    trang_thai: str = "Chưa làm"


class GoiThau(BaseModel):
    ten: str
    ma: str = ""
    ben_moi_thau: str
    ngay_dong_thau: date
    bao_lanh_so_ngay: int
    bao_lanh_so_tien: int
    nhan_su_can: dict[str, int]
    yeu_cau: list[YeuCau]


class SuaDoi(BaseModel):
    """Văn bản sửa đổi hồ sơ mời thầu. Trường None nghĩa là không đổi."""
    ngay_dong_thau: date | None = None
    bao_lanh_so_ngay: int | None = None
    bao_lanh_so_tien: int | None = None
    nhan_su_can: dict[str, int] | None = None


class HoSo(BaseModel):
    goi: GoiThau
    sua_doi: SuaDoi
    giay_to: list[GiayTo]
    nhan_su: list[NhanSu]
    bao_lanh: ThuBaoLanh


class KetQua(BaseModel):
    muc: str
    ket_luan: KetLuan
    ly_do: str
    trong_ho_so: str = ""
    phai_la: str = ""


def ap_dung_sua_doi(goi: GoiThau, sua_doi: SuaDoi) -> GoiThau:
    return goi.model_copy(update=sua_doi.model_dump(exclude_none=True))
