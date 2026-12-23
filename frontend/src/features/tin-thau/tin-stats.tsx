"use client"

import { CalendarClockIcon, GavelIcon, MegaphoneIcon, NewspaperIcon } from "lucide-react"

import { Stat } from "@/components/shared/stat"
import { so } from "@/lib/format"

import { useTinThau } from "./tin-thau-context"

export function TinStats() {
  const { thongKe: t } = useTinThau()
  const dem = (loai: string) => t.theo_loai.find((l) => l.loai === loai)?.so ?? 0
  return (
    <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
      <Stat icon={NewspaperIcon} tone="primary" label="Tổng tin" value={so(t.tong)} />
      <Stat
        icon={CalendarClockIcon}
        tone="info"
        label="Hôm nay"
        value={so(t.hom_nay)}
      />
      <Stat icon={GavelIcon} tone="success" label="Trúng thầu" value={so(dem("trung_thau"))} />
      <Stat icon={MegaphoneIcon} tone="primary" label="Mời thầu" value={so(dem("moi_thau"))} />
    </div>
  )
}
