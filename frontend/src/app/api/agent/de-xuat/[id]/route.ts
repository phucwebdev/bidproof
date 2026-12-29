import { chuyenTiepTep } from "@/lib/chuyen-tiep"

export async function PUT(request: Request, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params
  return chuyenTiepTep(`/api/agent/de-xuat/${encodeURIComponent(id)}`, request)
}
