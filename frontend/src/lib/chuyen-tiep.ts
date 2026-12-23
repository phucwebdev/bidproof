import "server-only"

// Chuyển tiếp yêu cầu GET tới backend Rust. Next chỉ làm cầu nối, không xử lý dữ liệu.
const API = process.env.BIDPROOF_API ?? "http://127.0.0.1:8000"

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
