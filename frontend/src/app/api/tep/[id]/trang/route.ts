import { chuyenTiepTep } from "@/lib/chuyen-tiep"

/** Trả chữ từng trang từ bảng tep_trang (kèm kiểm quyền gói ở backend). */
export async function GET(request: Request, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params
  const { search } = new URL(request.url)
  return chuyenTiepTep(`/api/tep/${encodeURIComponent(id)}/trang${search}`, request)
}
