import { chuyenTiepJson } from "@/lib/chuyen-tiep"

export const dynamic = "force-dynamic"

export function GET(request: Request) {
  return chuyenTiepJson("/api/tin-thau/thong-ke", request)
}
