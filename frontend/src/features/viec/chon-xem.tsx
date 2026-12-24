"use client"

import { useRouter } from "next/navigation"
import { CalendarDaysIcon, ListTodoIcon } from "lucide-react"

import { FilterSelect } from "@/components/shared/filter-bar"

/** Đổi giữa danh sách việc và lịch hạn. */
export function ChonXem({ lich }: { lich: boolean }) {
  const router = useRouter()
  return (
    <FilterSelect
      label="Cách xem"
      icon={lich ? CalendarDaysIcon : ListTodoIcon}
      tatCa={null}
      value={lich ? "lich" : "viec"}
      onChange={(v) => router.push(v === "lich" ? "/viec?xem=lich" : "/viec")}
      options={[
        { value: "viec", label: "Danh sách" },
        { value: "lich", label: "Lịch" },
      ]}
    />
  )
}
