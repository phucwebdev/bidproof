import type { Metadata } from "next"
import { AlarmClockIcon, CalendarClockIcon, CalendarRangeIcon } from "lucide-react"

import { PageHeader } from "@/components/shared/page-header"
import { Stat } from "@/components/shared/stat"
import { DeadlineCalendar } from "@/features/lich/deadline-calendar"
import { gomMoc } from "@/features/lich/moc"
import { duLieu } from "@/lib/data"
import { conNgay, ngay } from "@/lib/format"

export const metadata: Metadata = { title: "Lịch hạn" }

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
      <PageHeader
        title="Lịch hạn"
        description="Mọi mốc có ngày của gói thầu trên một trục: hạn việc, đóng thầu, hiệu lực báo giá, hạn giấy tờ và chứng chỉ."
      />

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
        <Stat
          icon={CalendarClockIcon}
          tone="primary"
          label="Đến đóng thầu"
          value={conDong < 0 ? "Đã đóng thầu" : `${conDong} ngày`}
          hint={`Đóng thầu ${ngay(d.goi.ngay_dong_thau)}`}
        />
        <Stat
          icon={AlarmClockIcon}
          tone={viecQuaHan ? "destructive" : viecGap.length ? "warning" : "success"}
          label="Việc gấp"
          value={`${viecGap.length} việc`}
          hint={viecQuaHan ? `Quá hạn hoặc trong 7 ngày, ${viecQuaHan} đã quá hạn` : "Quá hạn hoặc trong 7 ngày"}
        />
        <Stat icon={CalendarRangeIcon} tone="info" label="Mốc 30 ngày tới" value={`${trong30} mốc`} hint={`Trên tổng ${moc.length} mốc`} />
      </div>

      <DeadlineCalendar moc={moc} homNay={isoHomNay} />
    </>
  )
}
