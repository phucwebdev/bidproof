"use server"

import { revalidatePath } from "next/cache"

import type { TrangThaiForm } from "@/lib/actions/quy-trinh"
import { ghi, type KetQuaGhi } from "@/lib/api"
import type { MaPhuongAn, VaiNhaThau } from "@/lib/types"

// Quyền và giá trị do backend kiểm. Ở đây chỉ chuyển dữ liệu biểu mẫu thành JSON.

const chu = (f: FormData, k: string) => String(f.get(k) ?? "").trim()
const goi = (ma: string) => `/api/goi/${encodeURIComponent(ma)}`

async function xong(kq: Promise<KetQuaGhi<unknown>>): Promise<KetQuaGhi> {
  const { loi } = await kq
  if (loi !== null) return { loi }
  revalidatePath("/", "layout")
  return { loi: null, du_lieu: null }
}
const veForm = async (kq: Promise<KetQuaGhi>): Promise<TrangThaiForm> => ({ loi: (await kq).loi, luc: Date.now() })

export async function danhDauNhaThau(ma: string, ten: string, vai: VaiNhaThau | null) {
  return xong(ghi(`${goi(ma)}/danh-dau`, "PUT", { ten, vai }))
}

export async function themLienHe(ma: string, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  const o = ["viec", "dau_moi", "dien_thoai", "email", "dia_chi", "nguon"]
  return veForm(xong(ghi(`${goi(ma)}/lien-he`, "POST", Object.fromEntries(o.map((k) => [k, chu(f, k)])))))
}

export async function xoaLienHe(ma: string, id: number) {
  return xong(ghi(`${goi(ma)}/lien-he/${Number(id)}`, "DELETE"))
}

export async function chonPhuongAn(ma: string, pa: MaPhuongAn) {
  return xong(ghi(`${goi(ma)}/phuong-an/${encodeURIComponent(pa)}/chon`, "PUT"))
}

/** Ô `viec` là các hạng mục được chọn; đơn giá của từng hạng mục nằm ở ô `gia:<hạng mục>`. */
export async function luuPhuongAn(ma: string, pa: MaPhuongAn, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  const so = (k: string) => {
    const s = chu(f, k).replace(/[.\s]/g, "")
    return s ? Number(s) : null
  }
  const viec = Object.fromEntries(f.getAll("viec").map((v) => [String(v), so(`gia:${v}`)]))
  if (Object.values(viec).some((g) => g !== null && !Number.isSafeInteger(g))) return { loi: "Đơn giá phải là số nguyên", luc: Date.now() }
  const tyLe = so("ty_le")
  if (tyLe !== null && !Number.isSafeInteger(tyLe)) return { loi: "Phần đối tác nhận phải là số nguyên", luc: Date.now() }
  return veForm(
    xong(
      ghi(`${goi(ma)}/phuong-an/${encodeURIComponent(pa)}`, "PUT", {
        doi_tac: chu(f, "doi_tac"),
        ty_le: tyLe,
        viec,
        hieu_luc_den: chu(f, "hieu_luc_den") || null,
      }),
    ),
  )
}
