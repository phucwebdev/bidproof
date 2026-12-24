import { chuyenTiepTep } from "@/lib/chuyen-tiep"

type Duong = { params: Promise<{ id: string }> }

/** Mở tệp của một bản dự phòng. */
export async function GET(request: Request, { params }: Duong) {
  return chuyenTiepTep(`/api/thu-vien/${encodeURIComponent((await params).id)}/tep`, request)
}

/** Tải hoặc thay tệp: thân là chính tệp, tên ở `?ten=`. */
export async function POST(request: Request, { params }: Duong) {
  const ten = new URL(request.url).searchParams.get("ten") ?? ""
  return chuyenTiepTep(`/api/thu-vien/${encodeURIComponent((await params).id)}/tep?ten=${encodeURIComponent(ten)}`, request)
}
