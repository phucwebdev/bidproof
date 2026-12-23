import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { DocumentVault } from "@/features/kho/document-vault"
import { duLieu, toi } from "@/lib/data"

export const metadata: Metadata = { title: "Giấy tờ" }

export default async function KhoPage({ searchParams }: { searchParams: Promise<{ q?: string }> }) {
  const [d, { q }, t] = await Promise.all([duLieu(), searchParams, toi()])
  return (
    <>
      <PageHeader title="Giấy tờ" />
      <DocumentVault key={q ?? ""} initialQ={q ?? ""} rows={d.giay_to} ngayDongThau={d.goi.ngay_dong_thau} duocThem={t.quyen.includes("them_giay_to")} duocXacNhan={t.quyen.includes("xac_nhan_giay_to")} />
    </>
  )
}
