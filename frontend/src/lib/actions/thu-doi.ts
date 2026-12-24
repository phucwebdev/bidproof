"use server"

import { thuDoi, type KetQuaGhi } from "@/lib/api"
import { dangSuaDoi } from "@/lib/data"
import type { DongDoi, SuaDoi } from "@/lib/types"

/** Thử một thay đổi trên bản hồ sơ mời thầu đang chọn. Giá trị do backend kiểm. */
export async function thuThayDoi(maGoi: string, sd: Partial<SuaDoi>): Promise<KetQuaGhi<DongDoi[]>> {
  if (typeof maGoi !== "string" || typeof sd !== "object" || sd === null) return { loi: "Dữ liệu gửi lên không hợp lệ" }
  return thuDoi(maGoi, await dangSuaDoi(), sd)
}
