// Gom các mốc có ngày từ dữ liệu server trả về. Không tính hạn mới: hạn việc lấy nguyên `r.han`.

import { conNgay } from "@/lib/format"
import type { DuLieu, KetLuan } from "@/lib/types"

export const LOAI_MOC = ["Đóng thầu", "Việc", "Báo giá", "Giấy tờ", "Chứng chỉ"] as const
export type LoaiMoc = (typeof LOAI_MOC)[number]

export interface Moc {
  id: string
  ngay: string
  /** Số ngày còn lại tính ở server lúc render, âm nếu đã qua. */
  con: number
  loai: LoaiMoc
  tieuDe: string
  phu: string
  href: string
  ketLuan?: KetLuan
}

export function gomMoc(d: DuLieu, homNay = new Date()): Moc[] {
  const ds: Omit<Moc, "con">[] = []

  ds.push({
    id: "dong-thau",
    ngay: d.goi.ngay_dong_thau,
    loai: "Đóng thầu",
    tieuDe: "Hạn nộp hồ sơ dự thầu",
    phu: `${d.goi.ben_moi_thau} · Mã ${d.goi.ma}`,
    href: "/tong-quan",
  })

  for (const r of d.bang) {
    if (r.kq.ket_luan === "Đạt" || !r.han) continue
    ds.push({
      id: `viec-${r.yc.ma}`,
      ngay: r.han,
      loai: "Việc",
      tieuDe: r.yc.giay_to,
      phu: `${r.yc.nguoi} · ${r.yc.phong}`,
      href: "/viec",
      ketLuan: r.kq.ket_luan,
    })
  }

  for (const [hangMuc, ds_bg] of Object.entries(d.bao_gia)) {
    ds_bg.forEach(({ bao_gia, chon }, i) => {
      if (!bao_gia.hieu_luc_den) return
      ds.push({
        id: `bao-gia-${hangMuc}-${i}`,
        ngay: bao_gia.hieu_luc_den,
        loai: "Báo giá",
        tieuDe: `Hết hiệu lực báo giá: ${hangMuc}`,
        phu: chon ? `${bao_gia.doi_tac} · đang chọn` : bao_gia.doi_tac,
        href: "/bao-gia",
      })
    })
  }

  d.giay_to.forEach((g, i) => {
    if (!g.het_han) return
    ds.push({
      id: `giay-to-${i}`,
      ngay: g.het_han,
      loai: "Giấy tờ",
      tieuDe: `Hết hạn: ${g.ten}`,
      phu: g.cua_ai,
      href: "/kho",
    })
  })

  d.xep.nguoi.forEach(({ nguoi, xep_vao }, i) => {
    if (!nguoi.chung_chi_het_han) return
    ds.push({
      id: `chung-chi-${i}`,
      ngay: nguoi.chung_chi_het_han,
      loai: "Chứng chỉ",
      tieuDe: `Chứng chỉ hết hạn: ${nguoi.ho_ten}`,
      phu: xep_vao ?? "Chưa xếp vai trò",
      href: "/nhan-su",
    })
  })

  return ds
    .map((m) => ({ ...m, con: conNgay(m.ngay, homNay) }))
    .sort((a, b) => a.ngay.localeCompare(b.ngay) || LOAI_MOC.indexOf(a.loai) - LOAI_MOC.indexOf(b.loai))
}
