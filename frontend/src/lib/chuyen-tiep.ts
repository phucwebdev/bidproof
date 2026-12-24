import "server-only"

import { dauPhien } from "@/lib/api"
import { API } from "@/lib/may-chu"

// Chuyển tiếp yêu cầu GET tới backend Rust. Next chỉ làm cầu nối, không xử lý dữ liệu.

export async function chuyenTiepJson(duong: string, request: Request) {
  const { search } = new URL(request.url)
  let r: Response
  try {
    r = await fetch(`${API}${duong}${search}`, { cache: "no-store", signal: request.signal })
  } catch {
    return Response.json({ loi: "Không kết nối được máy chủ" }, { status: 502 })
  }
  return new Response(r.body, {
    status: r.status,
    headers: { "content-type": r.headers.get("content-type") ?? "application/json", "cache-control": "no-store" },
  })
}

export const API_GOC = API

/** Chuyển tiếp tệp theo dòng, không giữ cả tệp trong bộ nhớ của Next. Kèm phiên của người đang đăng nhập. */
export async function chuyenTiepTep(duong: string, request: Request) {
  const gui = request.method === "POST"
  let r: Response
  try {
    r = await fetch(`${API}${duong}`, {
      method: request.method,
      headers: { ...(await dauPhien()), ...(gui ? { "content-type": "application/octet-stream" } : {}) },
      body: gui ? request.body : undefined,
      cache: "no-store",
      signal: request.signal,
      // Node bắt buộc khi thân yêu cầu là một dòng dữ liệu.
      ...(gui ? { duplex: "half" } : {}),
    })
  } catch {
    return Response.json({ loi: "Không kết nối được máy chủ" }, { status: 502 })
  }
  const headers = new Headers({ "cache-control": "private, no-store", "x-content-type-options": "nosniff" })
  for (const k of ["content-type", "content-disposition"]) {
    const v = r.headers.get(k)
    if (v) headers.set(k, v)
  }
  return new Response(r.body, { status: r.status, headers })
}
