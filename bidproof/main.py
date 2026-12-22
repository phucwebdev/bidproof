"""Năm trang của BidProof, hiện chạy trên một gói thầu giả."""
from pathlib import Path

from fastapi import FastAPI, Request
from fastapi.responses import RedirectResponse
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates

from bidproof.mo_hinh import HoSo, KetLuan, ap_dung_sua_doi
from bidproof.quy_tac.bao_lanh import ra_bao_lanh
from bidproof.quy_tac.doi_chieu import bang_yeu_cau
from bidproof.quy_tac.nhan_su import xep_nhan_su
from bidproof.vnpt import tao_dich_vu

GOC = Path(__file__).parent
app = FastAPI(title="BidProof")
app.mount("/static", StaticFiles(directory=GOC / "static"), name="static")
mau = Jinja2Templates(directory=GOC / "templates")
_, _, smartbot = tao_dich_vu()

TRANG = [("/kho", "Kho giấy tờ"), ("/yeu-cau", "Bảng yêu cầu"), ("/nhan-su", "Xếp nhân sự"),
         ("/viec", "Việc của tôi"), ("/ra-soat", "Rà soát")]


def _nap(sua_doi: bool):
    hs = HoSo.model_validate_json((GOC.parent / "du_lieu_mau" / "goi_mau.json").read_text(encoding="utf-8"))
    return hs, ap_dung_sua_doi(hs.goi, hs.sua_doi) if sua_doi else hs.goi


def _hien(request: Request, ten: str, sua_doi: bool, goi, **them):
    return mau.TemplateResponse(request, ten, {"trang": TRANG, "goi": goi, "sua_doi": sua_doi, **them})


@app.get("/")
def goc():
    return RedirectResponse("/yeu-cau")


@app.get("/kho")
def kho(request: Request, sua_doi: bool = False):
    hs, goi = _nap(sua_doi)
    return _hien(request, "kho.html", sua_doi, goi, giay_to=hs.giay_to)


@app.get("/yeu-cau")
def yeu_cau(request: Request, sua_doi: bool = False, hoi: str = ""):
    hs, goi = _nap(sua_doi)
    return _hien(request, "yeu_cau.html", sua_doi, goi, bang=bang_yeu_cau(goi, hs), hoi=hoi,
                 tra_loi=smartbot.hoi(hoi, goi.yeu_cau) if hoi else None)


@app.get("/nhan-su")
def nhan_su(request: Request, sua_doi: bool = False):
    hs, goi = _nap(sua_doi)
    return _hien(request, "nhan_su.html", sua_doi, goi,
                 xep=xep_nhan_su(hs.nhan_su, goi.nhan_su_can, goi.ngay_dong_thau))


@app.get("/viec")
def viec(request: Request, sua_doi: bool = False):
    hs, goi = _nap(sua_doi)
    return _hien(request, "viec.html", sua_doi, goi,
                 viec=[(y, k) for y, k in bang_yeu_cau(goi, hs) if k.ket_luan != KetLuan.DAT])


@app.get("/ra-soat")
def ra_soat(request: Request, sua_doi: bool = False):
    hs, goi = _nap(sua_doi)
    kq = ra_bao_lanh(hs.bao_lanh, goi)
    return _hien(request, "ra_soat.html", sua_doi, goi, kq=kq,
                 con_lai=sum(k.ket_luan != KetLuan.DAT for k in kq))
