import type { LoaiBan, TrangThaiBan } from "@/lib/types"

export const TEN_LOAI_BAN: Record<LoaiBan, string> = {
  ban_that: "Bản thật",
  ban_soan: "Bản tự soạn",
  can_xin: "Cần đi xin",
}

/** Thứ tự nhóm: việc còn phải làm đứng trước. */
export const TEN_TRANG_THAI_BAN: Record<TrangThaiBan, string> = {
  het_han: "Hết hạn",
  bi_tra_lai: "Bị trả lại",
  can_xin: "Cần đi xin",
  chua_co_tep: "Chưa có tệp",
  cho_duyet: "Chờ duyệt",
  san_sang: "Sẵn sàng",
}
