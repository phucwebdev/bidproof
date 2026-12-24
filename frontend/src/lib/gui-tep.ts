const TOI_DA = 20 * 1024 * 1024

/** Kiểm nhanh ở trình duyệt để báo sớm; backend vẫn kiểm lại nội dung. Trả câu lỗi, hoặc null. */
export function loiTep(f: File) {
  if (!/\.(pdf|docx)$/i.test(f.name)) return "Chỉ nhận tệp PDF hoặc DOCX"
  return f.size > TOI_DA ? "Tệp lớn hơn 20 MB" : null
}

/** Gửi tệp tới một đường nhận tệp. Trả câu lỗi, hoặc null khi xong. */
export async function guiTep(duong: string, f: File): Promise<string | null> {
  const loi = loiTep(f)
  if (loi) return loi
  try {
    const r = await fetch(`${duong}?ten=${encodeURIComponent(f.name)}`, { method: "POST", body: f })
    if (r.ok) return null
    const j: { loi?: string } = await r.json().catch(() => ({}))
    return j.loi ?? `Máy chủ trả lỗi ${r.status}`
  } catch {
    return "Mất kết nối giữa chừng"
  }
}
