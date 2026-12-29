import { chuyenTiepTep } from "@/lib/chuyen-tiep"

/** Tải lên hoặc liệt kê tệp hồ sơ mời thầu của gói. */
export async function GET(request: Request, { params }: { params: Promise<{ ma: string }> }) {
  const { ma } = await params
  return chuyenTiepTep(`/api/goi/${encodeURIComponent(ma)}/tep`, request)
}

export async function POST(request: Request, { params }: { params: Promise<{ ma: string }> }) {
  const { ma } = await params
  const { search } = new URL(request.url)
  return chuyenTiepTep(`/api/goi/${encodeURIComponent(ma)}/tep${search}`, request)
}
