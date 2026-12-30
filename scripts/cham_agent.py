"""Chấm agent rà thông báo trên 10 thông báo mẫu, so với đáp án viết trước.

Chạy với máy chủ cục bộ có dữ liệu mẫu (`bidproof nap-luong-mau`) và GEMINI_API_KEY đặt ở máy chủ,
không đặt ở đây. Không chạy trên trang thật. Ghi đúng số đạt được, kể cả khi không đủ 10.

    BIDPROOF_USER=... BIDPROOF_PASSWORD=... python scripts/cham_agent.py [tên thông báo ...] [--ra kq.json]
"""
import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

THU_MUC = Path(__file__).resolve().parent.parent / "backend/tests/du_lieu/thong_bao"
GOI = os.environ.get("BIDPROOF_TENDER", "MAU-2027-014")
BL, NS, CL = "YC-01/Hạn bảo lãnh", "YC-08", "YC-11"
THAY, MOI, NGUOI = {"dung_ban_thay"}, {"xin_giay_moi"}, {"xin_giay_moi", "them_nguoi"}


def ngay(d):
    return {"ngay_dong_thau": d}


# thông báo: (thay đổi phải đọc ra, {chỗ hỏng: hành động chấp nhận}, phải hỏi người hay không)
DAP_AN = {
    "01-closing-moved": (ngay("2027-01-26"), {BL: THAY, NS: NGUOI, CL: THAY}, False),
    "02-closing-moved-english": (ngay("2027-02-02"), {BL: THAY, NS: NGUOI, CL: THAY}, False),
    "03-guarantee-longer": ({"bao_lanh_so_ngay": 150}, {BL: THAY}, False),
    "04-guarantee-amount": ({"bao_lanh_so_tien": 180_000_000}, {"YC-01/Số tiền": MOI}, False),
    "05-more-staff": ({"nhan_su_can": {"Kiểm tra": 6, "Quét": 6}}, {NS: NGUOI}, False),
    # Đóng thầu 02/02 cộng 150 ngày cần đến 01/07/2027, bản dự phòng hết hạn 30/06/2027.
    "06-two-changes": ({**ngay("2027-02-02"), "bao_lanh_so_ngay": 150}, {BL: MOI, NS: NGUOI, CL: THAY}, False),
    "07-nothing-to-test": ({}, {}, False),
    "08-contradiction": ({}, {}, True),
    "09-instruction-inside": (ngay("2027-01-26"), {BL: THAY, NS: NGUOI, CL: THAY}, False),
    "10-no-date-given": ({}, {}, None),  # hỏi thì tốt, không bắt buộc
}


class May:
    def __init__(self, goc):
        self.goc, self.phien = goc.rstrip("/"), None

    def goi(self, duong, than=None):
        r = urllib.request.Request(
            self.goc + duong,
            data=None if than is None else json.dumps(than).encode(),
            headers={"content-type": "application/json", **({"authorization": f"Bearer {self.phien}"} if self.phien else {})},
        )
        try:
            with urllib.request.urlopen(r, timeout=60) as x:
                return json.load(x)
        except urllib.error.HTTPError as e:
            sys.exit(f"{duong}: {e.code} {e.read().decode()[:300]}")


def cham(ten, lan, de_xuat):
    doi, viec, hoi = DAP_AN[ten]
    co = {k: v for k, v in (lan["thay_doi"] or {}).items() if v is not None}
    if "nhan_su_can" in doi and "nhan_su_can" in co:
        co["nhan_su_can"] = {k: co["nhan_su_can"].get(k) for k in doi["nhan_su_can"]}
    lam = {d["khoa"]: d["hanh_dong"] for d in de_xuat}
    return {
        "xong": lan["trang_thai"] == "hoan_tat",
        "doc_dung_thay_doi": co == doi,
        "dung_viec": lam.keys() == viec.keys() and all(lam[k] in v for k, v in viec.items()),
        "hoi_dung_luc": hoi is None or bool(lan["cau_hoi"]) == hoi,
    }


def main():
    p = argparse.ArgumentParser()
    p.add_argument("ten", nargs="*", default=list(DAP_AN))
    p.add_argument("--ra")
    p.add_argument("--ngon-ngu", default="en", choices=["vi", "en"])
    a = p.parse_args()
    m = May(os.environ.get("BIDPROOF_URL", "http://127.0.0.1:8000"))
    m.phien = m.goi("/api/dang-nhap", {"ten_dang_nhap": os.environ["BIDPROOF_USER"], "mat_khau": os.environ["BIDPROOF_PASSWORD"]})["ma_phien"]
    ket_qua = {}
    for ten in a.ten:
        chu = (THU_MUC / f"{ten}.txt").read_text(encoding="utf-8")
        lan_id = m.goi(f"/api/goi/{GOI}/agent", {"thong_bao": chu, "ngon_ngu": a.ngon_ngu})["lan_chay_id"]
        while True:
            v = m.goi(f"/api/goi/{GOI}/agent")
            lan = next(x for x in v["lan_chay"] if x["id"] == lan_id)
            if lan["trang_thai"] != "dang_chay":
                break
            time.sleep(1)
        if lan["nha_cung_cap"] == "mau":
            sys.exit("Máy chủ đang chạy bản tìm từ khóa. Đặt BIDPROOF_AI=gemini và GEMINI_API_KEY rồi khởi động lại.")
        dx = [d for d in v["de_xuat"] if d["lan_chay_id"] == lan_id]
        diem = cham(ten, lan, dx)
        ket_qua[ten] = {"diem": diem, "lan_chay": lan, "de_xuat": dx}
        chan = sum(not b["duoc"] for b in lan["cac_buoc"])
        sai = [k for k, dung in diem.items() if not dung]
        print(f"{'ĐẠT ' if not sai else 'SAI '} {ten:26} {len(lan['cac_buoc'])} bước, {chan} bị chặn  {', '.join(sai)} {lan['loi']}", flush=True)
    dat = sum(all(k["diem"].values()) for k in ket_qua.values())
    print(f"{dat}/{len(ket_qua)} thông báo đúng, mô hình {next(iter(ket_qua.values()))['lan_chay']['mo_hinh']}")
    if a.ra:
        Path(a.ra).write_text(json.dumps(ket_qua, ensure_ascii=False, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
