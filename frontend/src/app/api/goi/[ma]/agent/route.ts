import { chuyenTiepTep } from "@/lib/chuyen-tiep"

export async function GET(request: Request, { params }: { params: Promise<{ ma: string }> }) {
  const { ma } = await params
  return chuyenTiepTep(`/api/goi/${encodeURIComponent(ma)}/agent`, request)
}

export async function POST(request: Request, { params }: { params: Promise<{ ma: string }> }) {
  const { ma } = await params
  return chuyenTiepTep(`/api/goi/${encodeURIComponent(ma)}/agent`, request)
}
