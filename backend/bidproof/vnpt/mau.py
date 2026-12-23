"""Bản mẫu, không gọi mạng. Dùng để làm giao diện khi chưa có tài khoản API."""
import re

from bidproof.mo_hinh import YeuCau
from bidproof.vnpt.giao_dien import CanCuoc, TraLoi, TrangChu


class SmartReaderMau:
    def doc_chu(self, tep: bytes) -> list[TrangChu]:
        return [TrangChu(trang=1, chu="Chữ mẫu, không phải kết quả đọc tệp.")]


class EKYCMau:
    def doc_can_cuoc(self, anh: bytes) -> CanCuoc:
        return CanCuoc(ho_ten="Nguyễn Văn Mẫu", ngay_sinh="01/01/1990", so_dinh_danh="MAU-000")


class SmartBotMau:
    """Tìm dòng yêu cầu có nhiều chữ trùng với câu hỏi nhất. Không phải mô hình ngôn ngữ."""

    def hoi(self, cau_hoi: str, yeu_cau: list[YeuCau]) -> TraLoi:
        tu = set(re.findall(r"\w{3,}", cau_hoi.lower()))
        diem = [(len(tu & set(re.findall(r"\w{3,}", y.noi_dung.lower()))), y) for y in yeu_cau]
        cao, dong = max(diem, key=lambda d: d[0], default=(0, None))
        if dong is None or cao < 2:
            return TraLoi(noi_dung="Không tìm thấy trong bảng yêu cầu.", trang=[])
        return TraLoi(noi_dung=dong.noi_dung, trang=[dong.trang])
