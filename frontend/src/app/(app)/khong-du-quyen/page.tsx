import type { Metadata } from "next"
import Link from "next/link"

import { PageHeader } from "@/components/shared/page-header"
import { Button } from "@/components/ui/button"
import { trangDau } from "@/config/nav"
import { toi } from "@/lib/data"

export const metadata: Metadata = { title: "Không đủ quyền" }

export default async function KhongDuQuyenPage() {
  const t = await toi()
  return (
    <PageHeader
      title="Bạn không xem được trang này"
      description={`Vai trò: ${t.ten_vai_tro}`}
    >
      <Button asChild>
        <Link href={trangDau(t)}>Về trang của tôi</Link>
      </Button>
    </PageHeader>
  )
}
