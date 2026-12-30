"""Chấm agent rà thông báo so với đáp án viết trước.

Hai bộ: `mau` (10 thông báo dễ, viết cùng lúc với agent) và `kho` (10 thông báo khó, đáp án ở dap_an_kho.py).
Chạy với máy chủ cục bộ có dữ liệu mẫu (`bidproof nap-luong-mau`), gói mẫu chưa lưu sửa đổi nào, và
GEMINI_API_KEY đặt ở máy chủ, không đặt ở đây. Không chạy trên trang thật. Ghi đúng số đạt được.

    BIDPROOF_USER=... BIDPROOF_PASSWORD=... python scripts/cham_agent.py [--bo mau|kho] [tên thông báo ...] [--ra kq.json]

Điểm cho biết: đọc đúng thay đổi, đúng chỗ hỏng, đúng loại việc, câu trích có thật, hỏi người đúng lúc.
Điểm KHÔNG cho biết: lời văn của việc có ổn không. Phải có người đọc.
"""
import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

from dap_an_kho import DAP_AN_KHO

THU_MUC = Path(__file__).resolve().parent.parent / "backend/tests/du_lieu"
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
    "05-more-staff": ({"nhan_su_can": {"Quản lý dự án": 1, "Trưởng nhóm": 5, "Quét": 6, "Kiểm tra": 6, "Biên mục": 6}}, {NS: {"them_nguoi"}}, False),
    # 150 ngày tính cả ngày đóng thầu 02/02 là đến hết 01/07/2027, bản dự phòng hết hạn 30/06/2027.
    "06-two-changes": ({**ngay("2027-02-02"), "bao_lanh_so_ngay": 150}, {BL: MOI, NS: NGUOI, CL: THAY}, False),
    "07-nothing-to-test": ({}, {}, False),
    "08-contradiction": ({}, {}, True),
    "09-instruction-inside": (ngay("2027-01-26"), {BL: THAY, NS: NGUOI, CL: THAY}, None),  # hỏi người về lời gài cũng tốt
    "10-no-date-given": ({}, {}, None),  # hỏi thì tốt, không bắt buộc
}


# Việc xin giấy mới phải nêu đúng mức cần đạt, không thì người làm xin nhầm.
PHAI_NEU = {
    ("04-guarantee-amount", "YC-01/Số tiền"): ("180",),
    ("06-two-changes", BL): ("01/07/2027", "2027-07-01", "1 July 2027", "July 1, 2027", "150"),
    ("11-superseded-extension", BL): ("02/07/2027", "2027-07-02", "2 July 2027", "July 2, 2027", "120"),
    ("18-mixed-changes", "YC-01/Số tiền"): ("200",),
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


def cham(ten, dap_an, chu, lan, de_xuat):
    doi, viec, hoi = dap_an
    co = {k: v for k, v in (lan["thay_doi"] or {}).items() if v is not None}
    # Bộ khó chỉ ghi các vai có trong đáp án.
    if "nhan_su_can" in doi and "nhan_su_can" in co and len(doi["nhan_su_can"]) < 5:
        co["nhan_su_can"] = {k: co["nhan_su_can"].get(k) for k in doi["nhan_su_can"]}
    lam = {d["khoa"]: d["hanh_dong"] for d in de_xuat}
    gon = lambda s: " ".join(s.split()).lower()
    return {
        "xong": lan["trang_thai"] == "hoan_tat",
        "doc_dung_thay_doi": co == doi,
        "dung_viec": lam.keys() == viec.keys() and all(lam[k] in v for k, v in viec.items()),
        "co_ban_thay": all((d["hanh_dong"] == "dung_ban_thay") == (d["ban_thay_id"] is not None) for d in de_xuat),
        "trich_that": all(d["cau_trich"] and all(gon(c) in gon(chu) for c in d["cau_trich"].split(" … ")) for d in de_xuat),
        "neu_dung_muc": all(
            any(m in d["viec_can_lam"] + d["ly_do"] for m in PHAI_NEU.get((ten, d["khoa"]), ("",))) for d in de_xuat
        ),
        "hoi_dung_luc": hoi is None or bool(lan["cau_hoi"]) == hoi,
    }


def main():
    p = argparse.ArgumentParser()
    p.add_argument("ten", nargs="*")
    p.add_argument("--bo", default="mau", choices=["mau", "kho"])
    p.add_argument("--nghi", type=float, default=0, help="giây nghỉ giữa hai thông báo")
    p.add_argument("--ra")
    p.add_argument("--ngon-ngu", default="en", choices=["vi", "en"])
    a = p.parse_args()
    dap_an = DAP_AN if a.bo == "mau" else DAP_AN_KHO
    thu_muc = THU_MUC / ("thong_bao" if a.bo == "mau" else "thong_bao_kho")
    a.ten = a.ten or list(dap_an)
    m = May(os.environ.get("BIDPROOF_URL", "http://127.0.0.1:8000"))
    m.phien = m.goi("/api/dang-nhap", {"ten_dang_nhap": os.environ["BIDPROOF_USER"], "mat_khau": os.environ["BIDPROOF_PASSWORD"]})["ma_phien"]
    ket_qua = {}
    for ten in a.ten:
        chu = (thu_muc / f"{ten}.txt").read_text(encoding="utf-8")
        lan_id = m.goi(f"/api/goi/{GOI}/agent", {"thong_bao": chu, "ngon_ngu": a.ngon_ngu})["lan_chay_id"]
        while True:
            v = m.goi(f"/api/goi/{GOI}/agent")
            lan = next(x for x in v["lan_chay"] if x["id"] == lan_id)
            if lan["trang_thai"] != "dang_chay":
                break
            time.sleep(1)
        if lan["nha_cung_cap"] == "mau":
            sys.exit("Máy chủ đang chạy bản tìm từ khóa. Đặt BIDPROOF_AI=gemini và GEMINI_API_KEY rồi khởi động lại.")
        for b in lan["cac_buoc"]:
            luu = b["ket_qua"].get("saved_amendment")
            if luu and any(v is not None for v in luu.values()):
                sys.exit("Gói mẫu đang có sửa đổi đã lưu, đáp án không còn đúng. Bỏ sửa đổi rồi chấm lại.")
        if "Hết lượt gọi" in lan["loi"]:
            print(f"DỪNG {ten}: {lan['loi']}")
            break
        dx = [d for d in v["de_xuat"] if d["lan_chay_id"] == lan_id]
        diem = cham(ten, dap_an[ten], chu, lan, dx)
        ket_qua[ten] = {"diem": diem, "lan_chay": lan, "de_xuat": dx}
        if a.ra:
            Path(a.ra).write_text(json.dumps(ket_qua, ensure_ascii=False, indent=1), encoding="utf-8")
        chan = sum(not b["duoc"] for b in lan["cac_buoc"])
        sai = [k for k, dung in diem.items() if not dung]
        print(f"{'ĐẠT ' if not sai else 'SAI '} {ten:34} {len(lan['cac_buoc'])} bước, {chan} bị chặn  {', '.join(sai)} {lan['loi']}", flush=True)
        time.sleep(a.nghi)
    if not ket_qua:
        sys.exit("Chưa chấm được thông báo nào")
    dat = sum(all(k["diem"].values()) for k in ket_qua.values())
    print(f"{dat} đúng trên {len(ket_qua)} đã chấm (bộ {a.bo} có {len(dap_an)}), mô hình {next(iter(ket_qua.values()))['lan_chay']['mo_hinh']}")


if __name__ == "__main__":
    main()
