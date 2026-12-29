"use server"

import { revalidatePath } from "next/cache"

import { ghi } from "@/lib/api"

export interface NhanSuInput {
  ho_ten: string
  so_dinh_danh?: string | null
  vai_tro: string[]
  chung_chi_het_han?: string | null
}

export async function themNhanSu(input: NhanSuInput) {
  const kq = await ghi<{ id: number; canh_bao_trung: boolean }>("/api/nhan-su", "POST", input)
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}

export async function suaNhanSu(id: number, input: NhanSuInput) {
  const kq = await ghi(`/api/nhan-su/${Number(id)}`, "PUT", input)
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}

export async function xoaNhanSu(id: number) {
  const kq = await ghi(`/api/nhan-su/${Number(id)}`, "DELETE")
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}

export async function nhapNhanSuCsv(danh_sach: NhanSuInput[]) {
  const kq = await ghi<{
    da_them: number
    loi_dong: { dong: number; loi: string }[]
    canh_bao_trung: string[]
  }>("/api/nhan-su/nhap", "POST", { danh_sach })
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}
