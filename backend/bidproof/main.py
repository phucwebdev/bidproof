"""Các trang của BidProof, hiện chạy trên một gói thầu giả."""
from collections import Counter
from datetime import timedelta
from pathlib import Path

from fastapi import FastAPI, Request
from fastapi.responses import RedirectResponse
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates

from bidproof.mo_hinh import HoSo, KetLuan, ap_dung_sua_doi
from bidproof.quy_tac import nghien_cuu as qt_nc
from bidproof.quy_tac.bao_lanh import ra_bao_lanh
from bidproof.quy_tac.doi_chieu import bang_yeu_cau
from bidproof.quy_tac.nhan_su import xep_nhan_su
from bidproof.vnpt import tao_dich_vu

GOC = Path(__file__).parent
app = FastAPI(title="BidProof")
app.mount("/static", StaticFiles(directory=GOC / "static"), name="static")
mau = Jinja2Templates(directory=GOC / "templates")
mau.env.filters["ngay"] = lambda d: d.strftime("%d/%m/%Y") if d else ""
mau.env.globals.update(
    KetLuan=KetLuan,
    lop={KetLuan.DAT: "dat", KetLuan.THIEU: "thieu", KetLuan.CAN_NGUOI_XEM: "xem", KetLuan.CHUA_KIEM_DUOC: "chua"})
mau.env.filters["so"] = lambda n: f"{round(n):,}".replace(",", ".")
mau.env.filters["ty"] = lambda n: f"{n / 1e9:,.2f}".translate(str.maketrans(",.", ".,")) + " tỷ"
mau.env.filters["pt"] = lambda x: f"{x * 100:.1f}%".replace(".", ",")
_, _, smartbot = tao_dich_vu()

CAU_HOI_MAU = ["Nhân sự cần chứng chỉ gì?", "Bảo lãnh dự thầu yêu cầu những gì?", "Có được nộp hồ sơ bản giấy không?"]


def nap_ho_so() -> HoSo:
    return HoSo.model_validate_json((GOC.parent / "du_lieu_mau" / "goi_mau.json").read_text(encoding="utf-8"))


def nap_nghien_cuu() -> qt_nc.NghienCuu:
    return qt_nc.NghienCuu.model_validate_json(
        (GOC.parent / "du_lieu_mau" / "nghien_cuu_mau.json").read_text(encoding="utf-8"))


def nap_cong_khai() -> qt_nc.CongKhai:
    return qt_nc.CongKhai.model_validate_json(
        (GOC.parent / "du_lieu_cong_khai" / "so_hoa.json").read_text(encoding="utf-8"))


def _nghien_cuu(ngay_dong_thau) -> dict:
    nc, cong_khai = nap_nghien_cuu(), nap_cong_khai()
    bao_gia = qt_nc.so_bao_gia(nc, ngay_dong_thau)
    du_tru = qt_nc.lap_du_tru(nc, bao_gia)
    tong = qt_nc.tong_du_tru(nc, du_tru)
    cua_ben = [g for g in nc.goi_tuong_tu if g.ben_moi_thau == nc.ben_moi_thau.ten]
    return {"nc": nc, "ck": cong_khai, "bao_gia": bao_gia, "du_tru": du_tru, "tong": tong, "cua_ben": cua_ben,
            "giua": qt_nc.don_gia_giua(nc.goi_tuong_tu),
            "nha_thau_ben": qt_nc.theo_nha_thau(cua_ben), "nghi_van": qt_nc.tim_nghi_van(nc, bao_gia, tong, cong_khai.may_quet)}


def _hien(request: Request, ten: str, sua_doi: bool, **them):
    hs = nap_ho_so()
    goi = ap_dung_sua_doi(hs.goi, hs.sua_doi) if sua_doi else hs.goi
    goc = {yc.ma: k for yc, k in bang_yeu_cau(hs.goi, hs)}
    bang = [{"yc": yc, "kq": k, "han": goi.ngay_dong_thau - timedelta(days=yc.truoc_dong_thau),
             "doi": k.ket_luan != goc[yc.ma].ket_luan or k.ly_do != goc[yc.ma].ly_do}
            for yc, k in bang_yeu_cau(goi, hs)]
    ra_soat = ra_bao_lanh(hs.bao_lanh, goi)
    return mau.TemplateResponse(request, ten, {
        "hs": hs, "goi": goi, "sua_doi": sua_doi, "bang": bang,
        "dem": Counter(d["kq"].ket_luan for d in bang),
        "viec": [d for d in bang if d["kq"].ket_luan != KetLuan.DAT],
        "ra_soat": ra_soat, "loi_ra_soat": sum(k.ket_luan != KetLuan.DAT for k in ra_soat),
        "xep": xep_nhan_su(hs.nhan_su, goi.nhan_su_can, goi.ngay_dong_thau),
        **_nghien_cuu(goi.ngay_dong_thau), **them})


@app.get("/")
def goc():
    return RedirectResponse("/thi-truong")


@app.get("/yeu-cau")
def yeu_cau(request: Request, sua_doi: bool = False):
    yeu_cau_goi = nap_ho_so().goi.yeu_cau
    hoi_dap = [(c, smartbot.hoi(c, yeu_cau_goi)) for c in CAU_HOI_MAU]
    return _hien(request, "yeu_cau.html", sua_doi, hoi_dap=hoi_dap)


@app.get("/nhan-su")
def nhan_su(request: Request, sua_doi: bool = False):
    return _hien(request, "nhan_su.html", sua_doi)


@app.get("/viec")
def viec(request: Request, sua_doi: bool = False):
    return _hien(request, "viec.html", sua_doi)


@app.get("/ra-soat")
def ra_soat(request: Request, sua_doi: bool = False):
    return _hien(request, "ra_soat.html", sua_doi)


@app.get("/kho")
def kho(request: Request, sua_doi: bool = False):
    return _hien(request, "kho.html", sua_doi)


@app.get("/thi-truong")
def thi_truong(request: Request, sua_doi: bool = False):
    return _hien(request, "thi_truong.html", sua_doi)


@app.get("/ben-moi-thau")
def ben_moi_thau(request: Request, sua_doi: bool = False):
    return _hien(request, "ben_moi_thau.html", sua_doi)


@app.get("/du-tru")
def du_tru(request: Request, sua_doi: bool = False):
    return _hien(request, "du_tru.html", sua_doi)


@app.get("/bao-gia")
def bao_gia(request: Request, sua_doi: bool = False):
    return _hien(request, "bao_gia.html", sua_doi)


@app.get("/xac-minh")
def xac_minh(request: Request, sua_doi: bool = False):
    return _hien(request, "xac_minh.html", sua_doi)


# ---- API JSON cho giao diện Next.js (web/). Số liệu vẫn tính bằng quy tắc ở trên. ----

def _goi(g: qt_nc.GoiTuongTu) -> dict:
    return {**g.model_dump(mode="json"), "don_gia": g.don_gia, "trang_moi_ngay": g.trang_moi_ngay, "giam_gia": g.giam_gia}

def _du_lieu(sua_doi: bool) -> dict:
    hs = nap_ho_so()
    goi = ap_dung_sua_doi(hs.goi, hs.sua_doi) if sua_doi else hs.goi
    goc = {yc.ma: k for yc, k in bang_yeu_cau(hs.goi, hs)}
    bang = [{"yc": yc.model_dump(mode="json"), "kq": k.model_dump(mode="json"),
             "han": (goi.ngay_dong_thau - timedelta(days=yc.truoc_dong_thau)).isoformat(),
             "doi": k.ket_luan != goc[yc.ma].ket_luan or k.ly_do != goc[yc.ma].ly_do}
            for yc, k in bang_yeu_cau(goi, hs)]
    dem = Counter(d["kq"]["ket_luan"] for d in bang)
    ra_soat = ra_bao_lanh(hs.bao_lanh, goi)
    xep = xep_nhan_su(hs.nhan_su, goi.nhan_su_can, goi.ngay_dong_thau)
    nc = _nghien_cuu(goi.ngay_dong_thau)
    return {
        "sua_doi": sua_doi,
        "goi": goi.model_dump(mode="json"),
        "ngay_dong_thau_goc": hs.goi.ngay_dong_thau.isoformat(),
        "van_ban_sua_doi": hs.sua_doi.model_dump(mode="json"),
        "giay_to": [g.model_dump(mode="json") for g in hs.giay_to],
        "bao_lanh": hs.bao_lanh.model_dump(mode="json"),
        "bang": bang,
        "dem": {k.value: dem.get(k.value, 0) for k in KetLuan},
        "ra_soat": [k.model_dump(mode="json") for k in ra_soat],
        "xep": {"ket_luan": xep.ket_luan.value, "tong_thieu": xep.tong_thieu,
                "dong": [{**d.model_dump(mode="json"), "thieu": d.thieu} for d in xep.dong],
                "nguoi": [d.model_dump(mode="json") for d in xep.nguoi]},
        "nc": {**nc["nc"].model_dump(mode="json"), "goi_tuong_tu": [_goi(g) for g in nc["nc"].goi_tuong_tu]},
        "ck": {**nc["ck"].model_dump(mode="json"),
               "goi_tuong_tu": [{**g.model_dump(mode="json"), "giam_gia": g.giam_gia} for g in nc["ck"].goi_tuong_tu],
               "don_gia_trang": [{**d.model_dump(mode="json"), "dong_moi_trang": d.dong_moi_trang}
                                 for d in nc["ck"].don_gia_trang]},
        "bao_gia": {t: [{**d.model_dump(mode="json"),
                         "bao_gia": {**d.bao_gia.model_dump(mode="json"), "gia_gom_thue": d.bao_gia.gia_gom_thue}}
                        for d in ds] for t, ds in nc["bao_gia"].items()},
        "du_tru": [d.model_dump(mode="json") for d in nc["du_tru"]],
        "tong": nc["tong"],
        "giua": nc["giua"],
        "cua_ben": [_goi(g) for g in nc["cua_ben"]],
        "nha_thau_ben": [{"ten": t, "so_goi": s, "tien": v} for t, s, v in nc["nha_thau_ben"]],
        "nghi_van": [n.model_dump(mode="json") for n in nc["nghi_van"]],
    }

@app.get("/api/du-lieu")
def api_du_lieu(sua_doi: bool = False):
    return _du_lieu(sua_doi)

@app.get("/api/hoi-dap")
def api_hoi_dap():
    yeu_cau_goi = nap_ho_so().goi.yeu_cau
    return [{"cau_hoi": c, **smartbot.hoi(c, yeu_cau_goi).model_dump(mode="json")} for c in CAU_HOI_MAU]
