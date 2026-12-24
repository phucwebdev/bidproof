import type { GiayToNop, NghiVanTep, TrangThaiNop } from "@/lib/types"

/** Thứ tự nhóm trên trang Việc: cần người làm đứng trước, xong đứng cuối. */
export const TEN_TRANG_THAI: Record<TrangThaiNop, string> = {
  con_nghi_van: "Còn nghi vấn",
  chua_nop: "Chưa nộp",
  dang_doc: "Đang đọc",
  cho_duyet: "Chờ duyệt",
  da_duyet: "Đã duyệt",
}

/** Nghi vấn còn phải xử lý: đỏ, hoặc câu chưa trả lời. */
export const conVuong = (n: NghiVanTep) => n.muc === "do" || (n.can_tra_loi && !n.tra_loi)

/** Đang chờ chính người này: phải nộp, phải xử lý nghi vấn, hoặc phải duyệt. */
export const choToi = (g: GiayToNop) => g.duyet_duoc || (g.cua_toi && (g.trang_thai === "chua_nop" || g.trang_thai === "con_nghi_van"))
