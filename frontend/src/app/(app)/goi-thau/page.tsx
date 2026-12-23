import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { DanhSachGoi } from "@/features/goi-thau/danh-sach-goi"
import { TaoGoi } from "@/features/goi-thau/tao-goi"
import { layDsGoi, layVaiTro } from "@/lib/api"
import { canMoTrang } from "@/lib/data"

export const metadata: Metadata = { title: "Gói thầu" }

export default async function GoiThauPage() {
  const t = await canMoTrang()
  const [ds, bang] = await Promise.all([layDsGoi(), layVaiTro()])
  return (
    <>
      <PageHeader
        title="Gói thầu"
        description={
          t.quyen.includes("xem_moi_goi") ? "Mọi gói thầu của công ty và bước đang làm." : "Các gói bạn được thêm vào và bước đang làm."
        }
      >
        {t.quyen.includes("tao_goi") && bang && <TaoGoi linhVuc={bang.linh_vuc} />}
      </PageHeader>
      <DanhSachGoi ds={ds} />
    </>
  )
}
