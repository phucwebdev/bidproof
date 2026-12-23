import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { TaskBoard } from "@/features/viec/task-board"
import { duLieu, toi } from "@/lib/data"

export const metadata: Metadata = { title: "Việc" }

export default async function ViecPage() {
  const [d, t] = await Promise.all([duLieu(), toi()])
  const viec = d.bang.filter((r) => r.kq.ket_luan !== "Đạt").sort((a, b) => a.han.localeCompare(b.han))
  return (
    <>
      <PageHeader title="Việc" />
      <TaskBoard rows={viec} maGoi={d.goi.ma} toi={t} />
    </>
  )
}
