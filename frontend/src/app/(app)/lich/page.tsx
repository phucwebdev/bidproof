import type { Metadata } from "next"
import { AlarmClockIcon, CalendarClockIcon, CalendarRangeIcon } from "lucide-react"

import { PageHeader } from "@/components/shared/page-header"
import { Stat } from "@/components/shared/stat"
import { DeadlineCalendar } from "@/features/lich/deadline-calendar"
import { gomMoc } from "@/features/lich/moc"
import { duLieu } from "@/lib/data"
import { conNgay } from "@/lib/format"

export const metadata: Metadata = { title: "Lịch" }

export default async function LichPage() {
  const d = await duLieu()
  const homNay = new Date()
  const isoHomNay = `${homNay.getFullYear()}-${String(homNay.getMonth() + 1).padStart(2, "0")}-${String(homNay.getDate()).padStart(2, "0")}`
  const moc = gomMoc(d, homNay)

  const conDong = conNgay(d.goi.ngay_dong_thau, homNay)
  const viecGap = moc.filter((m) => m.loai === "Việc" && m.con <= 7)
  const viecQuaHan = viecGap.filter((m) => m.con < 0).length
  const trong30 = moc.filter((m) => m.con >= 0 && m.con <= 30).length

  return (
    <>
      <PageHeader title="Lịch" />

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
        <Stat
          icon={CalendarClockIcon}
          tone="primary"
          label="Đóng thầu"
          value={conDong < 0 ? "Đã đóng" : `${conDong} ngày`}
        />
        <Stat
          icon={AlarmClockIcon}
          tone={viecQuaHan ? "destructive" : viecGap.length ? "warning" : "success"}
          label="Việc gấp"
          value={viecGap.length}
          info="Quá hạn hoặc trong 7 ngày tới."
        />
        <Stat icon={CalendarRangeIcon} tone="info" label="30 ngày tới" value={trong30} />
      </div>

      <DeadlineCalendar moc={moc} homNay={isoHomNay} />
    </>
  )
}
