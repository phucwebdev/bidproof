import "server-only"

import type { DanhSachTin, ThongKeTin } from "@/lib/tin-thau"
import type { DuLieu, GiayTo, HoiDap } from "@/lib/types"

// Backend Rust là nơi tính ngày, tiền và xếp người. Next.js chỉ hiển thị.
const API = process.env.BIDPROOF_API ?? "http://127.0.0.1:8000"

async function lay<T>(duong: string): Promise<T> {
  const r = await fetch(`${API}${duong}`, { cache: "no-store" })
  if (!r.ok) throw new Error(`API ${duong} trả về ${r.status}`)
  return r.json() as Promise<T>
}

export const layDuLieu = (suaDoi: boolean) => lay<DuLieu>(`/api/du-lieu${suaDoi ? "?sua_doi=true" : ""}`)
export const layHoiDap = () => lay<HoiDap[]>("/api/hoi-dap")

/** Kết quả ghi: `loi` là câu tiếng Việt backend trả về (trường `loi`), null khi ghi được. */
export type KetQuaGhi<T = null> = { loi: string; du_lieu?: undefined } | { loi: null; du_lieu: T }

async function ghi<T>(duong: string, method: "PUT" | "POST", body: unknown): Promise<KetQuaGhi<T>> {
  let r: Response
  try {
    r = await fetch(`${API}${duong}`, {
      method,
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
      cache: "no-store",
    })
  } catch {
    return { loi: "Không kết nối được máy chủ" }
  }
  if (r.ok) return { loi: null, du_lieu: (r.status === 204 ? null : await r.json()) as T }
  const loi = await r
    .json()
    .then((j: { loi?: unknown }) => (typeof j.loi === "string" ? j.loi : null))
    .catch(() => null)
  return { loi: loi ?? `Máy chủ trả lỗi ${r.status}` }
}

/** Khóa là `yc.ma` cho việc, `van_de + " " + hoi_ai` cho điểm cần xác minh (cùng `data-viec` của bản Jinja). */
export const datTrangThai = (maGoi: string, khoa: string, giaTri: string) =>
  ghi<null>(`/api/goi/${encodeURIComponent(maGoi)}/trang-thai`, "PUT", { khoa, gia_tri: giaTri })

export const themGiayTo = (g: { ten: string; loai: string; cua_ai: string; het_han: string | null }) =>
  ghi<GiayTo>("/api/giay-to", "POST", g)

// Tin thầu toàn quốc do backend thu từ RSS Báo Đấu thầu.
export const layTinThau = (truyVan: string) => lay<DanhSachTin>(`/api/tin-thau${truyVan ? `?${truyVan}` : ""}`)
export const layThongKeTinThau = () => lay<ThongKeTin>("/api/tin-thau/thong-ke")
