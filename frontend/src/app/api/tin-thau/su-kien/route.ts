import { API_GOC } from "@/lib/chuyen-tiep"

export const dynamic = "force-dynamic"
export const runtime = "nodejs"

/** Stream SSE từ backend nguyên vẹn; client ngắt thì `request.signal` hủy luôn kết nối lên backend. */
export async function GET(request: Request) {
  let upstream: Response
  try {
    upstream = await fetch(`${API_GOC}/api/tin-thau/su-kien`, {
      cache: "no-store",
      signal: request.signal,
      headers: { accept: "text/event-stream" },
    })
  } catch {
    return new Response("Không kết nối được máy chủ", { status: 502 })
  }
  if (!upstream.ok || !upstream.body) return new Response(null, { status: upstream.status || 502 })
  return new Response(upstream.body, {
    headers: {
      "content-type": "text/event-stream; charset=utf-8",
      "cache-control": "no-cache, no-transform",
      connection: "keep-alive",
      "x-accel-buffering": "no",
    },
  })
}
