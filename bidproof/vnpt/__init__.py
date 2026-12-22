import os

from bidproof.vnpt.mau import EKYCMau, SmartBotMau, SmartReaderMau


def tao_dich_vu():
    """Trả về (SmartReader, eKYC, SmartBot) theo biến BIDPROOF_VNPT."""
    che_do = os.getenv("BIDPROOF_VNPT", "mau")
    if che_do == "mau":
        return SmartReaderMau(), EKYCMau(), SmartBotMau()
    raise NotImplementedError(
        f"BIDPROOF_VNPT={che_do}: phần gọi API VNPT thật chưa được viết, xem docs/viec-can-lam.md")
