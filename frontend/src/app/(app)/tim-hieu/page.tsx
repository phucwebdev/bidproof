import { redirect } from "next/navigation"

import { TIM_HIEU, moDuoc } from "@/config/nav"
import { canMoTrang } from "@/lib/data"

/** Mở tab đầu tiên người này xem được. */
export default async function TimHieuPage() {
  const t = await canMoTrang()
  redirect(TIM_HIEU.find((x) => moDuoc(x, t))?.href ?? "/khong-du-quyen")
}
