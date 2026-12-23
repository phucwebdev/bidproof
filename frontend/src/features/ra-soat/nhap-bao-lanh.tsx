"use client"

import { FormDialog, OChu } from "@/components/shared/form-dialog"
import { Button } from "@/components/ui/button"
import { luuBaoLanh } from "@/lib/actions/quy-trinh"
import type { DuLieu } from "@/lib/types"

/** Nhập đúng như chữ trên thư. Ô nào không đọc được thì để trống, máy sẽ ghi là chưa kiểm được. */
export function NhapBaoLanh({ ma, thu }: { ma: string; thu: DuLieu["bao_lanh"] }) {
  return (
    <FormDialog
      trigger={<Button variant="outline">Nhập thư bảo lãnh</Button>}
      title="Nhập thư bảo lãnh"
      description="Ghi đúng như trên thư. Chỗ nào không đọc được thì để trống."
      nut="Lưu"
      action={luuBaoLanh.bind(null, ma)}
    >
      <OChu label="Tên bên thụ hưởng" name="ben_thu_huong" maxLength={200} defaultValue={thu.ben_thu_huong ?? ""} />
      <OChu label="Số tiền (đồng)" name="so_tien" inputMode="numeric" className="so" defaultValue={thu.so_tien ?? ""} />
      <OChu label="Ngày hiệu lực" name="ngay_hieu_luc" type="date" className="so" defaultValue={thu.ngay_hieu_luc ?? ""} />
      <OChu label="Ngày hết hạn" name="ngay_het_han" type="date" className="so" defaultValue={thu.ngay_het_han ?? ""} />
    </FormDialog>
  )
}
