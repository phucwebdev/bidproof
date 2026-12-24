import type { Metadata } from "next"
import { DatabaseIcon } from "lucide-react"

import { PageHeader } from "@/components/shared/page-header"
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { BangDuPhong } from "@/features/thu-vien/bang-du-phong"
import { ThemDuPhong } from "@/features/thu-vien/them-du-phong"
import { layNguoiNhanViec, layThuVien } from "@/lib/api"
import { canMoTrang, duLieu, nopGoi } from "@/lib/data"

export const metadata: Metadata = { title: "Thư viện đề phòng" }

export default async function ThuVienPage() {
  await canMoTrang()
  const d = await duLieu()
  const [tv, nop] = await Promise.all([layThuVien(d.goi.ma), nopGoi()])
  const nguoi = tv?.quyen.giao ? await layNguoiNhanViec(d.goi.ma) : []
  const giayTo = [...new Set(nop?.giay_to.map((g) => g.giay_to).filter(Boolean))]
  return (
    <>
      <PageHeader
        title="Thư viện đề phòng"
        info="Bằng cấp, chứng nhận và thư bảo lãnh phải là bản thật do nơi cấp phát hành. Văn bản tự soạn phải có người duyệt trước khi dùng."
      >
        {tv?.quyen.them && giayTo.length > 0 && <ThemDuPhong maGoi={d.goi.ma} giayTo={giayTo} nguoi={nguoi} />}
      </PageHeader>
      {tv ? (
        <BangDuPhong rows={tv.ban} />
      ) : (
        <Empty className="border py-10">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <DatabaseIcon />
            </EmptyMedia>
            <EmptyTitle>Máy chủ chưa nối cơ sở dữ liệu</EmptyTitle>
          </EmptyHeader>
        </Empty>
      )}
    </>
  )
}
