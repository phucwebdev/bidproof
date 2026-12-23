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
      title="Trang này ngoài quyền của bạn"
      description={`Bạn đang vào với vai trò ${t.ten_vai_tro}. Cần xem trang này thì nhờ người quản trị đổi vai trò.`}
    >
      <Button asChild>
        <Link href={trangDau(t)}>Về trang của tôi</Link>
      </Button>
    </PageHeader>
  )
}
