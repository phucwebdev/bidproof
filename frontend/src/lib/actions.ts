"use server"

import { revalidatePath } from "next/cache"

import { datTrangThai, themGiayTo, type KetQuaGhi } from "@/lib/api"
import type { GiayTo } from "@/lib/types"

// Server Actions là cửa ghi duy nhất từ trình duyệt; BIDPROOF_API chỉ có ở máy chủ Next.
// Kiểm tra độ dài, giá trị hợp lệ để ở backend; ở đây chỉ chặn kiểu sai.

export async function luuTrangThai(maGoi: string, khoa: string, giaTri: string): Promise<KetQuaGhi> {
  if (typeof maGoi !== "string" || typeof khoa !== "string" || typeof giaTri !== "string")
    return { loi: "Dữ liệu gửi lên không hợp lệ" }
  const kq = await datTrangThai(maGoi, khoa, giaTri)
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}

export async function luuGiayTo(g: {
  ten: string
  loai: string
  cua_ai: string
  het_han: string
}): Promise<KetQuaGhi<GiayTo>> {
  const chu = (v: unknown) => (typeof v === "string" ? v : "")
  const kq = await themGiayTo({
    ten: chu(g?.ten),
    loai: chu(g?.loai),
    cua_ai: chu(g?.cua_ai),
    het_han: chu(g?.het_han).trim() || null,
  })
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}
