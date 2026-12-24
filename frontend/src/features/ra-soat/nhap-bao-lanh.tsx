"use client"

import { FormDialog, OChon, OChu } from "@/components/shared/form-dialog"
import { Button } from "@/components/ui/button"
import { luuBaoLanh } from "@/lib/actions/quy-trinh"
import type { DuLieu } from "@/lib/types"

const CO_KHONG = [
  { ma: "chua_ro", ten: "Chưa rõ" },
  { ma: "co", ten: "Có" },
  { ma: "khong", ten: "Không" },
]
const maCua = (v: boolean | null) => (v == null ? "chua_ro" : v ? "co" : "khong")

/** Các ô của thư bảo lãnh, dùng khi nhập tay và khi kiểm số máy đọc từ tệp. */
export function OThuBaoLanh({ thu }: { thu: DuLieu["bao_lanh"] }) {
  return (
    <>
      <OChu label="Tên bên thụ hưởng" name="ben_thu_huong" maxLength={200} defaultValue={thu.ben_thu_huong ?? ""} />
      <OChu label="Số tiền (đồng)" name="so_tien" inputMode="numeric" className="so" defaultValue={thu.so_tien ?? ""} />
      <OChu label="Số tiền bằng chữ" name="so_tien_chu" maxLength={300} defaultValue={thu.so_tien_chu ?? ""} />
      <OChu label="Ngày hiệu lực" name="ngay_hieu_luc" type="date" className="so" defaultValue={thu.ngay_hieu_luc ?? ""} />
      <OChu label="Ngày hết hạn" name="ngay_het_han" type="date" className="so" defaultValue={thu.ngay_het_han ?? ""} />
      <OChu label="Ngày ký" name="ngay_ky" type="date" className="so" defaultValue={thu.ngay_ky ?? ""} />
      <OChu label="Ngày phát hành hồ sơ mời thầu" name="ngay_phat_hanh" type="date" className="so" defaultValue={thu.ngay_phat_hanh ?? ""} />
      <OChon label="Đủ cam kết theo mẫu" name="du_cam_ket" options={CO_KHONG} defaultValue={maCua(thu.du_cam_ket)} />
      <OChon label="Người ký có ủy quyền" name="nguoi_ky_co_uy_quyen" options={CO_KHONG} defaultValue={maCua(thu.nguoi_ky_co_uy_quyen)} />
      <OChon label="Phải nộp gấp 3 vì vi phạm trước đó" name="nop_gap_ba" options={CO_KHONG} defaultValue={maCua(thu.nop_gap_ba)} />
    </>
  )
}

/** Nhập đúng như chữ trên thư. Ô nào không đọc được thì để trống, máy sẽ ghi là chưa kiểm được. */
export function NhapBaoLanh({ ma, thu }: { ma: string; thu: DuLieu["bao_lanh"] }) {
  return (
    <FormDialog
      trigger={<Button variant="outline">Nhập thư bảo lãnh</Button>}
      title="Nhập thư bảo lãnh"
      description="Không đọc được thì để trống."
      nut="Lưu"
      action={luuBaoLanh.bind(null, ma)}
    >
      <OThuBaoLanh thu={thu} />
    </FormDialog>
  )
}
