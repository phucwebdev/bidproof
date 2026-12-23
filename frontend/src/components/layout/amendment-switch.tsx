"use client"

import * as React from "react"
import { toast } from "sonner"

import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useLuu } from "@/hooks/use-luu"
import { datSuaDoi } from "@/lib/actions/sua-doi"

/** Chọn bản hồ sơ mời thầu đang dùng để tính hạn: bản gốc hay sau văn bản sửa đổi. */
export function AmendmentSwitch({ checked, ngayMoi }: { checked: boolean; ngayMoi: string }) {
  const [pending, start] = useLuu()
  const [on, setOn] = React.useOptimistic(checked)

  return (
    <Select
      value={on ? "sua-doi" : "goc"}
      disabled={pending}
      onValueChange={(v) => {
        const bat = v === "sua-doi"
        start(async () => {
          setOn(bat)
          await datSuaDoi(bat)
          toast(bat ? "Đã áp dụng văn bản sửa đổi số 1" : "Đã bỏ văn bản sửa đổi", {
            description: bat ? `Hạn và yêu cầu tính lại theo ngày đóng thầu ${ngayMoi}.` : "Quay về hồ sơ mời thầu ban đầu.",
          })
        })
      }}
    >
      <SelectTrigger aria-label="Bản hồ sơ mời thầu">
        <SelectValue />
      </SelectTrigger>
      <SelectContent position="popper" align="end">
        <SelectGroup>
          <SelectItem value="goc">Bản gốc</SelectItem>
          <SelectItem value="sua-doi">Sửa đổi số 1</SelectItem>
        </SelectGroup>
      </SelectContent>
    </Select>
  )
}
