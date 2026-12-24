"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { PlusIcon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { FormDialog, OChon, OChu } from "@/components/shared/form-dialog"
import { TEN_LOAI_BAN } from "@/features/thu-vien/ten"
import { themBanDuPhong } from "@/lib/actions/quy-trinh"
import { guiTep, loiTep } from "@/lib/gui-tep"
import type { NguoiDung } from "@/lib/types"

const TU_LO = "0"
const DUNG_KHI = ["Lùi ngày đóng thầu", "Tăng số tiền bảo lãnh", "Tăng số ngày bảo lãnh", "Thêm yêu cầu nhân sự", "Bản đang dùng bị lỗi"]

/** Cất một bản dự phòng: ghi thông tin trước, tải tệp sau. Giấy cần đi xin thì chưa có tệp. */
export function ThemDuPhong({ maGoi, giayTo, nguoi }: { maGoi: string; giayTo: string[]; nguoi: NguoiDung[] }) {
  const router = useRouter()
  const goiY = React.useId()
  return (
    <FormDialog
      trigger={
        <Button>
          <PlusIcon data-icon="inline-start" />
          Thêm bản
        </Button>
      }
      title="Thêm bản dự phòng"
      nut="Cất vào thư viện"
      action={async (_, f) => {
        const tep = f.get("tep")
        const co = tep instanceof File && tep.size > 0 ? tep : null
        const sai = co && loiTep(co)
        if (sai) return { loi: sai, luc: Date.now() }
        f.delete("tep")
        const kq = await themBanDuPhong(maGoi, f)
        if (kq.loi !== null) return { loi: kq.loi, luc: Date.now() }
        // Bản đã được ghi: lỗi tệp thì báo riêng, để không thêm trùng khi bấm lại.
        const loi = co && (await guiTep(`/api/thu-vien/${kq.du_lieu.id}/tep`, co))
        if (loi) toast.error("Đã thêm bản, chưa gửi được tệp", { description: loi })
        router.refresh()
        return null
      }}
    >
      <OChon label="Thay cho giấy tờ" name="giay_to" options={giayTo.map((g) => ({ ma: g, ten: g }))} />
      <OChon label="Loại" name="loai" options={Object.entries(TEN_LOAI_BAN).map(([ma, ten]) => ({ ma, ten }))} />
      <OChu label="Dùng khi" name="dung_khi" list={goiY} maxLength={500} required />
      <datalist id={goiY}>
        {DUNG_KHI.map((x) => (
          <option key={x} value={x} />
        ))}
      </datalist>
      <OChu label="Tệp PDF hoặc DOCX, nếu đã có" name="tep" type="file" accept=".pdf,.docx" />
      <OChu label="Ngày hết hạn, nếu có" name="het_han" type="date" className="so" />
      {nguoi.length > 0 && (
        <OChon
          label="Người lo"
          name="nguoi"
          options={[{ ma: TU_LO, ten: "Tôi tự lo" }, ...nguoi.map((n) => ({ ma: String(n.id), ten: `${n.ho_ten}, ${n.phong}` }))]}
          defaultValue={TU_LO}
        />
      )}
      <OChu label="Cần xong trước" name="han" type="date" className="so" />
      <OChon
        label="Dùng cho"
        name="pham_vi"
        options={[
          { ma: "goi_nay", ten: "Gói này" },
          { ma: "moi_goi", ten: "Mọi gói" },
        ]}
        defaultValue="goi_nay"
      />
    </FormDialog>
  )
}
