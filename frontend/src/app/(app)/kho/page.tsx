import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { DocumentVault } from "@/features/kho/document-vault"
import { duLieu, toi } from "@/lib/data"

export const metadata: Metadata = { title: "Kho giấy tờ" }

export default async function KhoPage({ searchParams }: { searchParams: Promise<{ q?: string }> }) {
  const [d, { q }, t] = await Promise.all([duLieu(), searchParams, toi()])
  return (
    <>
      <PageHeader title="Kho giấy tờ" description="Giấy tờ dùng chung cho mọi gói thầu, nhập một lần và theo dõi ngày hết hạn." />
      <DocumentVault key={q ?? ""} initialQ={q ?? ""} rows={d.giay_to} ngayDongThau={d.goi.ngay_dong_thau} duocThem={t.quyen.includes("them_giay_to")} duocXacNhan={t.quyen.includes("xac_nhan_giay_to")} />
    </>
  )
}
