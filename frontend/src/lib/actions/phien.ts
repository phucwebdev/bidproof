"use server"

import { cookies, headers } from "next/headers"
import { redirect } from "next/navigation"
import { revalidatePath } from "next/cache"

import { trangDau } from "@/config/nav"
import { COOKIE_GOI, COOKIE_PHIEN, ghi, layToi } from "@/lib/api"

type PhienMoi = { ma_phien: string; giay: number }

async function moPhien(p: PhienMoi): Promise<never> {
  const c = await cookies()
  // Render và Ingress nhận HTTPS rồi chuyển tiếp bằng HTTP, nên phải xem header này.
  const https = (await headers()).get("x-forwarded-proto")?.split(",")[0] === "https"
  c.set(COOKIE_PHIEN, p.ma_phien, { httpOnly: true, sameSite: "lax", secure: https, path: "/", maxAge: p.giay })
  c.delete(COOKIE_GOI)
  const t = await layToi()
  revalidatePath("/", "layout")
  redirect(trangDau(t))
}

export async function dangNhap(_: { loi: string } | null, f: FormData): Promise<{ loi: string }> {
  const kq = await ghi<PhienMoi>("/api/dang-nhap", "POST", {
    email: String(f.get("email") ?? ""),
    mat_khau: String(f.get("mat_khau") ?? ""),
  })
  if (kq.loi !== null) return { loi: kq.loi }
  return moPhien(kq.du_lieu)
}

export async function dangNhapMau(_: { loi: string } | null, id: number): Promise<{ loi: string }> {
  const kq = await ghi<PhienMoi>("/api/dang-nhap-mau", "POST", { id: Number(id) })
  if (kq.loi !== null) return { loi: kq.loi }
  return moPhien(kq.du_lieu)
}

export async function dangXuat() {
  await ghi("/api/dang-xuat", "POST")
  const c = await cookies()
  c.delete(COOKIE_PHIEN)
  c.delete(COOKIE_GOI)
  revalidatePath("/", "layout")
  redirect("/dang-nhap")
}
