import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { DeadlineCalendar } from "@/features/lich/deadline-calendar"
import { gomMoc } from "@/features/lich/moc"
import { ChonXem } from "@/features/viec/chon-xem"
import { TaskBoard } from "@/features/viec/task-board"
import { duLieu, toi } from "@/lib/data"

export const metadata: Metadata = { title: "Việc" }

export default async function ViecPage({ searchParams }: { searchParams: Promise<{ xem?: string }> }) {
  const [d, t, { xem }] = await Promise.all([duLieu(), toi(), searchParams])
  const lich = xem === "lich"
  const viec = d.bang.filter((r) => r.kq.ket_luan !== "Đạt").sort((a, b) => a.han.localeCompare(b.han))
  const homNay = new Date()
  const isoHomNay = `${homNay.getFullYear()}-${String(homNay.getMonth() + 1).padStart(2, "0")}-${String(homNay.getDate()).padStart(2, "0")}`
  return (
    <>
      <PageHeader title="Việc">
        <ChonXem lich={lich} />
      </PageHeader>
      {lich ? <DeadlineCalendar moc={gomMoc(d, homNay)} homNay={isoHomNay} /> : <TaskBoard rows={viec} maGoi={d.goi.ma} toi={t} />}
    </>
  )
}
