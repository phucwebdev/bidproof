"use server"

import { revalidatePath } from "next/cache"

import { ghi, thuDoi, type KetQuaGhi } from "@/lib/api"
import { dangSuaDoi } from "@/lib/data"
import type { DongDoi, SuaDoi } from "@/lib/types"

/** Thử một thay đổi trên bản hồ sơ mời thầu đang chọn. Giá trị do backend kiểm. */
export async function thuThayDoi(maGoi: string, sd: Partial<SuaDoi>): Promise<KetQuaGhi<DongDoi[]>> {
  if (typeof maGoi !== "string" || typeof sd !== "object" || sd === null) return { loi: "Dữ liệu gửi lên không hợp lệ" }
  return thuDoi(maGoi, await dangSuaDoi(), sd)
}

/** Ghi văn bản sửa đổi vào gói thầu (giữ nguyên bản gốc và ghi nhật ký). */
export async function luuSuaDoi(maGoi: string, sd: Partial<SuaDoi> & { so_van_ban?: string | null }): Promise<KetQuaGhi> {
  const kq = await ghi(`/api/goi/${encodeURIComponent(maGoi)}/sua-doi`, "PUT", sd)
  if (kq.loi !== null) return { loi: kq.loi }
  revalidatePath("/", "layout")
  return { loi: null, du_lieu: null }
}

/** Sửa thông tin chung của gói thầu (tên gói, bên mời thầu, lĩnh vực). */
export async function suaThongTinGoi(
  maGoi: string,
  info: { ten: string; ben_moi_thau: string; linh_vuc: string },
): Promise<KetQuaGhi> {
  const kq = await ghi(`/api/goi/${encodeURIComponent(maGoi)}/thong-tin`, "PUT", info)
  if (kq.loi !== null) return { loi: kq.loi }
  revalidatePath("/", "layout")
  return { loi: null, du_lieu: null }
}
