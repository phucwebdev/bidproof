"use client"

import { PlusIcon } from "lucide-react"

import { FormDialog, OChon, OChu } from "@/components/shared/form-dialog"
import { Button } from "@/components/ui/button"
import { taoGoi } from "@/lib/actions/quy-trinh"

export function TaoGoi({ linhVuc }: { linhVuc: string[] }) {
  return (
    <FormDialog
      trigger={
        <Button>
          <PlusIcon data-icon="inline-start" />
          Tạo gói thầu
        </Button>
      }
      title="Tạo gói thầu"
      description="Lấy theo thông báo mời thầu. Tạo xong thì nhập bảng yêu cầu."
      nut="Tạo gói"
      action={taoGoi}
    >
      <OChu label="Tên gói" name="ten" required maxLength={300} />
      <OChu label="Mã gói" name="ma" required maxLength={60} placeholder="Mã trên Hệ thống mạng đấu thầu" />
      <OChu label="Bên mời thầu" name="ben_moi_thau" required maxLength={200} />
      <OChon label="Lĩnh vực" name="linh_vuc" options={linhVuc.map((l) => ({ ma: l, ten: l }))} />
      <OChu label="Ngày đóng thầu" name="ngay_dong_thau" type="date" required className="so" />
      <OChu label="Giá gói (đồng)" name="gia_goi" inputMode="numeric" className="so" />
      <OChu label="Bảo lãnh dự thầu (đồng)" name="bao_lanh_so_tien" inputMode="numeric" required className="so" />
      <OChu label="Số ngày bảo lãnh phải có hiệu lực" name="bao_lanh_so_ngay" type="number" min={1} max={730} required className="so" />
    </FormDialog>
  )
}
