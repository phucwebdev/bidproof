"""Khung cho ba dịch vụ VNPT AI. Phần còn lại của phần mềm chỉ gọi qua các lớp này,
nên đổi giữa dữ liệu mẫu và API thật không phải sửa trang hay quy tắc."""
from typing import Protocol

from pydantic import BaseModel

from bidproof.mo_hinh import YeuCau


class TrangChu(BaseModel):
    trang: int
    chu: str


class CanCuoc(BaseModel):
    """Chỉ giữ ba trường cần cho xếp nhân sự. Không lưu ảnh căn cước."""
    ho_ten: str | None = None
    ngay_sinh: str | None = None
    so_dinh_danh: str | None = None


class TraLoi(BaseModel):
    noi_dung: str
    trang: list[int]  # rỗng nghĩa là không có nguồn, giao diện không hiện như câu trả lời


class SmartReader(Protocol):
    def doc_chu(self, tep: bytes) -> list[TrangChu]: ...


class EKYC(Protocol):
    def doc_can_cuoc(self, anh: bytes) -> CanCuoc: ...


class SmartBot(Protocol):
    def hoi(self, cau_hoi: str, yeu_cau: list[YeuCau]) -> TraLoi: ...
