"use server"

import { revalidatePath } from "next/cache"

import { ghi, type KetQuaGhi } from "@/lib/api"

export interface KetQuaTrichAi {
  lan_goi_id: number
  nha_cung_cap: string
  mo_hinh: string
  thoi_gian_ms: number
  token_vao: number
  token_ra: number
  tong_dong: number
  so_khop_cau_goc: number
  so_can_xem: number
  so_giu_nguyen: number
  con_luot_hom_nay: number
}

export interface SuaNhapInput {
  loai: string
  nhom: string
  noi_dung: string
  trang: number
  cau_goc: string
  giay_to: string
  phong: string
  bat_buoc: boolean
}

export async function docLaiTep(tepId: number): Promise<KetQuaGhi> {
  const kq = await ghi(`/api/tep/${Number(tepId)}/doc-lai`, "POST")
  if (kq.loi !== null) return { loi: kq.loi }
  revalidatePath("/yeu-cau")
  return { loi: null, du_lieu: null }
}

export async function trichYeuCauAi(tepId: number): Promise<KetQuaGhi<KetQuaTrichAi>> {
  const kq = await ghi<KetQuaTrichAi>(`/api/tep/${Number(tepId)}/trich-yeu-cau`, "POST")
  if (kq.loi === null) revalidatePath("/yeu-cau/duyet-ai")
  return kq
}

export async function suaAiNhap(id: number, input: SuaNhapInput): Promise<KetQuaGhi<{ tim_thay_cau_goc: boolean }>> {
  const kq = await ghi<{ tim_thay_cau_goc: boolean }>(`/api/ai-nhap/${Number(id)}`, "PUT", input)
  if (kq.loi === null) revalidatePath("/yeu-cau/duyet-ai")
  return kq
}

export async function nhanAiNhap(id: number): Promise<KetQuaGhi<{ yeu_cau_ma: string }>> {
  const kq = await ghi<{ yeu_cau_ma: string }>(`/api/ai-nhap/${Number(id)}/nhan`, "POST")
  if (kq.loi === null) {
    revalidatePath("/", "layout")
    revalidatePath("/yeu-cau/duyet-ai")
  }
  return kq
}

export async function boAiNhap(id: number): Promise<KetQuaGhi> {
  const kq = await ghi(`/api/ai-nhap/${Number(id)}/bo`, "POST")
  if (kq.loi !== null) return { loi: kq.loi }
  revalidatePath("/yeu-cau/duyet-ai")
  return { loi: null, du_lieu: null }
}

export async function nhanNhanhAiNhap(
  maGoi: string,
  ids: number[],
): Promise<KetQuaGhi<{ da_nhan: number; yeu_cau_ma: string[]; bo_qua_chua_khop: number }>> {
  const kq = await ghi<{ da_nhan: number; yeu_cau_ma: string[]; bo_qua_chua_khop: number }>(
    `/api/goi/${encodeURIComponent(maGoi)}/ai-nhap/nhan-nhanh`,
    "POST",
    { ids },
  )
  if (kq.loi === null) {
    revalidatePath("/", "layout")
    revalidatePath("/yeu-cau/duyet-ai")
  }
  return kq
}
