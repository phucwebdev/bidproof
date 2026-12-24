import { chuyenTiepTep } from "@/lib/chuyen-tiep"

/** Mở tệp gốc đã nộp. */
export async function GET(request: Request, { params }: { params: Promise<{ id: string }> }) {
  return chuyenTiepTep(`/api/tep/${encodeURIComponent((await params).id)}`, request)
}
