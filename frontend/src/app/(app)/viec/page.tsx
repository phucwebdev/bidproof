import type { Metadata } from "next"
import { DatabaseIcon } from "lucide-react"

import { PageHeader } from "@/components/shared/page-header"
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { DeadlineCalendar } from "@/features/lich/deadline-calendar"
import { gomMoc } from "@/features/lich/moc"
import { BangViec } from "@/features/viec/bang-viec"
import { ChonXem } from "@/features/viec/chon-xem"
import { layNguoiNhanViec } from "@/lib/api"
import { duLieu, nopGoi } from "@/lib/data"

export const metadata: Metadata = { title: "Việc" }

export default async function ViecPage({ searchParams }: { searchParams: Promise<{ xem?: string; ma?: string }> }) {
  const [d, nop, { xem, ma }] = await Promise.all([duLieu(), nopGoi(), searchParams])
  const lich = xem === "lich"
  const homNay = new Date()
  const isoHomNay = `${homNay.getFullYear()}-${String(homNay.getMonth() + 1).padStart(2, "0")}-${String(homNay.getDate()).padStart(2, "0")}`
  const nguoi = nop?.quyen.giao && !lich ? await layNguoiNhanViec(d.goi.ma) : []
  return (
    <>
      <PageHeader title="Việc">
        <ChonXem lich={lich} />
      </PageHeader>
      {lich ? (
        <DeadlineCalendar moc={gomMoc(d, homNay)} homNay={isoHomNay} />
      ) : nop ? (
        <BangViec rows={nop.giay_to} maGoi={d.goi.ma} nguoi={nguoi} moDau={ma ?? null} />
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
