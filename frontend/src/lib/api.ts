import "server-only"

import type { DuLieu, HoiDap } from "@/lib/types"

// Backend Rust là nơi tính ngày, tiền và xếp người. Next.js chỉ hiển thị.
const API = process.env.BIDPROOF_API ?? "http://127.0.0.1:8000"

async function lay<T>(duong: string): Promise<T> {
  const r = await fetch(`${API}${duong}`, { cache: "no-store" })
  if (!r.ok) throw new Error(`API ${duong} trả về ${r.status}`)
  return r.json() as Promise<T>
}

export const layDuLieu = (suaDoi: boolean) => lay<DuLieu>(`/api/du-lieu${suaDoi ? "?sua_doi=true" : ""}`)
export const layHoiDap = () => lay<HoiDap[]>("/api/hoi-dap")
