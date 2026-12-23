import "server-only"

import { cache } from "react"
import { cookies } from "next/headers"

import { layDuLieu } from "@/lib/api"

export const dangSuaDoi = async () => (await cookies()).get("sua_doi")?.value === "1"

/** Dữ liệu gói thầu theo trạng thái văn bản sửa đổi hiện tại; gọi nhiều lần trong một request vẫn chỉ fetch một lần. */
export const duLieu = cache(async () => layDuLieu(await dangSuaDoi()))
