import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { GuaranteeReview } from "@/features/ra-soat/guarantee-review"
import { NhapBaoLanh } from "@/features/ra-soat/nhap-bao-lanh"
import { duLieu, toi } from "@/lib/data"
import { ngay } from "@/lib/format"
import { cookies } from "next/headers"
import { LOCALE_COOKIE, localeFrom } from "@/lib/ngon-ngu"

export const metadata: Metadata = { title: "Bảo lãnh" }

export default async function RaSoatPage() {
  const [d, t] = await Promise.all([duLieu(), toi()])
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value)

  return (
    <>
      <PageHeader title={locale === "en" ? "Bid guarantee" : "Bảo lãnh"}>
        {t.quyen.includes("sua_bao_lanh") && <NhapBaoLanh ma={d.goi.ma} thu={d.bao_lanh} />}
      </PageHeader>
      <GuaranteeReview
        items={d.ra_soat}
        thu={{
          ben: d.bao_lanh.ben_thu_huong ?? "",
          goi: d.goi.ten,
          hieuLuc: ngay(d.bao_lanh.ngay_hieu_luc) || "..../..../........",
          hetHan: ngay(d.bao_lanh.ngay_het_han),
          soTienChu: d.bao_lanh.so_tien_chu || "................",
          ngayKy: ngay(d.bao_lanh.ngay_ky) || "..../..../........",
        }}
      />
    </>
  )
}
