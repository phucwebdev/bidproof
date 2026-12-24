import { chuyenTiepTep } from "@/lib/chuyen-tiep"

/** Nộp tệp cho một yêu cầu: thân là chính tệp, tên ở `?ten=`. Backend kiểm quyền, loại và dung lượng. */
export async function POST(request: Request, { params }: { params: Promise<{ ma: string; yc: string }> }) {
  const { ma, yc } = await params
  const ten = new URL(request.url).searchParams.get("ten") ?? ""
  return chuyenTiepTep(`/api/goi/${encodeURIComponent(ma)}/yeu-cau/${encodeURIComponent(yc)}/tep?ten=${encodeURIComponent(ten)}`, request)
}
