"use server"

import { revalidatePath } from "next/cache"
import { ghi, type KetQuaGhi } from "@/lib/api"

export interface ChayAgentInput {
  thong_bao: string
  ngon_ngu?: string
}

export async function chayAgent(ma: string, input: ChayAgentInput): Promise<KetQuaGhi<{ lan_chay_id: number; trang_thai: string }>> {
  const kq = await ghi<{ lan_chay_id: number; trang_thai: string }>(`/api/goi/${encodeURIComponent(ma)}/agent`, "POST", input)
  if (kq.loi === null) revalidatePath("/thay-doi")
  return kq
}

export async function xuLyDeXuat(id: number, hanh_dong: "nhan" | "bo"): Promise<KetQuaGhi<{ trang_thai: string }>> {
  const kq = await ghi<{ trang_thai: string }>(`/api/agent/de-xuat/${Number(id)}`, "PUT", { hanh_dong })
  if (kq.loi === null) revalidatePath("/thay-doi")
  return kq
}
