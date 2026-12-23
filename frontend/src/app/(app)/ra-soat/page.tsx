import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { GuaranteeReview } from "@/features/ra-soat/guarantee-review"
import { DirectorSummary } from "@/features/ra-soat/director-summary"
import { NhapBaoLanh } from "@/features/ra-soat/nhap-bao-lanh"
import { duLieu, toi } from "@/lib/data"
import { ngay } from "@/lib/format"

export const metadata: Metadata = { title: "Rà soát bảo lãnh" }

export default async function RaSoatPage({ searchParams }: { searchParams: Promise<{ "tom-tat"?: string }> }) {
  const [d, sp, t] = await Promise.all([duLieu(), searchParams, toi()])
  const loi = d.ra_soat.filter((k) => k.ket_luan !== "Đạt").length
  const viec = d.bang.filter((r) => r.kq.ket_luan !== "Đạt").sort((a, b) => a.han.localeCompare(b.han))

  return (
    <>
      <PageHeader
        title="Rà soát bảo lãnh"
        description={
          loi
            ? `Còn ${loi}/${d.ra_soat.length} mục trong thư phải xem lại, chưa nên trình giám đốc ký.`
            : "Thư bảo lãnh khớp hồ sơ mời thầu ở mọi mục đã kiểm."
        }
      >
        {t.quyen.includes("sua_bao_lanh") && <NhapBaoLanh ma={d.goi.ma} thu={d.bao_lanh} />}
        <DirectorSummary
          defaultOpen={sp["tom-tat"] === "1"}
          goi={{ ten: d.goi.ten, ben: d.goi.ben_moi_thau, dong: ngay(d.goi.ngay_dong_thau) }}
          dat={d.dem["Đạt"]}
          tongYc={d.bang.length}
          tong={d.tong}
          giaGoi={d.nc.quy_mo.gia_goi}
          nghiGap={d.nghi_van.filter((n) => n.quan_trong).map((n) => n.van_de)}
          viec={viec.map((r) => ({ giay_to: r.yc.giay_to, ket_luan: r.kq.ket_luan, nguoi: r.yc.nguoi || "Chưa giao", han: ngay(r.han) }))}
        />
      </PageHeader>
      <GuaranteeReview
        items={d.ra_soat}
        thu={{
          ben: d.bao_lanh.ben_thu_huong ?? "",
          goi: d.goi.ten,
          hieuLuc: ngay(d.bao_lanh.ngay_hieu_luc) || "..../..../........",
          hetHan: ngay(d.bao_lanh.ngay_het_han),
        }}
      />
    </>
  )
}
