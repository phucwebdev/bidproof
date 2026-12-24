import "server-only"

import { cache } from "react"
import { cookies, headers } from "next/headers"
import { redirect } from "next/navigation"

import { duocMo } from "@/config/nav"
import { COOKIE_GOI, layDuLieu, layNop, laySoi, layToi } from "@/lib/api"
import type { DuLieu } from "@/lib/types"

/** Văn bản sửa đổi đã nhận là bản có hiệu lực nên mặc định áp dụng, giống phần nộp và chuyển bước ở backend. */
export const dangSuaDoi = async () => (await cookies()).get("sua_doi")?.value !== "0"

/** Người đang đăng nhập. Chưa đăng nhập thì chuyển sang trang đăng nhập. */
export const toi = cache(layToi)

/** Dữ liệu gói đang mở, null khi chưa có gói nào xem được. Trong một request chỉ fetch một lần. */
export const duLieuHoacTrong = cache(async () => layDuLieu(await dangSuaDoi(), (await cookies()).get(COOKIE_GOI)?.value))

/** Kết quả soi gói đang mở, theo bản hồ sơ mời thầu đang chọn. Thanh bên và trang dùng chung một lần gọi. */
export const soiGoi = cache(async () => {
  const [d, t] = await Promise.all([duLieuHoacTrong(), toi()])
  return d && t.quyen.includes("xem_ca_ho_so") ? laySoi(d.goi.ma, d.sua_doi) : null
})

/** Các đầu giấy tờ của gói đang mở. */
export const nopGoi = cache(async () => {
  const d = await duLieuHoacTrong()
  return d && layNop(d.goi.ma)
})

/** Trang ngoài quyền thì chuyển đi. Backend vẫn lọc dữ liệu, đây chỉ để không mở ra một trang trống. */
export async function canMoTrang() {
  const [t, h] = await Promise.all([toi(), headers()])
  const duong = h.get("x-duong") ?? ""
  if (duong && !duocMo(duong, t)) redirect("/khong-du-quyen")
  return t
}

/** Cho các trang của một gói thầu: kiểm quyền mở trang, chưa có gói thì sang danh sách gói. */
export async function duLieu() {
  await canMoTrang()
  return (await duLieuHoacTrong()) ?? redirect("/goi-thau")
}

/** Gói có văn bản sửa đổi nào chưa. Gói mới thì không có, đừng hiện công tắc. */
export const coSuaDoi = (d: DuLieu) => Object.values(d.van_ban_sua_doi).some((v) => v !== null)
