import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { DocumentVault } from "@/features/kho/document-vault"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Giấy tờ" }

export default async function KhoPage({ searchParams }: { searchParams: Promise<{ q?: string }> }) {
  const [d, { q }] = await Promise.all([duLieu(), searchParams])
  return (
    <>
      <PageHeader title="Giấy tờ" />
      <DocumentVault key={q ?? ""} initialQ={q ?? ""} rows={d.giay_to} ngayDongThau={d.goi.ngay_dong_thau} />
    </>
  )
}
