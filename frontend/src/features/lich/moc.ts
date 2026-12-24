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
  href: string
  ketLuan?: KetLuan
}

export function gomMoc(d: DuLieu, homNay = new Date()): Moc[] {
  const ds: Omit<Moc, "con">[] = []

  ds.push({
    id: "dong-thau",
    ngay: d.goi.ngay_dong_thau,
    loai: "Đóng thầu",
    tieuDe: "Nộp hồ sơ",
    href: "/soi-ho-so",
  })

  for (const r of d.bang) {
    if (r.kq.ket_luan === "Đạt" || !r.han) continue
    ds.push({
      id: `viec-${r.yc.ma}`,
      ngay: r.han,
      loai: "Việc",
      tieuDe: r.yc.giay_to,
      href: "/viec",
      ketLuan: r.kq.ket_luan,
    })
  }

  for (const [hangMuc, ds_bg] of Object.entries(d.bao_gia)) {
    ds_bg.forEach(({ bao_gia }, i) => {
      if (!bao_gia.hieu_luc_den) return
      ds.push({
        id: `bao-gia-${hangMuc}-${i}`,
        ngay: bao_gia.hieu_luc_den,
        loai: "Báo giá",
        tieuDe: `${hangMuc}, ${bao_gia.doi_tac}`,
        href: "/tim-hieu/doi-tac?xem=bao-gia",
      })
    })
  }

  d.giay_to.forEach((g, i) => {
    if (!g.het_han) return
    ds.push({
      id: `giay-to-${i}`,
      ngay: g.het_han,
      loai: "Giấy tờ",
      tieuDe: `${g.ten} hết hạn`,
      href: "/kho",
    })
  })

  d.xep.nguoi.forEach(({ nguoi }, i) => {
    if (!nguoi.chung_chi_het_han) return
    ds.push({
      id: `chung-chi-${i}`,
      ngay: nguoi.chung_chi_het_han,
      loai: "Chứng chỉ",
      tieuDe: nguoi.ho_ten,
      href: "/nhan-su",
    })
  })

  return ds
    .map((m) => ({ ...m, con: conNgay(m.ngay, homNay) }))
    .sort((a, b) => a.ngay.localeCompare(b.ngay) || LOAI_MOC.indexOf(a.loai) - LOAI_MOC.indexOf(b.loai))
}
